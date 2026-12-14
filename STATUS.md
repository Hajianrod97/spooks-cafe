# Status

_Adopted into the builder harness on 2026-12-03. `/wrap` keeps this current._

## Now

8a (Android scaffold, the cafe on the phone) is `built` on `feat/android-scaffold`, in review as a PR. The cafe runs on the user's Galaxy S24+ (Android 17) as a debug build over wireless debugging: timer, tasks, to-dos, Report and shop, with music hidden, touch layout, portrait lock and the back button. The timer is foreground-only until 8b. The Mac build is unchanged by design (every change is `cfg`- or `IS_MOBILE`-gated), but the Mac app hasn't been launched on this branch yet.

8b (background timer and alert) is `built` on `feat/android-background-timer`, in review as a PR. On the phone the timer keeps counting by the clock: it stores `ends_at`, catches up on launch and after a gap (a finished focus block is logged completed at its scheduled end, the break counts from then), and schedules the focus-end and break-end alerts as local notifications with a synthesized chime (`design/chime/build.mjs`), vibration and `USE_EXACT_ALARM`. The notification permission is asked from a short line with Allow / Not now once a timer runs; a decline leaves an "Alerts are off" note. The Mac build behaves as before. Open from review: release builds may strip `chime.wav` (check in 8c), and a phone sleep under 5 s isn't caught up (both in `DEFECTS.md`).

## Verification backlog

8a, by the user:
- **Mac smoke test** (`npm run tauri dev`): menu bar countdown and menu, closing the window only hides it, Settings shows all three toggles and they apply, history intact.
- **Phone:** rotate it (stays portrait); Shop → Buy → back cancels "Confirm?" and keeps the shop open, then back closes it (needs beans on the phone); back in decorate mode with a spot menu open (needs owned decorations); tap a chart slice or week (needs sessions).

8b, by the user, on the phone (none of it is checked yet):
- Start focus: the explanation line appears; Allow shows Android's dialog; declining shows "Alerts are off".
- Screen off through a focus end: the alert sounds, vibrates and arrives on time, then the break's end does too.
- Swipe the app away mid-focus, reopen after the break has run out: the session is logged, beans paid, timer idle.
- Pause or Discard: no alert arrives. Rotate and background the app mid-focus: the countdown stays right.
- Mac: `LOFI_FAST=1 npm run tauri dev` still notifies and chimes at the end of a block.

## Next

1. Merge the 8a PR after the checks above, then mark 8a `verified`.
2. Merge the 8b PR after the phone and Mac checks above, then mark 8b `verified`. Then 8c, data safety and polish (also verify `chime.wav` survives a release build).
3. Android items logged in `DEFECTS.md` → Android: the Settings card overflowing the right edge, a native crash seen twice right after `tauri android dev` relaunches the app, and a back-stack timing race.
4. Still open from before: the tables' idle pose (6f), and tightening the content security policy (`base-uri`, `form-action`, a stricter test; logged in `DEFECTS.md` → Tooling and hardening). The CSP itself is set (fix/csp-hardening).

## Blockers

None known. Phone dev sessions need wireless debugging on and the phone on the Mac's Wi-Fi (`CLAUDE.md` → Commands); the debugging port changes, so reconnect with `adb mdns services` and `adb connect`.
