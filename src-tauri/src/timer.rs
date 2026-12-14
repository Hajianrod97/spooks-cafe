mod store;

use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Local, TimeDelta};
use rusqlite::{params, Connection};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::alerts::{self, Alert};
use crate::db::Db;
use crate::error::{Error, Result};

const TICK: Duration = Duration::from_millis(250);
const SAVE_EVERY: Duration = Duration::from_secs(5);
/// A gap this long between 250 ms ticks means the process was suspended (sleep, App Nap).
const SLEEP_GAP: Duration = Duration::from_secs(5);
const STREAK_IDLE_LIMIT: TimeDelta = TimeDelta::minutes(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Idle,
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Clone, Copy, Default)]
struct Durations {
    focus: i64,
    short_break: i64,
    long_break: i64,
    long_break_every: u32,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub phase: Phase,
    pub task_id: Option<i64>,
    pub running: bool,
    pub remaining_secs: u64,
    pub length_secs: u64,
    pub focus_streak: u32,
}

pub struct Timer {
    phase: Phase,
    task_id: Option<i64>,
    durations: Durations,
    length: Duration,
    /// Time elapsed before the most recent pause.
    banked: Duration,
    /// `Some` while running. Monotonic, so wall-clock changes don't affect the countdown.
    running_since: Option<Instant>,
    /// Wall-clock start of the current phase; becomes the session's `started_at`.
    started_at: DateTime<Local>,
    /// Wall-clock moment the running phase ends; `None` while paused or idle. Saved so the phone
    /// can tell, after Android killed the app, what ended while it was away.
    ends_at: Option<DateTime<Local>>,
    /// Completed focus blocks since the last long break.
    focus_streak: u32,
    last_focus_end: Option<DateTime<Local>>,
}

pub struct TimerState(pub Mutex<Timer>);

impl Default for TimerState {
    fn default() -> Self {
        Self(Mutex::new(Timer {
            phase: Phase::Idle,
            task_id: None,
            durations: Durations::default(),
            length: Duration::ZERO,
            banked: Duration::ZERO,
            running_since: None,
            started_at: Local::now(),
            ends_at: None,
            focus_streak: 0,
            last_focus_end: None,
        }))
    }
}

impl Timer {
    fn elapsed(&self) -> Duration {
        self.banked + self.running_since.map_or(Duration::ZERO, |t| t.elapsed())
    }

    fn remaining(&self) -> Duration {
        self.length.saturating_sub(self.elapsed())
    }

    fn begin(&mut self, phase: Phase, minutes: i64) {
        self.begin_at(phase, minutes, Local::now());
    }

    /// `begin` with the start time given, so tests can pin wall-clock moments.
    fn begin_at(&mut self, phase: Phase, minutes: i64, started_at: DateTime<Local>) {
        self.phase = phase;
        self.length = minutes_to_duration(minutes);
        self.banked = Duration::ZERO;
        self.running_since = Some(Instant::now());
        self.started_at = started_at;
        self.ends_at = Some(started_at + to_delta(self.length));
    }

    /// Restarts the clock after a pause; the phase now ends one `remaining` from now.
    fn resume(&mut self) {
        // Measured while still paused, so the clock isn't already counting.
        let remaining = self.remaining();
        self.running_since = Some(Instant::now());
        self.ends_at = Some(Local::now() + to_delta(remaining));
    }

    /// Stops the clock as of `at`, banking the time run until then. Returns false if it wasn't running.
    fn pause_at(&mut self, at: Instant) -> bool {
        let Some(since) = self.running_since.take() else {
            return false;
        };
        self.banked += at.saturating_duration_since(since);
        self.ends_at = None;
        true
    }

    fn pause_now(&mut self) -> bool {
        self.pause_at(Instant::now())
    }

    fn go_idle(&mut self) {
        self.phase = Phase::Idle;
        self.length = Duration::ZERO;
        self.banked = Duration::ZERO;
        self.running_since = None;
        self.ends_at = None;
    }

    /// The break the running focus block will be followed by, without counting the block yet.
    fn following_break(&self) -> (Phase, i64) {
        if self.focus_streak + 1 >= self.durations.long_break_every {
            (Phase::LongBreak, self.durations.long_break)
        } else {
            (Phase::ShortBreak, self.durations.short_break)
        }
    }

    /// Counts a completed focus block and picks the break that follows it.
    fn next_break(&mut self) -> (Phase, i64) {
        let next = self.following_break();
        self.focus_streak = if next.0 == Phase::LongBreak { 0 } else { self.focus_streak + 1 };
        next
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            phase: self.phase,
            task_id: self.task_id,
            running: self.running_since.is_some(),
            // Round up so the display reads 25:00 at the start and 00:01 in the last second.
            remaining_secs: self.remaining().as_secs_f64().ceil() as u64,
            length_secs: self.length.as_secs(),
            focus_streak: self.focus_streak,
        }
    }
}

fn to_delta(d: Duration) -> TimeDelta {
    TimeDelta::from_std(d).unwrap_or(TimeDelta::MAX)
}

/// An alert that should sound at a known wall-clock moment, so the phone can schedule it
/// ahead of time and have it fire even if the app is killed first.
#[derive(Debug, PartialEq)]
pub struct Upcoming {
    pub at: DateTime<Local>,
    pub alert: Alert,
}

/// Every alert the running phase will cause, in order. A focus block also lists the end of the
/// break after it: the break starts by itself, so nothing is running to schedule it later.
pub fn upcoming(timer: &Timer) -> Vec<Upcoming> {
    let Some(ends_at) = timer.ends_at else {
        return Vec::new();
    };
    match timer.phase {
        Phase::Focus => {
            let (brk, minutes) = timer.following_break();
            vec![
                Upcoming {
                    at: ends_at,
                    alert: Alert::FocusDone { break_minutes: minutes, long: brk == Phase::LongBreak },
                },
                Upcoming { at: ends_at + to_delta(minutes_to_duration(minutes)), alert: Alert::BreakOver },
            ]
        }
        Phase::ShortBreak | Phase::LongBreak => vec![Upcoming { at: ends_at, alert: Alert::BreakOver }],
        Phase::Idle => Vec::new(),
    }
}

/// Whether the long-break streak survives the gap between the last focus block
/// ending and a new one starting. Resets at local midnight or after 30+ idle minutes.
fn streak_survives(last_focus_end: DateTime<Local>, now: DateTime<Local>) -> bool {
    last_focus_end.date_naive() == now.date_naive() && now - last_focus_end < STREAK_IDLE_LIMIT
}

/// `LOFI_FAST=1 npm run tauri dev` treats minutes as seconds, so a full cycle takes under a minute.
fn minutes_to_duration(minutes: i64) -> Duration {
    let secs = minutes.max(0) as u64;
    if cfg!(debug_assertions) && std::env::var_os("LOFI_FAST").is_some() {
        Duration::from_secs(secs)
    } else {
        Duration::from_secs(secs * 60)
    }
}

/// Global settings, with the task's overrides applied where set.
fn load_durations(conn: &Connection, task_id: i64) -> Result<Durations> {
    let durations = conn.query_row(
        "SELECT COALESCE(t.focus_minutes, s.focus_minutes),
                COALESCE(t.short_break_minutes, s.short_break_minutes),
                COALESCE(t.long_break_minutes, s.long_break_minutes),
                s.long_break_every
         FROM tasks t, settings s
         WHERE t.id = ?1 AND t.archived = 0",
        [task_id],
        |row| {
            Ok(Durations {
                focus: row.get(0)?,
                short_break: row.get(1)?,
                long_break: row.get(2)?,
                long_break_every: row.get(3)?,
            })
        },
    )?;
    Ok(durations)
}

/// Returns the new session's id.
fn log_session(conn: &Connection, timer: &Timer, minutes: i64, completed: bool) -> Result<i64> {
    conn.execute(
        "INSERT INTO sessions (task_id, started_at, duration_minutes, completed)
         VALUES (?1, ?2, ?3, ?4)",
        params![timer.task_id, timer.started_at.timestamp(), minutes, completed],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Logs a completed focus block and pays its beans in one transaction, so a crash can't leave
/// one without the other. Returns the beans paid.
fn complete_focus(conn: &Connection, timer: &Timer) -> Result<i64> {
    let task_id = timer.task_id.ok_or(Error::InvalidState("focus block without a task"))?;
    let tx = conn.unchecked_transaction()?;
    let session = log_session(&tx, timer, timer.durations.focus, true)?;
    let beans = crate::shop::award_focus(&tx, session, task_id, timer.durations.focus, timer.started_at)?;
    tx.commit()?;
    Ok(beans)
}

/// Phone only: the timer keeps counting by the clock while the screen is off or the app is
/// killed, so on waking it works out what happened in between. A focus block that ended is
/// logged as completed at its scheduled end, the break after it counts from that moment, and a
/// break that has also run out leaves the timer idle. Alerts aren't fired: the scheduled
/// notification already sounded them. Returns the beans paid.
// Tested on the Mac, called only from the phone's wake-up paths.
#[cfg_attr(desktop, allow(dead_code))]
fn catch_up(conn: &Connection, timer: &mut Timer, now: DateTime<Local>) -> Result<i64> {
    let mut beans = 0;
    while let Some(ends_at) = timer.ends_at {
        if ends_at > now {
            // Still running: the remaining time comes from the clock, not from the `Instant`
            // that Android may have stopped while the phone slept.
            let remaining = (ends_at - now).to_std().unwrap_or_default();
            timer.banked = timer.length.saturating_sub(remaining);
            timer.running_since = Some(Instant::now());
            break;
        }
        match timer.phase {
            Phase::Focus => {
                beans += complete_focus(conn, timer)?;
                timer.last_focus_end = Some(ends_at);
                let (brk, minutes) = timer.next_break();
                timer.begin_at(brk, minutes, ends_at);
            }
            Phase::ShortBreak | Phase::LongBreak | Phase::Idle => timer.go_idle(),
        }
    }
    Ok(beans)
}

/// Phone launch: restores the saved timer, catches up with the clock, and saves the result at
/// once. Without that save, being killed again before the next periodic save would make the
/// following launch log the same finished focus block a second time.
#[cfg_attr(desktop, allow(dead_code))]
fn restore_and_catch_up(conn: &Connection, timer: &mut Timer, now: DateTime<Local>) -> Result<()> {
    if let Some(ends_at) = store::load(conn, timer)? {
        timer.ends_at = Some(ends_at);
        catch_up(conn, timer, now)?;
        store::save(conn, timer)?;
    }
    Ok(())
}

// Locking rules, to prevent deadlock:
// 1. Lock order is always timer, then db.
// 2. Never touch UI (events, tray) while holding the timer lock. Tray updates block on the
//    main thread, and sync commands run on the main thread waiting for the timer lock.
//    So: change state and save under the lock, take a snapshot, release, then `publish`.

/// Sends a snapshot to every display: the React window and the menu bar.
fn publish(app: &AppHandle, snapshot: &Snapshot) {
    // A failed emit only means no window is listening; the timer itself is unaffected.
    let _ = app.emit("timer", snapshot);
    crate::tray::update(app, snapshot);
    crate::app_nap::set_busy(app, snapshot.running);
}

fn save(app: &AppHandle, timer: &Timer) -> Result<Snapshot> {
    store::save(&app.state::<Db>().0.lock().unwrap(), timer)?;
    Ok(timer.snapshot())
}

/// Builds the timer at launch, restoring whatever was running before quit or crash. The Mac
/// restores it paused; the phone catches it up with the clock.
pub fn restore(db: &Db) -> Result<TimerState> {
    let state = TimerState::default();
    let conn = db.0.lock().unwrap();
    let mut timer = state.0.lock().unwrap();
    // The Mac restores paused. The phone's timer kept counting by the clock, so it catches up.
    #[cfg(desktop)]
    store::load(&conn, &mut timer)?;
    #[cfg(mobile)]
    restore_and_catch_up(&conn, &mut timer, Local::now())?;
    drop(timer);
    Ok(state)
}

/// Final save on quit, so a relaunch resumes from the exact second rather than the last periodic save.
pub fn save_on_exit(app: &AppHandle) {
    let state = app.state::<TimerState>();
    let timer = state.0.lock().unwrap();
    if let Err(e) = store::save(&app.state::<Db>().0.lock().unwrap(), &timer) {
        eprintln!("saving timer on exit failed: {e}");
    }
}

/// Schedules the restored timer's alerts, once at launch; after that `apply` keeps them current.
pub fn schedule_alerts(app: &AppHandle) {
    let upcoming = upcoming(&app.state::<TimerState>().0.lock().unwrap());
    alerts::schedule(app, upcoming);
}

pub fn current(app: &AppHandle) -> Snapshot {
    app.state::<TimerState>().0.lock().unwrap().snapshot()
}

/// Something the user asked the timer to do, from the window or the menu bar.
pub enum Action {
    StartFocus(i64),
    Pause,
    Resume,
    /// Ends a focus block early: partial minutes are logged, but it doesn't count as a completed block.
    Discard,
    SkipBreak,
}

/// The single entry point for user actions: validate, change state, save, then publish.
pub fn apply(app: &AppHandle, action: Action) -> Result<Snapshot> {
    let (snapshot, upcoming) = {
        let state = app.state::<TimerState>();
        let mut timer = state.0.lock().unwrap();
        transition(app, &mut timer, action)?;
        (save(app, &timer)?, upcoming(&timer))
    };
    publish(app, &snapshot);
    alerts::schedule(app, upcoming);
    Ok(snapshot)
}

fn transition(app: &AppHandle, timer: &mut Timer, action: Action) -> Result<()> {
    let db = app.state::<Db>();
    match action {
        Action::StartFocus(task_id) => {
            if timer.phase == Phase::Focus {
                return Err(Error::InvalidState("a focus block is already running"));
            }
            let durations = load_durations(&db.0.lock().unwrap(), task_id)?;
            if let Some(end) = timer.last_focus_end {
                if !streak_survives(end, Local::now()) {
                    timer.focus_streak = 0;
                }
            }
            timer.task_id = Some(task_id);
            timer.durations = durations;
            timer.begin(Phase::Focus, durations.focus);
        }
        Action::Pause => {
            if !timer.pause_now() {
                return Err(Error::InvalidState("timer is not running"));
            }
        }
        Action::Resume => {
            if timer.phase == Phase::Idle || timer.running_since.is_some() {
                return Err(Error::InvalidState("nothing is paused"));
            }
            timer.resume();
        }
        Action::Discard => {
            if timer.phase != Phase::Focus {
                return Err(Error::InvalidState("no focus block to discard"));
            }
            let minutes = (timer.elapsed().as_secs() / 60) as i64;
            if minutes > 0 {
                log_session(&db.0.lock().unwrap(), timer, minutes, false)?;
            }
            timer.go_idle();
        }
        Action::SkipBreak => {
            if !matches!(timer.phase, Phase::ShortBreak | Phase::LongBreak) {
                return Err(Error::InvalidState("no break to skip"));
            }
            timer.go_idle();
        }
    }
    Ok(())
}

/// Bookkeeping for the background loop, kept between ticks.
struct Ticker {
    last_emitted: Option<u64>,
    last_saved: Instant,
    last_error: Option<String>,
    wall: SystemTime,
    mono: Instant,
}

impl Ticker {
    /// If the process was suspended since the last tick, returns that tick: the last moment
    /// we know the machine was awake. Checks both clocks, because whether `Instant` keeps
    /// counting during sleep differs by platform; one of the two will show the gap.
    fn suspended_since(&mut self) -> Option<Instant> {
        let last_awake = self.mono;
        let gap = self.wall.elapsed().unwrap_or_default().max(last_awake.elapsed());
        self.wall = SystemTime::now();
        self.mono = Instant::now();
        (gap > SLEEP_GAP).then_some(last_awake)
    }
}

/// Background loop: completes phases, pauses on sleep, saves periodically, and publishes each new second.
pub fn spawn_ticker(app: AppHandle) {
    std::thread::spawn(move || {
        let mut ticker = Ticker {
            last_emitted: None,
            last_saved: Instant::now(),
            last_error: None,
            wall: SystemTime::now(),
            mono: Instant::now(),
        };
        loop {
            std::thread::sleep(TICK);
            let TickOutcome { result, alert, beans } = tick(&app, &mut ticker);
            match result {
                Ok(snapshot) => {
                    ticker.last_error = None;
                    if let Some(snapshot) = snapshot {
                        publish(&app, &snapshot);
                    }
                }
                // Report each distinct failure once, not every 250 ms while it keeps failing.
                Err(e) => {
                    let message = e.to_string();
                    if ticker.last_error.as_ref() != Some(&message) {
                        eprintln!("timer tick failed: {message}");
                        let _ = app.emit("timer-error", &message);
                        ticker.last_error = Some(message);
                    }
                }
            }
            if let Some(alert) = alert {
                alerts::fire(&app, alert);
            }
            crate::shop::publish_earned(&app, beans);
        }
    });
}

/// What a tick decided under the lock, for the loop to act on after releasing it.
struct TickOutcome {
    /// A snapshot when there's something new to publish.
    result: Result<Option<Snapshot>>,
    /// Set when a phase ended on its own. Kept separate from `result` so a failure after the
    /// phase changed in memory (e.g. the save) can't swallow the alert.
    alert: Option<Alert>,
    /// Beans a completed focus block earned, announced after the locks are released.
    beans: i64,
}

fn tick(app: &AppHandle, ticker: &mut Ticker) -> TickOutcome {
    let mut alert = None;
    let mut beans = 0;
    let result = advance(app, ticker, &mut alert, &mut beans);
    TickOutcome { result, alert, beans }
}

/// Advances the timer under its lock. Returns a snapshot when there's something new to publish.
fn advance(
    app: &AppHandle,
    ticker: &mut Ticker,
    alert: &mut Option<Alert>,
    beans: &mut i64,
) -> Result<Option<Snapshot>> {
    let state = app.state::<TimerState>();
    let mut timer = state.0.lock().unwrap();
    // Checked every tick, even when idle, so the clock baselines stay current.
    let suspended_since = ticker.suspended_since();
    if timer.running_since.is_none() {
        return Ok(None);
    }

    // A phase that would have ended during sleep is paused instead, so there's no alert on wake.
    #[cfg(desktop)]
    if let Some(last_awake) = suspended_since {
        timer.pause_at(last_awake);
        return save(app, &timer).map(Some);
    }
    // On the phone the screen turning off isn't a pause: the timer kept counting by the clock.
    #[cfg(mobile)]
    if suspended_since.is_some() {
        *beans = catch_up(&app.state::<Db>().0.lock().unwrap(), &mut timer, Local::now())?;
        ticker.last_emitted = None;
        return save(app, &timer).map(Some);
    }

    if timer.remaining() > Duration::ZERO {
        if ticker.last_saved.elapsed() >= SAVE_EVERY {
            ticker.last_saved = Instant::now();
            store::save(&app.state::<Db>().0.lock().unwrap(), &timer)?;
        }
        let snapshot = timer.snapshot();
        if ticker.last_emitted == Some(snapshot.remaining_secs) {
            return Ok(None);
        }
        ticker.last_emitted = Some(snapshot.remaining_secs);
        return Ok(Some(snapshot));
    }

    *alert = match timer.phase {
        Phase::Focus => {
            let db = app.state::<Db>();
            *beans = complete_focus(&db.0.lock().unwrap(), &timer)?;
            timer.last_focus_end = Some(Local::now());
            let (brk, minutes) = timer.next_break();
            timer.begin(brk, minutes);
            Some(Alert::FocusDone { break_minutes: minutes, long: brk == Phase::LongBreak })
        }
        Phase::ShortBreak | Phase::LongBreak => {
            timer.go_idle();
            Some(Alert::BreakOver)
        }
        Phase::Idle => None,
    };
    ticker.last_emitted = None;
    save(app, &timer).map(Some)
}

#[tauri::command]
pub fn get_timer(app: AppHandle) -> Snapshot {
    current(&app)
}

#[tauri::command]
pub fn start_focus(app: AppHandle, task_id: i64) -> Result<Snapshot> {
    apply(&app, Action::StartFocus(task_id))
}

#[tauri::command]
pub fn pause(app: AppHandle) -> Result<Snapshot> {
    apply(&app, Action::Pause)
}

#[tauri::command]
pub fn resume(app: AppHandle) -> Result<Snapshot> {
    apply(&app, Action::Resume)
}

#[tauri::command]
pub fn discard(app: AppHandle) -> Result<Snapshot> {
    apply(&app, Action::Discard)
}

#[tauri::command]
pub fn skip_break(app: AppHandle) -> Result<Snapshot> {
    apply(&app, Action::SkipBreak)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(h: u32, m: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 10, 7, h, m, 0).unwrap()
    }

    #[test]
    fn short_gap_keeps_streak() {
        assert!(streak_survives(at(10, 0), at(10, 10)));
    }

    #[test]
    fn exactly_thirty_minutes_resets() {
        assert!(!streak_survives(at(10, 0), at(10, 30)));
    }

    #[test]
    fn long_gap_resets() {
        assert!(!streak_survives(at(10, 0), at(11, 15)));
    }

    /// SQL strings aren't checked by the compiler, so run every query against the real migrations.
    #[test]
    fn queries_match_schema() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut conn).unwrap();

        let durations = load_durations(&conn, 1).unwrap();
        assert_eq!((durations.focus, durations.short_break, durations.long_break), (25, 5, 15));

        let mut timer = TimerState::default().0.into_inner().unwrap();
        timer.task_id = Some(1);
        log_session(&conn, &timer, 25, true).unwrap();
        let logged: i64 = conn.query_row("SELECT count(*) FROM sessions", [], |r| r.get(0)).unwrap();
        assert_eq!(logged, 1);
    }

    fn ticker(wall_ago: Duration, mono_ago: Duration) -> Ticker {
        Ticker {
            last_emitted: None,
            last_saved: Instant::now(),
            last_error: None,
            wall: SystemTime::now() - wall_ago,
            mono: Instant::now() - mono_ago,
        }
    }

    #[test]
    fn normal_tick_is_not_a_suspension() {
        assert!(ticker(TICK, TICK).suspended_since().is_none());
    }

    #[test]
    fn wall_clock_gap_means_suspended() {
        // Platform where Instant stops during sleep.
        assert!(ticker(Duration::from_secs(3600), TICK).suspended_since().is_some());
    }

    #[test]
    fn monotonic_gap_means_suspended() {
        // Platform where Instant keeps counting during sleep.
        assert!(ticker(Duration::from_secs(3600), Duration::from_secs(3600)).suspended_since().is_some());
    }

    #[test]
    fn pause_at_excludes_time_after_last_awake() {
        let mut timer = TimerState::default().0.into_inner().unwrap();
        let now = Instant::now();
        timer.phase = Phase::Focus;
        timer.running_since = Some(now - Duration::from_secs(70));
        // Ran 10 s, then the machine slept for the last minute.
        assert!(timer.pause_at(now - Duration::from_secs(60)));
        assert_eq!(timer.banked.as_secs(), 10);
        assert!(timer.running_since.is_none());
    }

    fn timer_with_streak_limit(every: u32) -> Timer {
        let mut timer = TimerState::default().0.into_inner().unwrap();
        timer.durations = Durations { focus: 25, short_break: 5, long_break: 15, long_break_every: every };
        timer
    }

    #[test]
    fn every_fourth_focus_block_earns_the_long_break() {
        let mut timer = timer_with_streak_limit(4);
        let breaks: Vec<_> = (0..4).map(|_| timer.next_break()).collect();
        assert_eq!(
            breaks,
            [(Phase::ShortBreak, 5), (Phase::ShortBreak, 5), (Phase::ShortBreak, 5), (Phase::LongBreak, 15)]
        );
        assert_eq!(timer.focus_streak, 0, "the long break resets the streak");
        assert_eq!(timer.next_break(), (Phase::ShortBreak, 5), "and the cycle starts over");
    }

    #[test]
    fn go_idle_clears_the_running_phase() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin(Phase::Focus, 25);
        timer.banked = Duration::from_secs(30);
        timer.go_idle();
        assert_eq!(timer.phase, Phase::Idle);
        assert_eq!(timer.length, Duration::ZERO);
        assert_eq!(timer.banked, Duration::ZERO);
        assert!(timer.running_since.is_none());
    }

    #[test]
    fn pausing_a_paused_timer_changes_nothing() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin(Phase::Focus, 25);
        assert!(timer.pause_now());
        let banked = timer.banked;
        assert!(!timer.pause_now(), "second pause reports it wasn't running");
        assert_eq!(timer.banked, banked);
    }

    #[test]
    fn a_new_phase_ends_one_length_after_it_starts() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin_at(Phase::Focus, 25, at(10, 0));
        assert_eq!(timer.ends_at, Some(at(10, 25)));
        assert_eq!(timer.started_at, at(10, 0));
    }

    #[test]
    fn pausing_clears_the_end_time() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin(Phase::Focus, 25);
        timer.pause_now();
        assert_eq!(timer.ends_at, None);
    }

    #[test]
    fn going_idle_clears_the_end_time() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin(Phase::ShortBreak, 5);
        timer.go_idle();
        assert_eq!(timer.ends_at, None);
    }

    #[test]
    fn resuming_ends_one_remaining_from_now() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin(Phase::Focus, 25);
        timer.pause_now();
        timer.banked = Duration::from_secs(10 * 60);

        let before = Local::now();
        timer.resume();
        let after = Local::now();

        let ends_at = timer.ends_at.expect("running again");
        let fifteen = TimeDelta::minutes(15);
        assert!(ends_at >= before + fifteen && ends_at <= after + fifteen);
        assert!(timer.running_since.is_some());
    }

    #[test]
    fn running_focus_lists_its_alert_and_the_break_that_follows() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin_at(Phase::Focus, 25, at(10, 0));
        assert_eq!(
            upcoming(&timer),
            [
                Upcoming { at: at(10, 25), alert: Alert::FocusDone { break_minutes: 5, long: false } },
                Upcoming { at: at(10, 30), alert: Alert::BreakOver },
            ]
        );
    }

    #[test]
    fn the_fourth_focus_block_lists_the_long_break() {
        let mut timer = timer_with_streak_limit(4);
        timer.focus_streak = 3;
        timer.begin_at(Phase::Focus, 25, at(10, 0));
        assert_eq!(
            upcoming(&timer),
            [
                Upcoming { at: at(10, 25), alert: Alert::FocusDone { break_minutes: 15, long: true } },
                Upcoming { at: at(10, 40), alert: Alert::BreakOver },
            ]
        );
        assert_eq!(timer.focus_streak, 3, "listing the break doesn't count the block");
    }

    #[test]
    fn running_break_lists_only_its_end() {
        let mut timer = timer_with_streak_limit(4);
        timer.begin_at(Phase::LongBreak, 15, at(10, 25));
        assert_eq!(upcoming(&timer), [Upcoming { at: at(10, 40), alert: Alert::BreakOver }]);
    }

    #[test]
    fn paused_or_idle_timer_lists_nothing() {
        let mut timer = timer_with_streak_limit(4);
        assert!(upcoming(&timer).is_empty(), "idle");
        timer.begin(Phase::Focus, 25);
        timer.pause_now();
        assert!(upcoming(&timer).is_empty(), "paused");
    }

    fn migrated() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut conn).unwrap();
        conn
    }

    /// A timer for the seeded task 1, whose focus block started at 10:00.
    fn focus_started_at_ten(streak: u32) -> Timer {
        let mut timer = timer_with_streak_limit(4);
        timer.task_id = Some(1);
        timer.focus_streak = streak;
        timer.begin_at(Phase::Focus, 25, at(10, 0));
        timer
    }

    /// Rounded up like the display, because the `Instant` has already counted a few microseconds.
    fn secs_left(timer: &Timer) -> u64 {
        timer.remaining().as_secs_f64().ceil() as u64
    }

    /// (completed sessions, their started_at values)
    fn sessions(conn: &Connection) -> (i64, Vec<i64>) {
        let count = conn.query_row("SELECT count(*) FROM sessions WHERE completed = 1", [], |r| r.get(0)).unwrap();
        let mut stmt = conn.prepare("SELECT started_at FROM sessions").unwrap();
        let starts = stmt.query_map([], |r| r.get(0)).unwrap().collect::<std::result::Result<_, _>>().unwrap();
        (count, starts)
    }

    #[test]
    fn catch_up_leaves_a_phase_that_is_still_running() {
        let conn = migrated();
        let mut timer = focus_started_at_ten(0);
        let beans = catch_up(&conn, &mut timer, at(10, 10)).unwrap();
        assert_eq!(beans, 0);
        assert_eq!(timer.phase, Phase::Focus);
        assert_eq!(sessions(&conn).0, 0);
        assert!(timer.running_since.is_some());
        // 10 of 25 minutes have passed by the clock, even though this `Instant` just started.
        assert_eq!(secs_left(&timer), 15 * 60);
        assert_eq!(timer.banked.as_secs(), 10 * 60);
    }

    #[test]
    fn catch_up_logs_a_focus_block_that_ended_and_starts_its_break_from_then() {
        let conn = migrated();
        let mut timer = focus_started_at_ten(0);
        let beans = catch_up(&conn, &mut timer, at(10, 27)).unwrap();

        let (count, starts) = sessions(&conn);
        assert_eq!(count, 1);
        assert_eq!(starts, [at(10, 0).timestamp()], "logged with the block's real start");
        assert!(beans > 0, "the focus block pays beans");
        assert_eq!(timer.phase, Phase::ShortBreak);
        assert_eq!(timer.focus_streak, 1);
        assert_eq!(timer.last_focus_end, Some(at(10, 25)));
        assert_eq!(timer.ends_at, Some(at(10, 30)));
        // The break began at 10:25, so at 10:27 it has 3 of its 5 minutes left.
        assert_eq!(secs_left(&timer), 3 * 60);
        assert!(timer.running_since.is_some());
    }

    #[test]
    fn catch_up_goes_idle_when_the_break_ran_out_too() {
        let conn = migrated();
        let mut timer = focus_started_at_ten(0);
        catch_up(&conn, &mut timer, at(10, 40)).unwrap();
        assert_eq!(sessions(&conn).0, 1, "still only the one focus block");
        assert_eq!(timer.phase, Phase::Idle);
        assert_eq!(timer.focus_streak, 1);
        assert!(timer.ends_at.is_none() && timer.running_since.is_none());
    }

    #[test]
    fn catch_up_after_only_a_break_ended_logs_nothing() {
        let conn = migrated();
        let mut timer = timer_with_streak_limit(4);
        timer.task_id = Some(1);
        timer.begin_at(Phase::ShortBreak, 5, at(10, 25));
        let beans = catch_up(&conn, &mut timer, at(10, 31)).unwrap();
        assert_eq!((beans, sessions(&conn).0), (0, 0));
        assert_eq!(timer.phase, Phase::Idle);
    }

    #[test]
    fn catch_up_picks_the_long_break_after_the_fourth_block() {
        let conn = migrated();
        let mut timer = focus_started_at_ten(3);
        catch_up(&conn, &mut timer, at(10, 30)).unwrap();
        assert_eq!(timer.phase, Phase::LongBreak);
        assert_eq!(timer.focus_streak, 0);
        assert_eq!(secs_left(&timer), 10 * 60, "15 minute break, 5 already gone");
    }

    #[test]
    fn a_phase_ending_exactly_now_has_ended() {
        let conn = migrated();
        let mut timer = focus_started_at_ten(0);
        catch_up(&conn, &mut timer, at(10, 25)).unwrap();
        assert_eq!(timer.phase, Phase::ShortBreak);
        assert_eq!(sessions(&conn).0, 1);
    }

    #[test]
    fn catch_up_ignores_a_timer_that_isnt_running() {
        let conn = migrated();
        let mut timer = focus_started_at_ten(0);
        timer.pause_now();
        assert_eq!(catch_up(&conn, &mut timer, at(12, 0)).unwrap(), 0);
        assert_eq!(timer.phase, Phase::Focus);
        assert_eq!(sessions(&conn).0, 0);
    }

    #[test]
    fn relaunching_after_a_catch_up_doesnt_log_the_block_twice() {
        let conn = migrated();
        store::save(&conn, &focus_started_at_ten(0)).unwrap();

        let mut first = TimerState::default().0.into_inner().unwrap();
        restore_and_catch_up(&conn, &mut first, at(10, 27)).unwrap();
        assert_eq!(first.phase, Phase::ShortBreak);

        // Killed again before any periodic save: the next launch starts from what was saved.
        let mut second = TimerState::default().0.into_inner().unwrap();
        restore_and_catch_up(&conn, &mut second, at(10, 28)).unwrap();
        assert_eq!(sessions(&conn).0, 1);
        assert_eq!(second.phase, Phase::ShortBreak);
        assert_eq!(secs_left(&second), 2 * 60);
    }

    #[test]
    fn crossing_midnight_resets_even_if_gap_is_short() {
        let before = at(23, 50);
        let after = before + TimeDelta::minutes(15);
        assert!(!streak_survives(before, after));
    }
}
