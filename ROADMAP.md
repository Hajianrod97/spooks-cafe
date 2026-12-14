# Roadmap

Versions follow the original build steps: version 0.N = step N.

**Statuses:**

- `planned`: not started
- `built`: code in, not yet checked in the running app
- `verified`: checked in the running app
- `done`: verified and committed

Statuses marked *(inferred)* were reconstructed during adoption on 2026-12-03. Confirm them.

## v0.1: YouTube spike, done

- [x] Spike: hidden-window YouTube player chosen (`docs/youtube-spike.md`). `done`

## v0.2: Scaffold, done

- [x] App scaffold, SQLite schema, seed tasks. `done`

## v0.3: Timer, menu bar, notifications, done

- [x] 3a Timer engine. `done`
- [x] 3b Interruptions and persistence (quit, crash and sleep). `done`
- [x] 3c Menu bar. `done`
- [x] 3d Notifications and chime. `done`

## v0.4: Tasks, progress, settings, done

- [x] 4a Weekly progress. `done`
- [x] 4b Task editing. `done`
- [x] 4c Settings (chime, always on top, launch at login). `done`
- [x] 4d Session list and break notes. `done`
- [x] 4e All-time total (returned, not displayed yet) and export. `done`

## v0.5: Music

- [x] 5a YouTube. `done`
- [x] 5b Spotify. `done`
- [ ] 5c Local folder (optional). `planned`

## v0.6: The Spook cafe

- [x] 6a Scene, time-of-day sky and tint, tray icon. `done`
- [x] 6b Time-of-day hours in settings; animations paused while hidden. `done`
- [x] 6c Chalkboard menu and dialogs. `done`
- [x] 6d Music bar. `done` *(inferred: notes say "done" but not verified or committed)*
- [x] 6e Rename to Spook's Cafe, sign, drip, TV thumbnail. `done`
- [ ] 6f Scenes: crossfading panels, per-scene poses, table props. `verified`. The tables' idle pose is on trial.
- [ ] 6g Outside scene. `verified`
- [ ] 6h Mochi the ghost cat. `verified`

## v0.7: More functionality (asked for by the user)

- [ ] 7a To-do list and tabbed chalkboard. `verified`
- [ ] 7b-1 Report: Week. `verified`
- [ ] 7b-2 Report: Trends. `verified`
- [ ] 7c Cafe shop: beans, hats, decorations. `verified`
- [x] 7d Spotify artwork on the TV. `done`. Branch `feat/spotify-tv-artwork` (PR #2, merged).

## v0.8: Android port (cafe only)

Designed in a grilling round on 2026-12-09 (`SPEC.md` → Future). Three features on separate branches, each through `/feature` with a plan and the user committing after each step. The Mac build must stay unchanged after every step (`cargo test`, `cargo fmt --check`, `npm test`, `npm run lint`, and the Mac app still runs).

- [ ] 8a Scaffold and the cafe on the phone. `built`. Branch `feat/android-scaffold`. Foreground-only timer; runs on the user's phone (Galaxy S24+, Android 17) over wireless debugging. Not yet checked by the user on the Mac or the phone.
  - Toolchain (Android Studio, SDK and NDK, JDK, Rust targets, `tauri android init`). Small.
  - Gate the desktop-only plugins and stub the tray on mobile. Small.
  - Single-window handling and the mobile capability file. Small.
  - DB path via `app_data_dir()`. Small.
  - Hide the music bar on mobile. Small.
  - Touch UI: tap-to-select, safe-area insets, bigger scene arrows, portrait lock, back button, icons. Medium.
- [ ] 8b Background timer and alert. `built`. Branch `feat/android-background-timer`. `[hard]`: switch to Opus first. Tests first. The Rust logic is tested on the Mac; the alert, chime, vibration and catch-up are not yet checked on the phone.
  - End-timestamp model, recompute from the clock on open, scheduled phase-end notification, notification permission on the first Start focus. Large.
  - The alert channel with its own CC0 chime and vibration. Small.
- [ ] 8c Data safety and polish. `planned`
  - Export that works on Android. Small to medium.
  - Check Android Auto Backup for a sideloaded app. Small.
  - Release signing and Google's developer verification route, once the phone cafe has data worth keeping. Small to medium.

## Next versions (designed with the user first)

From `SPEC.md` → Future:

- Decorating, fleshed out: paintings, more items and slots, a placement editor
- Spook's poses, updated
- Sound effects
- Ongoing countdown notification on the phone (needs a foreground service), from the Android port.
- The wider platform for the user's daily-life apps: parked until the first Android checkpoint (v0.8, feature 1), then a grilling round.

**Open decision:** where the all-time total is shown (deferred from 4e to the overall UI design).

## Chores

- Frontend checks: Biome (format and lint) and Vitest (`timeOfDay`, `mochiArt`, hat art coverage): `done`. Branch `chore/biome-vitest` (PR #1, merged).

## Practice tickets (user)

From `SPEC.md` → Later: ghost customers, internet radio streams, automatic iCloud backup, session history for past weeks.
