# Spook's Cafe: Spec

A Pomodoro tracker for one person: a full-time job search and engineering study routine, with a lofi look and built-in music. It runs as a macOS app (menu bar plus window) and, from v0.8, as an Android app (cafe only).

**Stack and why:** Tauri 2 with a Rust core and a React + TypeScript page, SQLite on disk. Rust owns the timer, database, music and menu bar, so the menu bar and the window never disagree and the timer keeps running with the window closed. Tauri also reaches Android from the same code. Data lives in `~/Library/Application Support/Lofi Focus/` (the name is kept on purpose; see `CLAUDE.md`).

## Timer

- One global timer. Pick a task, start a focus block; the completed block is logged to that task.
- The task is **locked** while a focus block runs; switching is allowed during breaks.
- Durations: default 25 focus / 5 short break / 15 long break every 4th. Per-task override.
- Focus ends → break **auto-starts**. Break ends → next focus **waits for a click**.
- Alerts when a phase ends on its own (not on pause, discard or skip, and not for a phase that would have ended during sleep): a silent macOS notification plus a soft chime the app plays itself, so it still sounds under Focus modes. The chime can be turned off in settings.
- **Pause**: nothing logged. **Discard**: partial minutes logged, not counted as a completed block.
- **End break** ends the break immediately; the next focus still waits for a click. Nothing logged.
- **Continue focus** (during a break) ends the break and starts the next focus right away. Called **Start focus** when idle.
- Optional one-line note on each completed session: prompted during the break that follows, editable later in the sessions list.
- The long-break counter resets at midnight or after 30+ minutes with no focus block.
- **Interruptions** (sleep, quit, crash): on the Mac the timer pauses at the elapsed time and comes back paused on wake or relaunch.
- A session counts toward the week it **started** in (no splitting across Monday midnight).

## Tasks and targets

- Time is stored in minutes; targets are set in hours per week; weeks start Monday.
- Optional long-term total per task (e.g. "40 h to finish DDIA"). Where it's shown is undecided; the main task list shows this week only.
- Tasks are editable in-app: add, rename, recolor, archive (never delete), weekly target, Pomodoro override. Logged sessions can be edited or deleted.
- Seed tasks (30 h/week total, aimed at mid-level roles): LeetCode 8, Job Search 7, System Design 4, AI Engineering 4, Side Projects / OSS 4, CS Fundamentals 2, Debugging 1.

## To-do list

- A plain checklist on the chalkboard, written in chalk, separate from the timer. Each item can be tagged with an active task (the tag stays after that task is archived).
- Added from a "New to-do" dialog: text (one trimmed line, 200 characters max), Repeats (One-time / Daily) and an optional tag. The last kind and tag are offered again.
  - **Daily**: comes back unticked at local midnight. Every day's tick is kept.
  - **One-time**: stays until ticked, carrying over day to day; once ticked it stays struck through until midnight, then drops off. Its tick is kept.
- Shown in two groups, Daily then Today. In each, open items in the order added, then ticked ones in the order ticked. Ticking something already done keeps the first tick.
- Delete hides a to-do for good but keeps its ticks. One-time items go straight away; a daily asks first, inline in its row, since it stops every future day.

## Cafe shop

- **Boo Beans** are the currency (a brown coffee bean with a ghost's wispy tail, drawn as SVG; the UI just says "beans"). The balance is the sum of an append-only history, and nothing pays twice.
- **Earning:**
  - Completed focus block: 1 bean per 2.5 *planned* minutes, rounded (25 min → 10). Discarded blocks earn nothing. Deleting a session later keeps its beans.
  - Ticked to-do: 2 beans, only if it was added at least 5 minutes before the tick, and at most 10 paying ticks per local day (dailies count). Ticks past the cap are still recorded but don't pay. Unticking keeps the beans; a re-tick can't pay again.
  - Weekly target bonus: 25 beans, once per task per week, when a completed block brings the task's week to its target. A target of 0 never pays.
  - Existing history was paid once, at the same rates, when the shop arrived.
- **Spending:** buying takes two clicks (Buy · 150 → Confirm 150?, Esc cancels); no refunds.
- **Catalogue v1:** beanie 60, witch hat 200 (hats); jack-o'-lantern 150 (a decoration that glows in the evening and at night). Kept small until the asset approach is decided.
- **Hats:** one slot, worn in every pose of every scene. A bought hat goes on straight away. Click Spook (once you own a hat) for a menu of owned hats plus "No hat". Headphones are drawn over the hat.
- **Decorations:** each scene has a few named spots; an item goes in any free spot of its kind in any scene, one item in one place. v1 spots are surfaces only: counter left and right of Spook, the free end of Spook's table, the lower bookshelf. Spots leave seats free for the ghost customers planned later. Decorations are tinted with the room, except glowing parts.
- **Placing:** a brush button (shown once you own a decoration) enters Decorate mode: every spot in the current scene is outlined; clicking one opens a menu of owned decorations ("move from …" if placed elsewhere, ✓ for the one there) and "Empty this spot". Done or Esc leaves the mode.
- **UI:** a button next to ⚙ shows the bean balance and opens the shop; "+N" floats up from it when beans come in (none with Reduce motion). The shop is for buying only: a cream card with tabs Hats | Decor, each row showing price and Buy → Confirm, or "Owned" (a decoration also says where it stands). The Hats tab has a try-on Spook. The shop works during focus.

## Reporting

- The chalkboard's Report section is read-only (editing stays in the Sessions dialog), with two views behind chalk pills, **Week** (default) and **Trends**. Charts are hand-drawn in chalk, with no chart library, and never rely on color alone. Archived tasks appear wherever they have time, marked "(archived)".
- **Week:** one week at a time; ◀ ▶ step back to the first session's week and forward to this week, with a "This week" link on past weeks. Report always opens on this week. Top to bottom: a headline (`12.5 h focused · 4 of 7 targets hit · 9 to-dos done`); a donut of minutes per task with a legend; hours vs target per task with ✓ on targets hit; to-dos done that week with 7 habit dots per daily; "See sessions". An empty week shows Spook's face and "Nothing brewed this week". Each task's target is the one recorded for that week, so later edits don't rewrite history.
- **Trends:** a heatmap of focused minutes per day over the last 16 weeks (the picked day's total shown underneath); per-task small multiples (8 weekly bars, a tick at each week's target, the current week faded, each row on its own scale); streaks (current and longest run of days with a completed block, today doesn't break it until midnight; each daily to-do's own streak); insights (best weekday, most focused hour, completion rate, average focus per active day).
- Weekly progress bars per task: `LeetCode — 6.5 / 8 h · 14 👻` (the unit icon is Spook's face, drawn as SVG).
- One-click export to JSON/CSV (Mac only).

## Music (independent of the timer)

- **YouTube** is a "TV" in the scene (Lofi Girl, Chillhop, or a custom URL). It plays in a dedicated hidden window, and the scene draws its own TV (`docs/youtube-spike.md` has why). Premium sign-in works and plays ad-free. Presets are channel handles opened at their `/live` page, because live video IDs go stale.
- **Spotify** is controlled through the desktop app (its web SDK needs browser DRM and OAuth): play/pause, skip, volume, now playing, and an optional playlist or album link. Needs Spotify installed; macOS asks once for Automation permission. The app never starts music by itself and leaves Spotify playing when it quits.
- One service plays at a time. Switching away from YouTube closes its player; a YouTube player paused for 10 minutes also closes (it holds a few hundred MB).
- The shelf TV shows the station's artwork (YouTube) or the current track's album art (Spotify); with nothing to show it keeps the drawn play button. Lofi Girl's character is trademarked, so the app never draws or bundles her art.
- Not built: a local folder fallback (`~/Music/Lofi`).

## Look and shell

- **Theme:** a cafe run by **Spook**, a lofi sheet ghost (flat sticker style: indigo outline, cream body, blush, purple headphones). All art is SVG generated by code. Spook's pose follows the timer: idle waves, focus types on a laptop with headphones, break sips coffee, paused dozes.
- **Main window:** opens 960 wide showing the whole scene; it can be narrowed to 480, which crops the sides, and below 480 CSS px the scene scales down instead. Size and position are remembered; ⌘+ / ⌘− zoom works. Top to bottom: cafe scene (window, shelf TV, string lights, counter), the timer on a hanging chalk sign, controls on the counter, the music bar, then the chalkboard.
- **Chalkboard:** Menu (this week's tasks and progress, Add item / Sessions) | To-do | Report, one at a time, with chalk tabs along the top. Each section has one status line under the tabs. Only the user switches sections; the timer never does, and the tabs work during focus. The last section is remembered.
- **Time of day:** four phases whose start hours are adjustable in settings (defaults 6, 12, 17, 20). Settings can also pin the scene to one time of day. The room is tinted per phase; the sky and Spook keep their colors, and Spook glows at night. Animations pause while the window is hidden. The window shows a pixel-art sky (sunrise, day, sunset, night with moon and rain) over a pixel city.
- **Scenes**, left to right: Outside | Counter | Tables (the counter is home). Switched only by the user with faint ◀ ▶ arrows on the scene's edges, crossfading in about 0.6 s; the current scene is remembered.
  - The timer sign and controls are one fixed overlay, in the same place in every scene. **Layout contract for scene art:** keep the top centre plain (stage x 402–558, y 0–114) so the sign hangs over wall; put Spook's spot under it (x 405–555, y 98–255) with something in front hiding him from about y 250 down; keep the bottom band (y 264–340) a calm surface the buttons can sit on.
  - **Counter:** the home scene. A neon "Spook's Cafe" sign glows and flickers in the evening and at night; coffee drips from the espresso machine into its cup.
  - **Tables:** Spook's round table under the sign; a back wall with a plant, a big window, a lamp, a framed snapshot of Spook, a moon painting, a booth and a bookshelf. The tables are empty for now. Poses: idle rests his cheeks on his mitts (on trial), focus has a laptop on the table, break looks at his phone, paused dozes towards the table.
  - **Outside:** the cafe's shop front seen from the street, Spook floating in the open doorway with nothing hiding his lower half. "Spook's Cafe" is chalked on a sidewalk A-frame right of the doorway. Wider windows reveal street lamps, a bench and bushes; at evening and night the windows, doorway and lamps glow. Poses: idle leans on the doorframe and waves, focus sweeps the pavement with a broom (no headphones), break pets Mochi on the doorstep, paused dozes against the doorframe.
- **Mochi**, Spook's ghost cat: pale see-through blue with a glowing outline, a round head with tall ears and a long wispy tail. Present in every scene, asleep and curled up, except outside on a break, when it sits up and purrs while Spook pets it. Its spots stay clear of the sign, the buttons, decoration spots and ghost-customer seats.
- **Menu bar:** a Spook template icon with the countdown (`18:42`), a menu to start, pause or switch tasks, and play/pause for music. Closing the main window keeps the app running there. Optional always-on-top (default off). Optional launch at login, menu bar only.

## Android (v0.8, decided 2026-12-09)

Spook's Cafe on the user's Android phone, built with Tauri 2 mobile (Android first because sideloading is free). The first step toward an OS-agnostic app; the wider platform for the user's daily-life apps is parked until the first Android checkpoint, then gets its own grilling round. Targets Android 13+.

- **Scope:** the whole cafe except music (the music bar is hidden, the TV is a drawn prop): timer, tasks, to-dos, Report, shop, decorating. The phone has its own database with the seed tasks: no sync and no import from the Mac, so beans, sessions and to-dos differ per device. The Mac build is unchanged.
- **Look and feel:** portrait only; the ◀ ▶ arrows stay (enlarged for touch); hover readouts become tap-to-select, with no hover-only information; Android's back button closes the topmost dialog or menu, then sends the app to the background. Named "Spook's Cafe". The screen follows the phone's timeout (no wake lock). Always-on-top, launch at login, the chime toggle and export are hidden on mobile.
- **Background timer:** the timer keeps counting by the clock when the screen is off. A phase that ended while the app was away is logged as completed at its scheduled end; a following break counts from that moment, and if it also ran out the timer lands on idle.
- **Alerts:** one high-importance notification channel with the app's own synthesized chime and vibration, following the phone's silent and Do Not Disturb settings. Both alerts of a focus block (its end and the break's end) are scheduled when it starts. Pause, Discard and End break cancel them. The notification permission is asked from a short in-app line once a timer is running; a refusal leaves an "Alerts are off" note. No ongoing countdown notification in v1 (it needs a foreground service).
- **Install:** a debug-signed build over USB or wireless debugging first. Later, a release APK signed with the user's own keystore, kept outside the repo and never seen by Claude (losing it means uninstalling, which deletes the phone's data), plus Google's developer verification route; re-check Google's rules then.
- **Data safety:** no export on the phone (decided 2026-12-21), and no import or restore in v1; Android's Auto Backup is relied on if it works for a sideloaded app (to verify). Until that's verified, uninstalling the app loses the phone's data.

## Future (designed with the user in grilling rounds before building)

Known bugs are GitHub issues, not listed here.

- **Decorating, fleshed out:** more to place and more ways to place it, plus the asset question (generated SVG, online packs or the user drawing in Figma). Includes shop paintings (the four existing pictures become free starter paintings, a frame always holds a painting, a Paintings tab; on hold until the outside scene and decorations are revisited), more hats and decorations, wall / wall-top / floor spots, more outfit slots (scarves, glasses), a drag-anywhere placement editor, and beans earned per week in the Report.
- **Spook's poses, updated:** revisit the pose sets across the scenes (the tables' idle pose is on trial; outside, the petting reach is short).
- **Sound effects:** small sounds for things in the cafe (beans coming in, buying, ticking a to-do, Mochi purring, the broom, rain at night). To design: which moments, one on/off toggle and volume next to the chime toggle, staying quiet under music and never during focus unless asked, where they play, and where the sounds come from (CC0 packs or freesound.org, with licences).
- **Ongoing countdown notification on the phone** (the phone's menu bar countdown).
- **The wider platform** for the user's daily-life apps.

## Later (practice tickets for the user)

Don't build these unless asked.

- Ghost customers at the empty tables
- Internet radio streams
- Automatic iCloud backup
- Session history for past weeks
