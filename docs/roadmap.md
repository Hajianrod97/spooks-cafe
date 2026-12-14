# Roadmap

Statuses: `planned` → `built` (PR opened) → `verified` (every Done when criterion confirmed) → `done` (verified and merged). Statuses appear only in the version sections below. `/feature` marks `built`; `/wrap` moves the rest by rule. The user never edits this file.

Statuses marked *(inferred)* were reconstructed during adoption on 2026-12-14. Confirm them.

## Now

Last finished: 8b (background timer and alerts), merged as PR #6 but unchecked on the phone and the Mac. 8a is merged too, also unchecked. `chore/file-layout` (moving this repo to builder's layout) is in progress. The Mac and phone checks below block moving 8a and 8b to `verified`; the user does them.

## Verification backlog

- **feat/android-scaffold (8a)**
  - [ ] Mac smoke test (`npm run tauri dev`): menu bar countdown and menu work, closing the window only hides it, Settings shows all three toggles and they apply, history intact.
  - [ ] Phone: rotating it keeps portrait.
  - [ ] Phone: Shop → Buy → back cancels "Confirm?" and keeps the shop open, then back closes it (needs beans on the phone).
  - [ ] Phone: back in decorate mode with a spot menu open closes the menu, not the mode (needs an owned decoration).
  - [ ] Phone: tapping a chart slice or week selects it (needs sessions).
- **feat/android-background-timer (8b)**, all on the phone unless noted
  - [ ] Start focus: the explanation line appears; Allow shows Android's dialog; declining shows "Alerts are off".
  - [ ] Screen off through a focus end: the alert sounds, vibrates and arrives on time, then the break's end does too.
  - [ ] Swipe the app away mid-focus and reopen after the break has run out: the session is logged, beans paid, timer idle.
  - [ ] Pause or Discard: no alert arrives. Rotate and background the app mid-focus: the countdown stays right.
  - [ ] Mac: `LOFI_FAST=1 npm run tauri dev` still notifies and chimes at the end of a block.

## Next

1. Run the verification backlog above; then 8a and 8b become `verified`.
2. 8c: data safety and polish (export on Android, Auto Backup check, release signing; confirm `chime.wav` survives a release build).
3. `/fix` the open Android issues once they're GitHub issues (Settings card overflowing the phone's right edge; a native crash after `tauri android dev` relaunches).
4. `chore/why-comments`: move the technical reasons from the retired architecture doc into code comments.

## v0.1 to v0.4: done (YouTube spike, scaffold, timer with menu bar and notifications, tasks/progress/settings)

## v0.5: Music

- `done` **5a** YouTube
- `done` **5b** Spotify
- `planned` **5c** Local folder (optional)

## v0.6: The Spook cafe

- `done` **6a to 6e:** scene and time-of-day sky, hours in settings, chalkboard menu and dialogs, music bar, rename and sign *(inferred; the old notes marked 6d "done" without saying verified)*
- `done` **6f** Scenes: crossfading panels, per-scene poses, table props. The tables' idle pose is on trial.
- `done` **6g** Outside scene
- `done` **6h** Mochi the ghost cat

## v0.7: More functionality

- `done` **7a** To-do list and tabbed chalkboard
- `done` **7b-1** Report: Week
- `done` **7b-2** Report: Trends
- `done` **7c** Cafe shop: beans, hats, decorations
- `done` **7d** Spotify artwork on the TV (PR #2)

## v0.8: Android port (cafe only)

Designed 2026-12-09 (`docs/spec.md` → Android). The Mac build must stay unchanged after every step.

- `built` **8a** Scaffold and the cafe on the phone. Branch `feat/android-scaffold` (PR #5, merged): toolchain, gated desktop plugins and tray stub, single window, DB path, hidden music bar, touch UI. Foreground-only timer.
- `built` **8b** Background timer and alerts. Branch `feat/android-background-timer` (PR #6, merged) `[hard]`: end-timestamp model with catch-up from the clock, scheduled phase-end notifications with a synthesized chime, notification permission.
- `planned` **8c** Data safety and polish: export that works on Android, check Auto Backup for a sideloaded app, release signing and Google's developer verification route.

## Next versions (design with the user first; see `docs/spec.md` → Future)

- Decorating, fleshed out (paintings, more items and spots, a placement editor)
- Spook's poses, updated
- Sound effects
- Ongoing countdown notification on the phone
- The wider platform for the user's daily-life apps (after the first Android checkpoint)

**Open decision:** where the all-time total is shown (deferred from 4e to the overall UI design).

## Chores

- `done` **chore/biome-vitest:** frontend format, lint and tests (PR #1)
- `done` **chore/rustfmt**, **fix/csp-hardening:** Rust formatting and a content security policy
- `planned` **chore/file-layout:** move to builder's file layout (this branch)
- `planned` **chore/why-comments:** technical reasons into code comments
