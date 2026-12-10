# Spook's Cafe (repo: lofi-focus)

A macOS Pomodoro tracker with a lofi theme.

- What and why: `SPEC.md`
- How the code works: `docs/ARCHITECTURE.md`
- Progress: `ROADMAP.md`, `STATUS.md`
- Known bugs: `DEFECTS.md`

## Stack

Tauri 2 · Rust · React + TypeScript (Vite) · SQLite via rusqlite. The shell is fish; cargo is on PATH via `~/.config/fish/conf.d/rustup.fish`.

## Commands

- Run in dev: `npm run tauri dev`. `LOFI_FAST=1` makes minutes run as seconds.
- Rust tests: `cargo test` in `src-tauri/`.
- Rust format: `cargo fmt` (writes), `cargo fmt --check`, in `src-tauri/`. Config in `src-tauri/rustfmt.toml`.
- Frontend tests: `npm test` (Vitest, `*.test.ts` next to the code).
- Frontend format and lint: `npm run format` (writes), `npm run lint`. Biome skips `src/assets/` (generated).
- Regenerate art: `node design/spook/build.mjs`, `node design/cafe/build.mjs`, `node design/shop/build.mjs`.
- Android (needs `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME` from `~/.config/fish/conf.d/android.fish`): `npm run tauri android dev` runs on the phone; `npm run tauri android build -- --apk --debug --target aarch64` builds a debug APK. The Mac checks above still gate every change. After a fresh install (or an uninstall), grant the dev build's local network permission once, or the page won't load ("Webpage not available"): `adb shell pm grant dev.lofifocus.app android.permission.ACCESS_LOCAL_NETWORK`. The phone is reached by wireless debugging, so it must be on the Mac's Wi-Fi; `adb mdns services` finds it and `adb connect <ip:port>` attaches it. Run phone dev sessions only on a trusted network such as home Wi-Fi: the dev server serves the page over plain HTTP on the Mac's network address, and the debug build accepts it (release builds bundle the page and aren't affected).
- Dev DB helpers: `npm run db:clear-sessions`, `npm run db:grant-beans` (dev DB only).
- Install the real app: `npm run release:install`. **User only.** It replaces the app in /Applications and touches the release DB.

## Critical gotchas

- **Naming:** the display name is Spook's Cafe. The repo, crate, bundle id `dev.lofifocus.app` and data folder keep "lofi-focus" on purpose, because changing the identifier resets macOS permissions, the WebKit store and the login item.
- Never touch UI while holding the timer lock (`timer.rs`). All user actions go through `timer::apply(Action)`.
- Task and todo changes call `tray::refresh` only after releasing the db lock. Alerts and shop events also fire after locks are released.
- Never hand-edit generated SVGs in `src/assets/`. Change `design/*/build.mjs` and rerun it.
- Debug builds use `lofi-focus-dev.db`; release builds use `lofi-focus.db`.
- Vite inlines SVGs under 4 KB as `data:` URIs, so always quote `url()` in CSS (e.g. masks).
- Tauri drag regions only fire on the pressed element, so each layer that should drag needs `data-tauri-drag-region`, and art layers are `pointer-events: none`.
- Every Spook-following `top` / `left` in `cafe.css` must add `--spook-drop` / `--spook-shift`.
- Shop ids in `src-tauri/src/shop.rs` must match `src/cafe/shop.ts`. The outside lettering must match `AFRAME` in the cafe builder.
- Charts never rely on color alone, because task colors fail color-blind separation.
- The CSP in `tauri.conf.json` applies to built apps only; `tauri dev` loads the Vite server, so a blocked resource shows up only in a build. A new remote image host must be added to `img-src` (and checked in a build).
- In dev, notification and Automation permissions show up under Terminal or VS Code. Test permissions in the built app.

## Project conventions

- Rust owns state and the database. React gets one hook per area and never holds authoritative state.
- "Later" items in `SPEC.md` are the user's practice tickets: don't build them unless asked. "Future" items are designed with the user in grilling rounds before building.
- Explain the *why* behind Tauri IPC, Rust and React patterns. With the Learning output style on, leave state machines, SQL queries and Tauri commands for the user to write.
