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
- [ ] 6f Scenes: crossfading panels, per-scene poses, table props. `built` *(inferred)*. The tables' idle pose is on trial.
- [ ] 6g Outside scene. `built` *(inferred)*
- [ ] 6h Mochi the ghost cat. `built` *(inferred)*

## v0.7: More functionality (asked for by the user)

- [ ] 7a To-do list and tabbed chalkboard. `built` *(inferred)*
- [ ] 7b-1 Report: Week. `built` *(inferred)*
- [ ] 7b-2 Report: Trends. `built` *(inferred)*
- [ ] 7c Cafe shop: beans, hats, decorations. `built` *(inferred)*
- [ ] 7d Spotify artwork on the TV. `built`. Branch `feat/spotify-tv-artwork`.

## Next versions (designed with the user first)

From `SPEC.md` → Future:

- Decorating, fleshed out: paintings, more items and slots, a placement editor
- Spook's poses, updated
- Sound effects

**Open decision:** where the all-time total is shown (deferred from 4e to the overall UI design).

## Chores

- Frontend checks: Biome (format and lint) and Vitest (`timeOfDay`, `mochiArt`, hat art coverage): `built`. Branch `chore/biome-vitest`.

## Practice tickets (user)

From `SPEC.md` → Later: ghost customers, internet radio streams, automatic iCloud backup, session history for past weeks.
