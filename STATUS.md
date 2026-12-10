# Status

_Adopted into the builder harness on 2026-12-03. `/wrap` keeps this current._

## Now

8a (Android scaffold, the cafe on the phone) is `built` on `feat/android-scaffold`, in review as a PR. The cafe runs on the user's Galaxy S24+ (Android 17) as a debug build over wireless debugging: timer, tasks, to-dos, Report and shop, with music hidden, touch layout, portrait lock and the back button. The timer is foreground-only until 8b. The Mac build is unchanged by design (every change is `cfg`- or `IS_MOBILE`-gated), but the Mac app hasn't been launched on this branch yet.

## Verification backlog

8a, by the user:
- **Mac smoke test** (`npm run tauri dev`): menu bar countdown and menu, closing the window only hides it, Settings shows all three toggles and they apply, history intact.
- **Phone:** rotate it (stays portrait); Shop → Buy → back cancels "Confirm?" and keeps the shop open, then back closes it (needs beans on the phone); back in decorate mode with a spot menu open (needs owned decorations); tap a chart slice or week (needs sessions).

## Next

1. Merge the 8a PR after the checks above, then mark 8a `verified`.
2. 8b, background timer and alert (`[hard]`: switch to Opus first; tests first).
3. Android items logged in `DEFECTS.md` → Android: the Settings card overflowing the right edge, a native crash seen twice right after `tauri android dev` relaunches the app, the notification-permission console error (8b), and a back-stack timing race.
4. Still open from before: the tables' idle pose (6f), and tightening the content security policy (`base-uri`, `form-action`, a stricter test; logged in `DEFECTS.md` → Tooling and hardening). The CSP itself is set (fix/csp-hardening).

## Blockers

None known. Phone dev sessions need wireless debugging on and the phone on the Mac's Wi-Fi (`CLAUDE.md` → Commands); the debugging port changes, so reconnect with `adb mdns services` and `adb connect`.
