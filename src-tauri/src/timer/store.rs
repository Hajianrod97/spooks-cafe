use std::time::Duration;

use chrono::{DateTime, Local, TimeZone};
use rusqlite::{params, Connection, OptionalExtension};

use super::{load_durations, Phase, Timer};
use crate::error::Result;

impl Phase {
    fn as_str(self) -> &'static str {
        match self {
            Phase::Idle => "idle",
            Phase::Focus => "focus",
            Phase::ShortBreak => "shortBreak",
            Phase::LongBreak => "longBreak",
        }
    }

    fn parse(s: &str) -> Phase {
        match s {
            "focus" => Phase::Focus,
            "shortBreak" => Phase::ShortBreak,
            "longBreak" => Phase::LongBreak,
            _ => Phase::Idle,
        }
    }
}

fn secs(n: i64) -> Duration {
    Duration::from_secs(n.max(0) as u64)
}

fn from_unix(secs: i64) -> DateTime<Local> {
    Local.timestamp_opt(secs, 0).single().unwrap_or_else(Local::now)
}

pub(super) fn save(conn: &Connection, timer: &Timer) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO timer_state
             (id, phase, task_id, length_secs, elapsed_secs, started_at, focus_streak, last_focus_end, ends_at)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            timer.phase.as_str(),
            timer.task_id,
            timer.length.as_secs() as i64,
            timer.elapsed().as_secs() as i64,
            timer.started_at.timestamp(),
            timer.focus_streak,
            timer.last_focus_end.map(|t| t.timestamp()),
            timer.ends_at.map(|t| t.timestamp()),
        ],
    )?;
    Ok(())
}

/// Loads the saved timer, always paused: time spent crashed, quit or asleep never counts as focus.
/// Returns the end time it was saved with, for the phone, where the clock kept running meanwhile.
pub(super) fn load(conn: &Connection, timer: &mut Timer) -> Result<Option<DateTime<Local>>> {
    let saved = conn
        .query_row(
            "SELECT phase, task_id, length_secs, elapsed_secs, started_at, focus_streak, last_focus_end, ends_at
             FROM timer_state WHERE id = 1",
            [],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, u32>(5)?,
                    row.get::<_, Option<i64>>(6)?,
                    row.get::<_, Option<i64>>(7)?,
                ))
            },
        )
        .optional()?;
    let Some((phase, task_id, length, elapsed, started_at, streak, last_focus_end, ends_at)) = saved else {
        return Ok(None);
    };

    timer.phase = Phase::parse(&phase);
    timer.task_id = task_id;
    // Re-read rather than save durations, so edits to the task's settings apply after a relaunch.
    if let Some(id) = task_id {
        timer.durations = load_durations(conn, id).unwrap_or_default();
    }
    timer.length = secs(length);
    timer.banked = secs(elapsed);
    timer.running_since = None;
    // Restored paused, so nothing is counting toward an end time.
    timer.ends_at = None;
    timer.started_at = from_unix(started_at);
    timer.focus_streak = streak;
    timer.last_focus_end = last_focus_end.map(from_unix);
    Ok(ends_at.map(from_unix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timer::TimerState;

    fn migrated() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate(&mut conn).unwrap();
        conn
    }

    fn fresh_timer() -> Timer {
        TimerState::default().0.into_inner().unwrap()
    }

    #[test]
    fn running_timer_restores_paused_at_elapsed_time() {
        let conn = migrated();
        let mut running = fresh_timer();
        running.task_id = Some(1);
        running.begin(Phase::Focus, 25);
        running.banked = Duration::from_secs(600);
        running.focus_streak = 2;
        save(&conn, &running).unwrap();

        let mut restored = fresh_timer();
        load(&conn, &mut restored).unwrap();
        assert_eq!(restored.phase, Phase::Focus);
        assert_eq!(restored.task_id, Some(1));
        assert!(restored.running_since.is_none(), "must restore paused");
        assert_eq!(restored.banked.as_secs(), 600);
        assert_eq!(restored.focus_streak, 2);
        assert_eq!(restored.durations.focus, 25, "durations re-read from the task");
    }

    #[test]
    fn running_break_restores_paused_with_its_phase_and_length() {
        let conn = migrated();
        let mut running = fresh_timer();
        running.task_id = Some(1);
        running.begin(Phase::LongBreak, 15);
        save(&conn, &running).unwrap();

        let mut restored = fresh_timer();
        load(&conn, &mut restored).unwrap();
        assert_eq!(restored.phase, Phase::LongBreak);
        assert_eq!(restored.length, Duration::from_secs(15 * 60));
        assert!(restored.running_since.is_none(), "must restore paused");
    }

    fn saved_ends_at(conn: &Connection) -> Option<i64> {
        conn.query_row("SELECT ends_at FROM timer_state WHERE id = 1", [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn a_running_timer_saves_its_end_time_but_restores_paused_without_one() {
        let conn = migrated();
        let mut running = fresh_timer();
        running.task_id = Some(1);
        let start = Local.with_ymd_and_hms(2026, 10, 7, 10, 0, 0).unwrap();
        running.begin_at(Phase::Focus, 25, start);
        save(&conn, &running).unwrap();
        assert_eq!(saved_ends_at(&conn), Some((start + chrono::TimeDelta::minutes(25)).timestamp()));

        let mut restored = fresh_timer();
        load(&conn, &mut restored).unwrap();
        assert!(restored.running_since.is_none(), "must restore paused");
        assert_eq!(restored.ends_at, None);
    }

    #[test]
    fn a_paused_timer_saves_no_end_time() {
        let conn = migrated();
        let mut timer = fresh_timer();
        timer.task_id = Some(1);
        timer.begin(Phase::Focus, 25);
        timer.pause_now();
        save(&conn, &timer).unwrap();
        assert_eq!(saved_ends_at(&conn), None);
    }

    #[test]
    fn migration_keeps_a_row_saved_before_it() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::migrate_to(&mut conn, 11).unwrap();
        conn.execute(
            "INSERT INTO timer_state (id, phase, task_id, length_secs, elapsed_secs, started_at, focus_streak)
             VALUES (1, 'focus', 1, 1500, 600, 1000, 2)",
            [],
        )
        .unwrap();

        crate::db::migrate(&mut conn).unwrap();

        let mut restored = fresh_timer();
        load(&conn, &mut restored).unwrap();
        assert_eq!(restored.phase, Phase::Focus);
        assert_eq!(restored.banked.as_secs(), 600);
        assert_eq!(saved_ends_at(&conn), None, "old rows have no end time");
    }

    #[test]
    fn nothing_saved_leaves_timer_idle() {
        let conn = migrated();
        let mut timer = fresh_timer();
        load(&conn, &mut timer).unwrap();
        assert_eq!(timer.phase, Phase::Idle);
    }
}
