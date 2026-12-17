# Roadmap

Statuses: `planned` → `built` (PR opened) → `verified` (every Done when criterion confirmed) → `done` (verified and merged). Statuses appear only in the version sections below. `/feature` marks `built`; `/wrap` moves the rest by rule. The user never edits this file.

## Now

On `fix/spoken-hour-plural` (fixes #22), finished and wrapped; the PR is pushed next and `builder merge` follows once its gates pass. The Menu radios' spoken label now says "1 hour" when the last number spoken is exactly 1 ("1 of 1 hour", "0.4 of 1 hour") and keeps "hours" otherwise. The test and the app check (verify map `task-progress`, proven on ed374ac) passed. While verifying, `verify shot` of the Menu tab came out with the section unpainted even though `snap` read the rows: filed as #26, cause unknown. Until it is understood, use `snap` and `text`, not `shot`, as proof for Menu rows. Nothing blocks the next step.

## Verification backlog

- [ ] `fix/focus-count-label`: with VoiceOver on the Menu tab, tabbing to a task announces its name, hours and focus blocks together, and VO+Right through the row doesn't read the numbers a second time.

## Next

1. `/fix #20`: `cleanup.sh` can delete the only record of a pid it refused to kill (the one review finding that could leave an app running unfindable).
2. 8c: data safety and polish (export on Android, Auto Backup check, release signing; confirm `chime.wav` survives a release build).
3. `chore/why-comments`: move the technical reasons from the retired architecture doc into code comments (list in the adoption report: `timer.rs`, `alerts.rs`, `MainActivity.kt`, `Scene.tsx`, the YouTube player script).
4. Open issues worth a look: #7 (CSP), #8 (dev-relaunch crash), #9, #10, #12 and #13 (accessibility), the verify-skill nits #17 to #19 and #24, #26 (Menu section unpainted in `verify shot`), and the small #23 (`hours()` test).

## v0.1 to v0.4: done (YouTube spike, scaffold, timer with menu bar and notifications, tasks/progress/settings)

## v0.5: Music

- `done` **5a** YouTube
- `done` **5b** Spotify
- `planned` **5c** Local folder (optional)

## v0.6: done (8 features: scene and sky, time-of-day settings, chalkboard, music bar, rename, scenes, outside, Mochi)

## v0.7: done (5 features: to-dos, Report week and trends, cafe shop, Spotify artwork)

## v0.8: Android port (cafe only)

Designed 2026-12-09 (`docs/spec.md` → Android). The Mac build must stay unchanged after every step.

- `done` **8a** Scaffold and the cafe on the phone. Branch `feat/android-scaffold` (PR #5, merged): toolchain, gated desktop plugins and tray stub, single window, DB path, hidden music bar, touch UI. Foreground-only timer.
- `done` **8b** Background timer and alerts. Branch `feat/android-background-timer` (PR #6, merged) `[hard]`: end-timestamp model with catch-up from the clock, scheduled phase-end notifications with a synthesized chime, notification permission.
- `planned` **8c** Data safety and polish: export that works on Android, check Auto Backup for a sideloaded app, release signing and Google's developer verification route.

## v0.9: Cafe polish

- `planned` **Mochi:** open eyes when awake, rounder head, longer tail (art in `design/spook/build.mjs`, spots in `src/cafe/mochi.ts`)
- `planned` **Tables chairs:** all three come from `frontChair()` in `design/cafe/build.mjs` and read as wireframes next to filled furniture; what to change is undecided, so design first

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
- `done` **chore/file-layout:** moved to builder's file layout
- `planned` **chore/why-comments:** technical reasons into code comments
- `done` **chore/verify-lofi-focus:** the `verify-lofi-focus` project skill (`.claude/skills/verify-lofi-focus/`): launches an isolated debug copy of the Mac app with a WebDriver server (cargo feature `webdriver`, never in release or Android builds), drives it through the real page and backend, captures evidence, cleans up. Verify map for the timer, tasks, to-dos, shop and report (25 sub-features; `timer-complete` proven). Can't observe sound, notifications, the menu bar, window chrome, trusted input or Android.
- `built` **chore/verify-shot-hidden-page:** `verify shot` finishes the page's finite animations first and warns when the page is hidden (app not frontmost), so Menu shots paint their rows (#26). Verifier: pass, 3 of 3 `[app]` criteria, `task-progress` proven on d932fcf.
