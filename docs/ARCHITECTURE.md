# Architecture

How Spook's Cafe is put together and why. Read the section you need; the critical rules are also in `CLAUDE.md`. Product decisions live in `SPEC.md`, and progress in `ROADMAP.md` and `STATUS.md`.

**Overview.** Tauri 2 app. Rust (`src-tauri/src/`) owns all state and the database, and exposes commands and emits events. React + TypeScript (`src/`) renders, with one hook per area (`useTimer`, `useMusic`, `useShop`, ...).

## Storage and migrations

- SQLite via rusqlite in Rust (`src-tauri/src/db.rs`). Migrations live in `src-tauri/migrations/` and run via `PRAGMA user_version`. `db::migrate_to` lets tests stop part-way through the migrations.
- Core schema: `tasks`, `sessions` (user-written), and a single-row `settings`.
- Migrations in order:
  - 002 `timer_state`
  - 003 adds `chime`, `always_on_top`
  - 004 music source, custom URL and volume (never `playing`)
  - 005 `Service`
  - 006 time-of-day hours and `scene_time`
  - 007 `scene`
  - 008 `todos`
  - 009 `daily`, `deleted_at` and `todo_ticks`
  - 010 `week_targets`
  - 011 the shop tables
- Debug builds use `lofi-focus-dev.db`; release builds use `lofi-focus.db`.
- The data folder keeps the "Lofi Focus" name; see the naming note in `CLAUDE.md`.
- The YouTube spike that chose the hidden-window approach is written up in `docs/youtube-spike.md`. The spike app itself was deleted.

## Timer

- The engine is in `src-tauri/src/timer.rs`. Rust owns the timer and pushes `"timer"` events; React subscribes through `useTimer`.
- All user actions go through `timer::apply(Action)`. Never touch UI while holding the timer lock (see the comment in `timer.rs`).
- `tick()` returns a `TickOutcome`, and the ticker fires alerts only after releasing the lock.
- **Persistence** (`src-tauri/src/timer/store.rs`, table `timer_state`):
  - Saved every 5 s, on every change, and on quit (`RunEvent::Exit`).
  - Restores paused.
- **Sleep:** detected as a gap of more than 5 s between ticks on either clock (wall or `Instant`). The timer pauses as of the last awake tick. Phases that would end during sleep pause instead, so they don't alert.
- Tick failures are sent as `timer-error` events.
- **App Nap:** `src-tauri/src/app_nap.rs` opts out while the timer runs, driven from `publish`. Otherwise throttled ticks look like sleep and pause the timer.
- **Fast dev mode:** `LOFI_FAST=1` makes minutes run as seconds. `npm run db:clear-sessions` deletes the fake sessions it logs (dev DB only).

## Menu bar (tray)

- `src-tauri/src/tray.rs` holds the menu bar title and a phase-aware menu. The title shows just the clock next to a Spook template icon (`src-tauri/icons/tray.png`, rendered from `design/spook/tray-icon.svg`; it needs tauri's `image-png` feature).
- There's one task submenu: `Start focus` when idle, `Continue focus` during a break, and a break also offers `End break`. It lists all tasks, last-used first and checkmarked.
- The menu is rebuilt only when phase, running state or task changes. Task changes force a rebuild with `tray::refresh`, called after the db lock is released.
- A play/pause music item. For Spotify there's also ⏭ Next track.
- Closing the window hides it and drops the Dock icon (Accessory policy).

## Alerts

- `src-tauri/src/alerts.rs` posts a silent notification via `tauri-plugin-notification`, and plays a chime with `afplay` (the system Glass sound) when a phase ends on its own.
- The chime toggle is `settings.chime`.
- In dev, notifications post as Terminal (plugin behavior). The built `.app` asks for its own permission.

## Window and shell

- The main window is `visible: false` in `tauri.conf.json` and shown in `setup` unless the app was launched with `--hidden`.
- It opens 960 wide (the whole scene); the 480 minimum crops the sides.
- `tauri-plugin-window-state` remembers size and position for the main window only, never visibility, so `--hidden` still works.
- `titleBarStyle: Overlay`.
- **Launch at login:** `tauri-plugin-autostart` (a LaunchAgent that passes `--hidden`). macOS owns that state; it isn't in the db.
- `lib.rs` emits `window-visible` from `show_main_window` and the close handler (React `useWindowVisible`). The scene adds `.paused` to freeze its CSS animations while hidden.
- **App icon:** Spook on a coffee break with headphones on a sunset tile.
  - Source: `design/spook/app-icon.svg` from the Spook build, rasterized to `app-icon.png`.
  - `npm run tauri icon design/spook/app-icon.png` turns it into `src-tauri/icons/`. Delete the `android/` and `ios/` folders it also writes. `tray.png` is separate and untouched.

## Tasks, progress, settings, sessions, export

- **Weekly progress** (`src-tauri/src/progress.rs`, `weekly_progress`): local Monday 00:00 bounds via chrono, DST-safe. It also returns `allTimeMinutes`, which isn't displayed yet. `useWeeklyProgress` refetches whenever the timer phase changes.
- **Tasks** (`tasks.rs`): `create_task`, `update_task`, `archive_task`.
  - Validated in Rust (`Error::InvalidInput`).
  - Each calls `tray::refresh` after the db lock is released.
  - `TaskEditor.tsx` uses a native `<dialog>`. There's no unarchive UI yet.
- **Settings** (`src-tauri/src/settings.rs`): `get_settings` / `update_settings`. `update_settings` emits `settings` (React `useSettings`). `SettingsDialog.tsx`; dialogs share `useModal`.
- **Sessions** (`src-tauri/src/sessions.rs`): `week_sessions`, `latest_session`, `update_session`, `delete_session`.
  - Start time and the completed flag aren't editable.
  - A session can move only to an active task, or keep its archived one.
  - `SessionsDialog.tsx` shows this week only; past weeks are the History "Later" ticket.
  - `NotePrompt.tsx` appears during a break and notes `latest_session`.
  - Session edits call `useWeeklyProgress().reload`, since they don't change the timer phase.
- **Export** (`src-tauri/src/export.rs`, `export_data(format)`): writes all tasks and sessions (JSON) or sessions only (CSV) to ~/Downloads and reveals the file in Finder. The buttons are in the sessions dialog.

## Music

- `src-tauri/src/music.rs` holds state and commands. `change()` mirrors `timer::apply`.
- `Service` is YouTube or Spotify; only one plays at a time.
- React: `useMusic` is called once in App and passed down. `MusicBar.tsx` (a dark strip with drawn icons) takes it as props, and App also passes `playing` to the scene.

**YouTube** (`music/youtube.rs`)

- A hidden `yt-player` window is created on first play and kept.
- It uses desired-state control: an initialization script keeps the page's `<video>` matching `{playing, volume}` in its sessionStorage, and commands only update that state.
- The player window has no capability, so YouTube pages can't call Tauri commands.
- The sign-in window reloads the player when it closes.
- The window closes on a service switch and after 10 minutes paused.
- **Thumbnails** (`music::youtube_thumbnail` → `youtube::thumbnail`): a `watch?v=` link maps straight to its ytimg thumbnail. Otherwise curl fetches the page and reads `og:image`, accepting only `https://i.ytimg.com/`. `useTvThumbnail` refetches only when the station changes, and `.tv-screen` overlays the TV above the room tint.

**Spotify** (`music/spotify.rs`)

- Drives the Spotify app with `osascript`. `ensure_installed` runs before any `tell`, and `is running` checks don't launch the app.
- A 3 s watcher adopts state changed inside Spotify, except within 3 s of our own command (`COMMAND_SETTLE`).
- **Artwork:** the same AppleScript that reads state also returns `artwork url of current track` as its 4th line. `parse_status` (pure, unit-tested) keeps it only if it starts with `https://i.scdn.co/`, and the watcher puts it in `MusicSnapshot.artwork_url` (not stored, cleared when the service isn't Spotify). `useTvThumbnail` returns it as is for Spotify, so there's no fetch: the webview loads the CDN image directly (`csp` is null). It reuses `.tv-screen`, so it's cropped by `object-fit: cover`, dims when paused, and falls back to the drawn play button if it fails to load.
- `src-tauri/Info.plist` adds `NSAppleEventsUsageDescription`.
- In dev, macOS attributes the Automation permission to the app at the top of the process chain (VS Code when run from its terminal), so the prompt and the System Settings entry say Visual Studio Code. The built `.app` asks under its own name.

## Art pipeline

- All art is SVG generated by build scripts straight into `src/assets/`: `node design/spook/build.mjs`, `node design/cafe/build.mjs` and `node design/shop/build.mjs` (which writes to `src/assets/shop/`).
- `design/` keeps the scripts and preview pages. Never hand-edit generated SVGs.
- Fonts are bundled via `@fontsource`:
  - Fredoka for the UI
  - Kalam for chalk (Patrick Hand was too clean, and a grain filter hurt readability)
  - Patrick Hand for the neon sign only
- Vite inlines SVGs under 4 KB as `data:` URIs, so every CSS `url()` (e.g. in masks) must be quoted. `maskTo` quotes its `url()`. Unquoted masks once made the front tint cover the whole stage.

## Scenes

- `src/cafe/scenes.ts` lists the scenes left to right: art layers, skies and window rect. Outside comes first.
- `Scene.tsx` renders one `.panel` per scene, stacked in a `.strip` and crossfaded (a pan was tried and dropped), under a fixed `.overlay` holding the sign, the buttons, ⚙ and the ◀ ▶ arrows.
- Transitions switch on only after the first click.
- `useScene` reads and writes `scene` (`src-tauri/src/scene.rs`).
- **Stacking:** inside a 960×340 `.stage` centered in the scene: sky → back wall → tint → Spook → counter → tint. Tints are masked to their room layer, inline per scene, so the sky and Spook keep their colors.
- **Layout contract** (`SPEC.md` Scenes): a plain wall top center, Spook's spot under it, a calm bottom band.
- **Drag regions:** Tauri drag regions only fire on the pressed element itself, so `.scene`, `.stage` and `.counter` all carry `data-tauri-drag-region`, and art layers are `pointer-events: none`.
- **Time of day:** `morning_start` … `night_start` are hours that must be strictly increasing, and night wraps. `scene_time` is `auto` or a pinned time of day.
- **Sky:** `pixelSky(t, window, bodyCol?)` in `design/cafe/build.mjs` fills any window by tiling the 33-column patterns.
- **Counter details:** the neon sign text is in `.sign`, and a `.drip` CSS animation drops under the espresso spout.
- **Optional layers:**
  - `SceneArt.glow`, drawn above the back tint in the evening and at night.
  - `SceneArt.lettering`: HTML text over a board drawn in the back layer, because an SVG shown as `<img>` can't use web fonts. It's drawn before the back tint so it darkens with its board.
- **Outside scene**
  - Art: `outside-back/glow.svg` and `outside-sky-<time>.svg`.
  - Spook floats in an open doorway with nothing in front, so `SceneArt.front` is optional (no front layer or front tint). He floats 16 px lower there, via `spookDrop`.
  - The outside break pose draws the petting arm, mitt and hearts. The to-go cup was removed.
  - The lettering is the cafe's name on the sidewalk A-frame. Keep it in step with `AFRAME` in the builder; the glow layer masks the window light off the A-frame with the same outline.

## Spook

- `Spook.tsx` `poseFor(timer)`: when paused, sleep wins. He renders only in the active panel.
- **Poses**
  - Each scene has its own pose set (`SceneArt.poses`): `COUNTER_POSES`, `TABLE_POSES`, `OUTSIDE_POSES`. Outside focus means sweeping the pavement without headphones.
  - The build writes `spook-<pose>.svg` for the counter and `spook-<pose>-<scene>.svg` otherwise.
  - Things standing on the table go in `-props.svg`, rendered above the front tint as a still `.spook-props`.
- **Placement:** `SceneArt.spookDrop` and `PoseArt.offset` become the CSS variables `--spook-drop` / `--spook-shift` (via `spookPlace` in `Scene.tsx`). Every Spook-following `top` / `left` in `cafe.css` must add them. It's a `top` offset because his bob owns `transform`.
- **Overlays**
  - The ♪ notes (`spook-notes.svg`) show while music plays in poses where he wears headphones (`PoseArt.headphones`).
  - `held` overlays (`spook-<name>-held.svg`, written with the pose's transform) are things he holds that move on their own. They render as a bobbing `.spook` wrapper around a swishing `.spook-held` image, because two animations can't share one element's `transform`.
  - The Fragment is keyed by pose and hat, so everything mounts together and bobs in step.
- **Hats:** `hat-<hat>-<pose>[-table].svg` from the Spook build. Headphones are redrawn over the hat, with a raised band for snug hats (`RAISED_BAND`). `hatArt` maps scene → file suffix via `POSE_SUFFIX`. Hats change by clicking Spook (`.spook-hit` in the overlay).

## Mochi (ghost cat)

- Art: `mochi-curled.svg` and `mochi-petted.svg` from `design/spook/build.mjs`. Small boxes at Spook's scale with the base on the bottom edge, palette `M`, and the outline drawn twice (blurred for the glow via an SVG filter, crisp on top).
- `src/cafe/mochi.ts`:
  - `MOCHI_SPOTS` holds each scene's spot, with a back or front layer.
  - `mochiArt(scene, pose)`: petted only outside on a break.
- It's drawn after the tints so it keeps its colors, with its own `mochi-float` bob and a night drop-shadow glow.
- Outside it sits behind Spook so his petting mitt lands on its head.

## Chalkboard

- `src/cafe/Chalkboard.tsx` owns the tabs (ARIA tab pattern; the section is stored in localStorage `chalkboard-section`) and `useTodos`, kept there so switching tabs doesn't refetch.
- Sections: `MenuSection.tsx`, `TodoList.tsx` and `ReportSection.tsx`. Styles are in `menu.css`.
- **Menu:** native radios, kept but visually hidden. Row focus is shown via `:has(input:focus-visible)`, and the menu is locked during focus. The unit icon is `SpookFace.tsx`, an inline SVG in `currentColor`.
- **To-dos** (`src-tauri/src/todos.rs`): `list_todos`, `add_todo`, `set_todo_done`, `delete_todo`.
  - Each returns the whole list. Delete only hides (`deleted_at`).
  - "Today" uses `progress::local_midnight`. `set_done` takes `now` and `today` so tests can cross midnight.
  - `useTodos` refetches when the window is shown and at local midnight.
  - `src/TodoEditor.tsx` is portalled to `<body>` so it doesn't inherit the board's chalk styles.
- **Report**
  - **Week view:** `src-tauri/src/report.rs` `report_week(weeksAgo)`, using `week_bounds`. Habit days are bucketed by each day's own local midnight. `week_targets` rows are recorded by `weekly_progress` on the first load of a week and updated by task edits; with no row, the current target applies.
  - **Trends:** `src-tauri/src/report/trends.rs` `report_trends`.
    - The heatmap runs from the Monday 15 weeks back through today.
    - `streak()` is a pure function over a date set; today stays pending until midnight.
    - Insights cover all sessions, and per-task data covers 8 weeks via `task_weeks`.
  - **React:** generic `useReport<T>` (ignores stale replies), `ReportSection.tsx` (a Week/Trends `.chalk-switch`, view stored in localStorage `report-view`, with the ◀ week ▶ navigator as the status line), `WeekView.tsx`, `TrendsView.tsx`, and `Donut.tsx` (hand-drawn SVG, at most 6 slices, the rest folded into "Other").
  - `Heatmap.tsx` uses one Tab stop and arrow keys. `week.ts` holds `hours` and `weekLabel`. `Chalkboard` takes `phase`.
  - Task colors fail color-blind separation on the dark board (System Design ↔ Job Search ΔE 1.7 deutan), so charts never rely on color alone; the legend is always named.

## Dialogs and controls

- Dialogs (`.editor`) and `NotePrompt` are styled as cream cards in `App.css`; the dialog components themselves are unchanged.
- Controls have no global look. `App.css` only gives `input` / `button` the app's font and a pointer cursor, and each surface styles its own controls and keyboard focus:
  - board: dashed chalk
  - scene: dashed cream
  - cream cards: solid ink
  - music strip: lavender
  - text fields: border color

## Cafe shop

- **Tables** (migration 011): an append-only `bean_ledger` (balance = sum), `owned_items`, `placements(slot_id PK, item_id UNIQUE)`, and `settings.hat`. The migration backfills history.
- **Idempotent awards:** a unique `ref` plus `INSERT OR IGNORE`. The refs are `session:<id>`, `todo:<id>`, `todo:<id>:<midnight>`, `target:<task>:<Monday date>` and `item:<id>`.
- `src-tauri/src/shop.rs` holds the rules, catalog and slots. Ids must match `src/cafe/shop.ts`.
- `timer::complete_focus` and `todos::set_done` award beans inside the same transaction as the session or tick. Then `shop::publish_earned` emits `shop` + `beans-earned` after the locks are released.
- **React**
  - `useShop` (one instance in App), `ShopDialog.tsx` (buying only) and `BeanIcon.tsx`.
  - A bean button next to ⚙ shows a "+N" float.
  - Decorate mode (the brush under ⚙, `DecorateSpots.tsx`) and hat picking both use the shared `PickMenu.tsx`.
  - `Scene.tsx` renders decorations per slot, each with its own tint masked to itself and lit `-glow` art above it in the evening and at night.
- `npm run db:grant-beans` adds 1000 beans to the dev DB only.

## Testing and previews

- Rust tests sit next to the code. `db::migrate_to` stops migrations part-way.
- Report tests backdate the seeded tasks' `created_at`, since the seeds are created "now".
- **Frontend tests:** Vitest (`npm test`) covers pure functions only, with `*.test.ts` next to the code. It reuses `vite.config.ts`, so SVG imports and `import.meta.glob` work as in the app. There's no jsdom: the hooks are thin IPC wrappers and Rust holds the logic. Biome (`npm run format`, `npm run lint`) covers `src/`, not `src/assets/`; its config and the reasons for any turned-off rule are in `biome.jsonc`.
- **Preview harness:** bundle real components with Vite (`--configLoader native`) and a mocked `@tauri-apps/api` in a scratch folder.
- **Headless screenshots** of big SVGs need `--run-all-compositor-stages-before-draw`, or unpainted 256 px tiles show through.
