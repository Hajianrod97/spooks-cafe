# Spook's Cafe (repo: lofi-focus)

A macOS Pomodoro tracker with a lofi theme, plus an Android port of the cafe.

- What it does and why: `docs/spec.md`
- Status, backlog, what's next: `docs/roadmap.md`
- Known bugs: GitHub Issues (`gh issue list`)
- Checks: `.claude/builder-checks` (builder runs them)

## Commands

Only what isn't in `package.json`, `Cargo.toml` or `builder-checks`:

- The shell is fish; cargo is on PATH via `~/.config/fish/conf.d/rustup.fish`. Rust commands run in `src-tauri/`.
- CI (`.github/workflows/checks.yml`) runs `.claude/builder-checks` on each PR through `.github/scripts/run-checks.sh`: only the checks whose paths the PR touches, or all of them when the PR changes `builder-checks`, the workflow or the runner. A manual run runs all of them. The runner is the harness's (`~/harness/plugins/builder/templates/ci/`): change it there and copy it again, never here.
- Run in dev: `npm run tauri dev`. `LOFI_FAST=1` makes minutes run as seconds.
- Regenerate art: `node design/spook/build.mjs`, `node design/cafe/build.mjs`, `node design/shop/build.mjs`, and `node design/chime/build.mjs` for the Android alert chime. Never hand-edit the output.
- Dev DB helpers (dev DB only): `npm run db:clear-sessions`, `npm run db:grant-beans`.
- Android needs `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME` from `~/.config/fish/conf.d/android.fish`. `npm run tauri android dev` runs on the phone; `npm run tauri android build -- --apk --debug --target aarch64` builds a debug APK. The Mac checks still gate every change.
- After a fresh install (or an uninstall) of the Android dev build, grant local network access once or the page won't load ("Webpage not available"): `adb shell pm grant dev.lofifocus.app android.permission.ACCESS_LOCAL_NETWORK`.
- The phone is reached by wireless debugging, so it must be on the Mac's Wi-Fi. `adb mdns services` finds it and `adb connect <ip:port>` attaches it; the port changes between sessions. Run phone dev sessions only on a trusted network: the dev server serves the page over plain HTTP on the Mac's address and the debug build accepts it (release builds bundle the page).
- Verify the real Mac app with the `verify-lofi-focus` skill (`.claude/skills/verify-lofi-focus/`): it builds into `src-tauri/target/verify` with the cargo feature `webdriver` and runs with `HOME` pointed at `.verify-run/home`, so it never touches your data or your running app.
- **User only:** `npm run release:install` replaces the app in /Applications and touches the release DB.

## Critical gotchas

- **Naming:** the display name is Spook's Cafe; the repo, crate, bundle id `dev.lofifocus.app` and data folder keep "lofi-focus" / "Lofi Focus" on purpose. Changing the identifier resets macOS permissions, the WebKit store and the login item (`src-tauri/tauri.conf.json`, `src-tauri/src/db.rs`).
- Never touch UI while holding the timer lock (`src-tauri/src/timer.rs`). All user actions go through `timer::apply(Action)`.
- Task and todo changes call `tray::refresh` only after releasing the db lock; alerts and shop events also fire after locks are released (`tasks.rs`, `todos.rs`, `shop.rs`).
- Never hand-edit generated SVGs in `src/assets/`. Change `design/*/build.mjs` and rerun it.
- Debug builds use `lofi-focus-dev.db`; release builds use `lofi-focus.db` (`db.rs`).
- Vite inlines SVGs under 4 KB as `data:` URIs, so always quote `url()` in CSS, e.g. masks (`src/cafe/cafe.css`).
- CSS is global: a class name in one stylesheet applies everywhere (`.panel` and `.scene` collisions each broke a screen once). Preview with all stylesheets loaded (`src/App.css`, `src/cafe/*.css`).
- Tauri drag regions only fire on the pressed element, so each layer that should drag needs `data-tauri-drag-region`, and art layers are `pointer-events: none` (`src/cafe/Scene.tsx`).
- Every Spook-following `top` / `left` in `src/cafe/cafe.css` must add `--spook-drop` / `--spook-shift`.
- Shop ids in `src-tauri/src/shop.rs` must match `src/cafe/shop.ts`. The outside lettering in `src/cafe/scenes.ts` must match `AFRAME` in `design/cafe/build.mjs`.
- The timer's sleep detection (`timer.rs`) is Mac-only. On Android the timer counts by the clock (`ends_at`) and `catch_up` settles it; don't re-add sleep pausing there.
- The `webdriver` cargo feature serves an unauthenticated automation port (random per run, in `.verify-run/port`; the plugin does no Host or Origin check, so a random port only makes a DNS-rebinding page's job harder) and a `compile_error!` in `lib.rs` refuses it in release and Android builds. Only the verify skill enables it; never add it to `tauri dev`, `tauri build` or the Android build.
- The CSP in `src-tauri/tauri.conf.json` applies to built apps only; `tauri dev` loads the Vite server, so a blocked resource shows up only in a build. A new remote image host must be added to `img-src` and checked in a build.
- In dev, notification and Automation permissions show up under Terminal or VS Code. Test permissions in the built app.
- Charts never rely on color alone, because the task colors fail color-blind separation.

## Project conventions

- Rust owns state and the database. React gets one hook per area and never holds authoritative state.
- "Later" items in `docs/spec.md` are the user's practice tickets: don't build them unless asked. "Future" items are designed with the user in grilling rounds before building.
- The Mac build must not change when working on Android: gate with `cfg(desktop)` / `cfg(mobile)` in Rust and `IS_MOBILE` in the page.
- Explain the *why* behind Tauri IPC, Rust and React patterns. With the Learning output style on, leave state machines, SQL queries and Tauri commands for the user to write.
- The Android keystore stays outside the repo and is never seen by Claude.
