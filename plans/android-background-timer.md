# 8b Background timer and alert (Android)

**Goal:** on the phone, the timer keeps counting by the clock while the screen is off or the app is killed, and a phase end alerts through a scheduled notification with the app's own chime and vibration. Today `suspended_since` pauses focus every time the screen turns off, and Android gets no alert at all. The Mac build behaves exactly as before.

**Contract:**
- DB: migration `012_timer_ends_at.sql` adds `timer_state.ends_at INTEGER` (unix seconds, NULL unless running).
- Rust: `Timer.ends_at: Option<DateTime<Local>>`, `Timer::following_break()`, `timer::upcoming(&Timer) -> Vec<Upcoming>`, `timer::catch_up(conn, &mut Timer, now) -> Result<i64>` (beans paid), `alerts::message(&Alert)`, `alerts::schedule(app, Vec<Upcoming>)` (mobile: cancel ids 1 and 2, then schedule; desktop: no-op).
- Tauri commands (both platforms, called only on mobile): `notification_permission() -> "granted" | "denied" | "prompt"`, `request_notification_permission()` (async).
- Android: notification channel `phase-end` (high importance, vibration, sound `res/raw/chime.wav`), `USE_EXACT_ALARM` in the main `AndroidManifest.xml`, `notification:default` in `capabilities/mobile.json`.
- New script: `node design/chime/build.mjs` writes `chime.wav`.

**Security review:** on: it adds Android permissions (`USE_EXACT_ALARM`, the runtime notification permission), widens the mobile capability with `notification:default`, and adds two IPC commands.

## Affects

- `src-tauri/src/timer.rs` `apply`, `transition`, `advance`, `restore`: every timer action and the ticker. If `ends_at` is set or cleared in the wrong place, the phone countdown or the schedule drifts. The desktop ticker's sleep pause must stay exactly as it is (ARCHITECTURE → Timer, "Sleep").
- `src-tauri/src/timer/store.rs` `save` and `load`: the restore-paused behavior on the Mac, which is pinned by `running_timer_restores_paused_at_elapsed_time`. The new column must not change it.
- `src-tauri/src/db.rs` `MIGRATIONS`: the release DB on the Mac migrates too, so the change must be additive and nullable.
- `shop::award_focus` and the `sessions` table: catch-up logs completed sessions and pays beans through the same `complete_focus`. Reports, progress, export and the week target all read those rows, and `started_at` decides which week a session counts toward.
- `src-tauri/src/alerts.rs` `fire`: the Mac notification and chime are unchanged. On mobile the ticker no longer posts, because the scheduled notification already did.
- `src-tauri/src/lib.rs` `setup` (channel creation, rescheduling after restore) and `invoke_handler`.
- `src/cafe/Scene.tsx` counter area, and `cafe.css` (global CSS, see memory: preview with every stylesheet).
- `capabilities/mobile.json`: fixes DEFECTS → Android "notification.is_permission_granted not allowed".

## Steps

1. **Pin today's timer behavior** `[tests]`. **Tests** in `timer.rs`/`store.rs`: the `next_break` sequence with `long_break_every = 4` (short ×3, long, then the streak resets to 0); `go_idle` clears length, banked and running; `pause_at` on a paused timer returns false and changes nothing; a saved break restores paused with its phase and length. **Check:** all pass on unchanged code; `cargo test`, `cargo fmt --check`.

2. **End timestamp and the upcoming schedule** `[hard]`. Add `ends_at` (set in `begin` to start + length, set on Resume to now + remaining, cleared in `pause_at` and `go_idle`), migration 012, and save/load of the column. Desktop `load` still restores paused and drops `ends_at`. Add `following_break()` (the peek that `next_break` now uses) and a pure `upcoming()`: focus running → `FocusDone` at `ends_at` plus `BreakOver` at `ends_at` + the following break's length; break running → `BreakOver` at `ends_at`; paused or idle → empty. `begin_at(phase, minutes, started_at)` lets the tests pin wall times. **Tests:** `ends_at` equals start + length; pause clears it; resume sets now + remaining; save/load round-trips the column, and desktop load still comes back paused with `ends_at` None; `upcoming` for focus (short and long break picked by the streak), for a break, and for paused or idle; the migration runs on a DB that holds a saved row (`queries_match_schema` pattern). **Check:** `cargo test`, fmt, plus the step 1 tests.

3. **Catch up from the clock on the phone** `[hard]`. `catch_up(conn, timer, now)`: if `ends_at > now`, the timer re-anchors running with remaining = `ends_at - now`. If a focus block ended, it is logged completed through `complete_focus`, with `last_focus_end = ends_at`, and the break begins at `ends_at` (`begin_at`). If that break has also ended, the timer goes idle. If only a break ended, the timer goes idle. Returns the beans paid, and fires no alert. Wiring, `#[cfg(mobile)]` only: in `advance`, a detected gap calls `catch_up` instead of `pause_at`; `restore` calls `catch_up` after `load` when `ends_at` was saved. **Tests (Mac, pure):** still running; focus ended → one completed session with the original `started_at`, beans paid, break running with the right remaining; focus and break both ended → idle, one session, streak counted; only a break ended → idle with no session; the fourth block picks the long break; `now == ends_at` counts as ended. **Check:** `cargo test`, fmt, and `npm run tauri android build -- --apk --debug --target aarch64`, which compiles the `cfg(mobile)` wiring.

4. **Alert channel, chime and scheduling.**
   - `design/chime/build.mjs`: plain Node, no packages. It writes a 16-bit mono WAV of about 1.2 s (a few bell partials with exponential decay and a short fade-in) to `src-tauri/gen/android/app/src/main/res/raw/chime.wav`.
   - `alerts.rs`: extract `message()`, used by `fire` and by `schedule`. The notification in `fire` becomes desktop-only. `schedule` on mobile cancels ids 1 and 2, then schedules each `Upcoming` with `Schedule::At { allow_while_idle: true }` on channel `phase-end`. Errors are logged, not swallowed.
   - Mobile `setup` creates the channel.
   - `apply` calls `alerts::schedule(app, upcoming)` after `publish`, outside the locks, with `upcoming` taken under the lock. `setup` calls it once after the restore.
   - The manifest gets `USE_EXACT_ALARM`; `mobile.json` gets `notification:default`.

   **Tests:** `message()` text for both alerts (pins today's Mac wording). **Check:** `cargo test`, fmt, the Android build, and `npm run tauri dev` still chimes on the Mac with `LOFI_FAST=1`.

5. **Notification permission on the first Start focus.** Two Rust commands wrap `permission_state` and `request_permission` (the async one runs off the main thread). `src/useAlertPermission.ts` is one hook. A pure `alertNote(permission, phase, dismissed)` returns `"ask" | "off" | null`. Scene shows the line under the controls (mobile only):
   - "Spook can ping you when focus ends, even with the screen off." with [Allow] [Not now].
   - After a decline: "Alerts are off · turn them on in Android settings".
   - "Not now" hides the line until the next launch.

   **Tests (Vitest, `alertNote.test.ts`):** prompt while running → ask; prompt while idle → null; dismissed → null; denied → off; granted → null. **Check:** `npm test`, `npm run lint`, and the Mac UI unchanged (the line is gated by `IS_MOBILE`).

6. **Docs.** `docs/ARCHITECTURE.md` → Timer (end timestamp, mobile catch-up), Alerts (channel, scheduling, chime build) and Android (drop "until 8b" lines). `SPEC.md` gets the decisions: the synthesized chime, the Allow / Not now line, `USE_EXACT_ALARM`, and the plugin's fallback to inexact alarms. `DEFECTS.md`: close the capability entry. **Check:** all checks.

7. **Review fix F-1: a declined request shows "Alerts are off".** Android reports `prompt-with-rationale` after a first decline, which the page treats as "prompt", so the question came back. `alertNote` gets a fourth argument, `declined`: a permission still `"prompt"` with `declined` set returns `"off"`. `useAlertPermission` sets `declined` when a request comes back not `granted`, and keeps it when the foreground refresh (which fires as Android's dialog closes) reads `prompt` again. **Tests (`alertPermission.test.ts`):** prompt + declined → off; granted + declined → null (the user turned it on in Android's settings); idle + declined → null; the existing cases pass `declined = false`. **Check:** `npm test`, lint, types.
8. **Review fixes S-1, F-3, F-2, F-4.** `mobile.json` swaps `notification:default` for `notification:allow-is-permission-granted`, the only call the plugin's startup script makes (S-1). `ARCHITECTURE.md` line 33 and the comment above `restore` in `timer.rs` say the Mac restores paused and the phone catches up (F-3). `ARCHITECTURE.md` mentions the declined note. This plan records that the permission line lives in App's `.below` area, not in Scene or `cafe.css`, and that the pure module is `alertPermission.ts` (F-2). `DEFECTS.md` gets F-4: a phone sleep under 5 s doesn't trigger catch-up, so the `Instant` can lag the clock by those seconds. **Tests:** none new (a config value and wording); the Android build proves the narrower permission id exists and the capability still validates. **Check:** all checks plus `npm run tauri android build -- --apk --debug --target aarch64`.

## Dependencies

None. `tauri-plugin-notification` 2.5.1 is already in the project, and its Android side has scheduling, channels and permission requests. The chime script uses only Node's standard library.

## Out of scope

- An ongoing countdown notification: it needs a foreground service and is already in Future.
- Changing desktop sleep behavior.
- Notification actions (Pause or Skip from the notification).
- An in-app chime on the phone.
- 8c (export, backup, signing).
- The drag-region log on touch: it's in the deferred wrap, paired with 8b, but it's a separate fix.

## Risks

- **Mobile `cfg` code isn't covered by `cargo test` on the Mac.** All the logic is pure and tested on the Mac; the `cfg(mobile)` lines only call it, and the Android build compiles them. The user checks on the phone:
  - Screen off through a focus end: the alert sounds and vibrates on time.
  - Swipe the app away mid-focus and reopen after the break: the session is logged and the timer is idle.
  - Pause: no alert.
  - Reboot mid-focus: the alert may or may not survive. The plugin has a boot receiver; catch-up covers both cases.
- **Exact alarms:** without the exact-alarm permission the plugin silently falls back to inexact alarms, which can be minutes late. `USE_EXACT_ALARM` is granted at install on Android 13+. Play limits it to alarm and timer apps, which a Pomodoro is, and a sideloaded app isn't reviewed.
- **A channel's sound is fixed at creation.** Changing the chime later needs a new channel id. This is noted in ARCHITECTURE.
- **Clock changes on the phone:** `ends_at` is wall time, so a manual clock change shifts it. Accepted; NTP corrections are tiny.

## Why

- **Keep `Instant` between gaps and use the wall clock only across them.** The Mac counts exactly as today. The phone diverges only at the two points where `Instant` is wrong: Android's monotonic clock stops in deep sleep, and nothing runs while the app is killed. A full switch to wall time would change desktop behavior for no gain.
- **Schedule both alerts at Start focus.** If the app is killed mid-focus, nothing is running when the focus ends to schedule the break's end. The break follows automatically, so its end is known up front. Pause, Discard and End break cancel both.
- **No ticker notification on mobile:** a second post at the same moment would sound twice.
- **The permission goes through Rust commands, not the JS plugin package:** this adds no npm dependency, and the state check sits next to the other Rust commands.
