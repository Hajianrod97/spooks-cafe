# Status

_Adopted into the builder harness on 2026-12-03. `/wrap` keeps this current._

## Now

v0.6 and v0.7 are fully built. Eight features are waiting for verification in the running app. The frontend checks chore (Biome and Vitest) is merged. Spotify artwork on the TV (7d) is built on `feat/spotify-tv-artwork`, waiting for its PR. `npm run lint` and `npm test` belong in every step's checks.

## Verification backlog

Check each in `npm run tauri dev`, then mark it `verified` in `ROADMAP.md`:

- [ ] 6f Scenes: panel crossfade, the ◀ ▶ arrows, per-scene poses, table props (and decide on the tables' idle pose, which is on trial)
- [ ] 6g Outside scene: doorway, sweeping pose, A-frame lettering, evening glow
- [ ] 6h Mochi: its spot in each scene, petting outside on a break, night glow
- [ ] 7a To-do list: add, tick, daily reset at midnight, delete; chalkboard tabs
- [ ] 7b-1 Report Week: navigator, donut, targets
- [ ] 7b-2 Report Trends: heatmap (keyboard too), streak, insights
- [ ] 7c Cafe shop: earning beans (focus, to-dos, targets), buying, hats, Decorate mode
- [ ] 7d Spotify artwork on the TV: art appears, changes within ~3 s of a skip, dims on pause, play button returns when Spotify quits or offline, YouTube's thumbnail still shows after switching back

## Next

1. Clear the verification backlog.
2. Now that `chore/biome-vitest` is merged, check in the app that the 32 buttons given `type="button"` still work (a form submit in Settings, the task editor and the music link), and that the Shop's Buy button and its tooltip still work.
3. Pick the next Future feature from `ROADMAP.md` and design it in a grilling round.

## Blockers

None known.
