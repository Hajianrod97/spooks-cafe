# 8a: Android scaffold, and the cafe on the phone

**Goal:** Spook's Cafe runs on the user's Android phone (Android 13+, portrait, debug-signed over USB) with the whole cafe except music, and a timer that runs only while the app is in the foreground. This is the first checkpoint of the v0.8 port (`SPEC.md` → Future → Android port; `ROADMAP.md` → v0.8). The Mac build stays unchanged: every Rust change is `cfg`-gated (`desktop` / `mobile`, the aliases tauri-build defines), and every frontend change is behind a build-time `IS_MOBILE` constant or a `(hover: none)` media query, neither of which is true on the Mac.

**Contract:**
- New generated Android project: `src-tauri/gen/android/` (committed, as Tauri recommends; its own `.gitignore` drops build output).
- New config: `src-tauri/tauri.android.conf.json` (merged by the Tauri CLI on Android only) and `src-tauri/capabilities/mobile.json`. `capabilities/default.json` gains `"platforms": ["macOS", "windows", "linux"]`.
- Rust: `tray` gets a mobile stub with the same `create` / `update` / `refresh` / `TrayState` surface, so no call site changes. No commands are added or removed.
- Frontend: `src/platform.ts` exports `IS_MOBILE` (from `import.meta.env.TAURI_ENV_PLATFORM`, which the Tauri CLI sets for `beforeDevCommand` / `beforeBuildCommand`; `vite.config.ts` gains `envPrefix: ["VITE_", "TAURI_ENV_"]`). New `src/backStack.ts` and a `useBackClose` hook.
- New commands in `CLAUDE.md` → Commands: `npm run tauri android dev` (phone over USB) and `npm run tauri android build -- --apk --debug --target aarch64`.
- New `src-tauri/gen/android/app/src/debug/AndroidManifest.xml`: debug builds declare `ACCESS_LOCAL_NETWORK` (step 3); release builds don't.

**Security review:** on.

## Affects

- **Mac shell in `src-tauri/src/lib.rs`:** plugin registration (autostart, window-state), the tray, close-to-hide, `--hidden` login launch, Dock policy and `RunEvent::Reopen`. They move under `#[cfg(desktop)]`, which is true on macOS, so the Mac takes the same paths. A wrong gate (e.g. `mobile` vs `desktop` swapped, or `target_os = "android"` where `mobile` was meant) would drop the tray or close-to-hide on the Mac. `docs/ARCHITECTURE.md` → Window and shell, Menu bar.
- **`src-tauri/src/tray.rs` call sites:** `timer.rs` (`tray::update`), `tasks.rs`, `music.rs`, `shop`/todos (`tray::refresh`), `lib.rs` (`tray::create`, `TrayState`). The stub must keep these signatures, or the Android build breaks; the Mac build keeps the real module.
- **`src-tauri/src/settings.rs`:** `get_settings` reads autostart, `update_settings` toggles autostart and always-on-top. On the Mac these stay; on mobile `launch_at_login` is always `false` and always-on-top is a no-op.
- **`src-tauri/src/db.rs` path:** the Mac path must stay `data_dir()/Lofi Focus/<file>`. Changing it would strand the user's real history (release DB). Only the mobile branch uses `app_data_dir()`.
- **`src-tauri/src/alerts.rs`:** the `afplay` chime is gated to desktop; the notification call is unchanged.
- **`src-tauri/Cargo.toml`:** autostart and window-state move to a desktop-only target table. `Cargo.lock` versions shouldn't change.
- **`capabilities/default.json`:** adding `platforms` must not drop any permission on the Mac (start-dragging, webview zoom).
- **Frontend, desktop paths:** `App.tsx` (music bar), `Scene.tsx` (`playing`, TV thumbnail, decorate mode, arrows), `SettingsDialog.tsx` (toggles, YouTube sign-in), `useWindowVisible.ts` (used by Scene's `.paused` and `useTodos` refetch), `useModal.ts` (all five dialogs: TaskEditor, Settings, Shop, Sessions, TodoEditor), `PickMenu.tsx` (hat and decorate menus), `Donut.tsx`, `TrendsView.tsx`, `cafe.css` (`.scene-arrow`), `App.css`, `index.html` (viewport meta). With `IS_MOBILE` false and a hovering pointer, each must behave as today. `docs/ARCHITECTURE.md` → Scenes, Chalkboard, Dialogs and controls.
- **`vite.config.ts`:** `envPrefix` exposes `TAURI_ENV_*` (platform, arch, family, debug flag, target triple) to the bundle. None are secrets; `VITE_` stays so Vite's default keeps working.

No `[tests]` regression step: the behaviors at risk above are platform shell code bound to a live `AppHandle` or to rendered components, which the project's tests can't reach (no Tauri mock runtime, no jsdom, by design: `docs/ARCHITECTURE.md` → Testing). The existing Rust tests already cover settings load/save. The Mac is protected by (a) the gates compiling to today's code under `cfg(desktop)` / `IS_MOBILE === false`, checked by clippy and the full test suite on every step, and (b) a Mac smoke checklist the user runs at review (below).

## Steps

1. **Toolchain, `tauri android init` and launcher icons** `[mechanical]`.
   - User (GUI and dotfiles, so theirs): install Android Studio; in its SDK Manager install the Android SDK Platform for API 34+, Platform-Tools, Build-Tools, Command-line Tools and the NDK (Side by side); add to fish (e.g. `~/.config/fish/conf.d/android.fish`) `JAVA_HOME` = Android Studio's bundled JBR (`/Applications/Android Studio.app/Contents/jbr/Contents/Home`), `ANDROID_HOME=~/Library/Android/sdk`, `NDK_HOME=$ANDROID_HOME/ndk/<version>`, and `$ANDROID_HOME/platform-tools` on PATH. On the phone: Developer options → USB debugging on.
   - Claude: `rustup target add aarch64-linux-android` (the phone only; no emulator targets), then `npm run tauri android init`, then `npm run tauri icon design/spook/app-icon.png`. Keep the Android launcher icons it writes into `gen/android`; delete any `icons/ios/` and `icons/android/` it writes; the desktop icons must come out byte-identical (`git status` shows them unchanged).
   - If the generated `strings.xml` app name has an unescaped `'` ("Spook's Cafe"), escape it (`Spook\'s Cafe`): Android resource compilation rejects a bare apostrophe.
   - **Tests:** none new: generated files only.
   - **Check:** `adb devices` lists the phone; `git status` shows only new files under `src-tauri/gen/android/` (plus nothing else, or exactly the `strings.xml` fix); desktop icons unchanged; builder gate passes (Rust and frontend untouched). Spot-check three generated files (manifest, `build.gradle.kts`, `MainActivity.kt`) for the bundle id `dev.lofifocus.app` and nothing hand-written. Verify, don't read line by line.

2. **The Rust shell builds and runs on Android.**
   - `Cargo.toml`: move `tauri-plugin-autostart` and `tauri-plugin-window-state` to `[target.'cfg(not(any(target_os = "android", target_os = "ios")))'.dependencies]`.
   - `lib.rs`: register those two plugins, the close-to-hide `on_window_event`, the `--hidden` / Dock branch and `tray::create` under `#[cfg(desktop)]`; on mobile, `setup` simply doesn't hide anything. `show_main_window`'s Dock call is already macOS-only.
   - `tray.rs` → mobile stub: in `lib.rs`, `#[cfg(desktop)] mod tray;` and `#[cfg(mobile)] #[path = "tray_mobile.rs"] mod tray;`, where `tray_mobile.rs` has empty `create`, `update`, `refresh` and a unit `TrayState`, each with one comment saying why (Android has no menu bar; 8b's notification replaces the alert side). No `tray::` call site changes.
   - `settings.rs`: the autostart import and calls under `cfg(desktop)` (mobile: `launch_at_login` is `false`, a `true` from the UI is ignored, since the UI hides it); `apply_window`'s body under `cfg(desktop)`.
   - `alerts.rs`: call `chime()` only on desktop (`afplay` is macOS's; 8b brings the Android channel sound).
   - `db.rs`: a desktop branch keeping `data_dir()/"Lofi Focus"` exactly, and a mobile branch using `app_data_dir()` (the app's private folder on Android).
   - `tauri.android.conf.json`: replaces `app.windows` with one visible `main` window (the desktop entry is `visible: false` and sized for a Mac window).
   - Capabilities: `default.json` gets `"platforms": ["macOS", "windows", "linux"]`; new `mobile.json` (`"platforms": ["android", "iOS"]`, `windows: ["main"]`, `core:default`).
   - If something else in the crate fails to compile for Android (likely suspects: the YouTube player window builder in `music/youtube.rs`, `export.rs`'s reveal), gate the smallest piece with `cfg(desktop)` and return `Error::InvalidInput("not available on this device")` on mobile. Anything bigger than that: stop and replan.
   - Docs: `CLAUDE.md` → Commands (the two Android commands); `docs/ARCHITECTURE.md` gets an **Android** section (cfg gates, tray stub, db path, capability split, android conf).
   - **Tests:** none new. This step only selects existing code per platform; the Mac paths are the unchanged code under `cfg(desktop)`, covered by the full existing suite. There is no Android test runner in the project.
   - **Check:** builder gate (clippy `-D warnings`, `cargo test`, frontend checks); `cargo fmt --check`; `npm run tauri android build -- --apk --debug --target aarch64` succeeds; `npm run tauri android dev` on the phone, then `adb exec-out screencap -p` shows the cafe and Start focus counts down (Claude reads the screenshot).

3. **Dev server reachable on Android 17.** Found at step 2's on-device check (added after approval). The phone runs Android 17 (SDK 37) and the generated project targets SDK 37, so Android's local network protection blocks the app from the Mac's dev server: from the phone, a request to `192.168.1.72:1420` gets `200` as the shell user and times out as the app's user (`run-as`), and the `ACCESS_LOCAL_NETWORK` app-op logs rejections. The page then never loads ("Webpage not available"). Only debug builds talk to the LAN (a release build loads its bundled page), so the fix is debug-only:
   - New `src-tauri/gen/android/app/src/debug/AndroidManifest.xml` declaring `android.permission.ACCESS_LOCAL_NETWORK`. Gradle merges the `debug` source set into debug builds only, so a release APK never asks for it, and the main `AndroidManifest.xml` is unchanged.
   - If it's a runtime permission on Android 17 (checked with `dumpsys package` after install), grant it once with `adb shell pm grant dev.lofifocus.app android.permission.ACCESS_LOCAL_NETWORK`; reinstalls by `tauri android dev` keep grants, an uninstall drops them. Documented in `CLAUDE.md` → Commands and `docs/ARCHITECTURE.md` → Android.
   - Also runs step 2's on-device check, which couldn't run then.
   - **Tests:** none new: one debug manifest entry, no app code.
   - **Check:** builder gate; as the app's user (`run-as dev.lofifocus.app toybox nc`), a request to the dev server gets `200`; `tauri android dev`, then a screenshot shows the cafe, and Start focus counts down (step 2's check).

4. **Frontend: hide what the phone doesn't have.**
   - `src/platform.ts`: `export const IS_MOBILE = import.meta.env.TAURI_ENV_PLATFORM === "android" || ... "ios"`, with the type in `vite-env.d.ts`; `vite.config.ts` `envPrefix`. A build-time constant, so the desktop bundle drops the mobile branches and Vitest sees desktop.
   - `App.tsx`: no `MusicBar` on mobile; Scene gets no music (`playing` false, so no notes and the TV stays the drawn prop). `useTvThumbnail` doesn't fetch on mobile (it would shell out to `curl`).
   - `SettingsDialog.tsx`: the chime, always-on-top and launch-at-login toggles and the YouTube sign-in block don't render on mobile (a `desktopOnly` flag on the `TOGGLES` entries).
   - `useWindowVisible.ts`: on mobile, follow `document.visibilityState` / `visibilitychange` instead of the window API and the `window-visible` event (which only the desktop shell emits).
   - **Tests:** none new: a build-time constant and render conditions; Vitest has no DOM by design. Covered by the Mac checks and the phone screenshot.
   - **Check:** builder gate; Android debug build; `adb` screenshot shows no music bar, and Settings shows no desktop toggles.

5. **Touch UI: insets, portrait, arrows, tap-to-select.**
   - `index.html`: `viewport-fit=cover`; `App.css`: `main` pads by `env(safe-area-inset-*)` (all 0 on the Mac).
   - `gen/android/.../AndroidManifest.xml`: `android:screenOrientation="portrait"` on the main activity.
   - `cafe.css`: under `@media (hover: none)`, `.scene-arrow` is always visible and larger (about 48 stage px, so ~40 CSS px after the 0.83 fit on a ~400 px phone).
   - `Donut.tsx`: tapping a slice or legend row selects it (same state hover sets; tapping it again clears). `TrendsView.tsx`: tapping a week bar picks it (same as hover).
   - Hover-only `title` text with no other way to see it gets a visible line on touch only (a `.touch-hint` class shown under `(hover: none)`): TaskEditor's disabled Archive reason, ShopDialog's "N more beans to go".
   - **Tests:** none new: event wiring and CSS, no logic; the readout state is the one hover already drives.
   - **Check:** builder gate; Android build; on the phone (screenshots): portrait holds when rotated, arrows visible and tappable, Donut and Trends readouts appear on tap, nothing hidden under the status or navigation bar.

6. **Android back button closes the topmost layer.**
   - `src/backStack.ts` (pure): a stack of closers. `push(closer)` returns a remover; `closeTop()` calls the top closer; on the first push it calls an injected `listen()` and on becoming empty it calls the returned `unlisten()`. The real wiring passes `onBackButtonPress` from `@tauri-apps/api/app` (Tauri 2.9+; the project has 2.12.1). While no listener is registered, Tauri's own fallback runs (`AppPlugin.kt` and the generated `WryActivity.kt`): with no webview history it calls the activity's `onBackPressed()`.
   - **`MainActivity.kt` overrides `onBackPressed()` with `moveTaskToBack(true)`** (amended after approval). Found at the phone check: the fallback's `onBackPressed()` *finishes* the activity, and Tauri's process exits with it, so back with nothing open quit the app (tested with a launcher intent too) instead of the spec's "sends the app to the background". `MainActivity.kt` is ours (the `generated/` files say "DO NOT MODIFY"), and both Tauri fallbacks end in this one method, so about five lines of Kotlin cover them. While a layer is open, the JS listener takes the press first (checked: back closed Settings and the app stayed up).
   - `useBackClose(close, active)` hook: pushes while `active`, no-op when `!IS_MOBILE`.
   - Wired into `useModal` (closer dispatches a cancelable `cancel` event on the dialog and closes it unless prevented, exactly like Escape, so ShopDialog still backs out of a pending purchase first), `PickMenu` (its `onClose`) and Scene's decorate mode (`setDecorating(false)`). PickMenu opened during decorate mode is pushed later, so it closes first.
   - `mobile.json` gains the app listener permission if `core:default` lacks it (checked against `gen/schemas`).
   - **Tests** (`src/backStack.test.ts`): back closes the most recently pushed layer first; removing a layer that isn't on top leaves the order of the rest; `listen` is called once on the first push and `unlisten` once when the stack empties (so the default comes back); pushing again after empty listens again; `closeTop()` on an empty stack does nothing; a closer that removes itself while running doesn't close a second layer.
   - **Check:** builder gate (Vitest included); mutation check on `backStack.ts` (e.g. close the bottom instead of the top); Android build; on the phone: back closes Settings, then a second back backgrounds the app (the launcher has focus and the app's process is still alive, so reopening it shows the same state); back in decorate mode with the spot menu open closes the menu, then decorate mode (needs owned decorations; the phone's fresh database has none, so this part may stay unverified).

7. **Review fixes: dev-network and back-button notes** (added after review). Docs only.
   - S-1 (security, nit): `CLAUDE.md` → Commands, Android line: run phone dev sessions only on a trusted network, because the dev server serves the page over plain HTTP on the Mac's Wi-Fi address and the debug build accepts cleartext. Release builds are unaffected.
   - F-3 (feature, nit): `docs/ARCHITECTURE.md` → Android → Back button: re-check "back with nothing open backgrounds the app" after any Tauri or Android Gradle plugin upgrade, since it relies on Tauri's fallback calling `onBackPressed()`.
   - F-2 (feature, nit) is accepted as built: a tap sets a chart selection and doesn't toggle it (a toggle would fight the tap's own `mouseenter`). Noted in the PR, no change.
   - F-1 (feature, should-fix) is a manual check, not code: with beans on the phone, Shop → Buy → back cancels "Confirm?" and keeps the shop open, then back closes it. It goes on the user's review checklist in the PR.
   - **Tests:** none new: docs only.
   - **Check:** builder gate; the two sentences read correctly.

8. **Re-review fixes: dev-server file exposure, stale comment, wording** (added after the second review).
   - S-1 (security, nit, verified live): during `tauri android dev`, Vite serves every file under the project root to the Wi-Fi network (`/plans/...`, `/src-tauri/...` and `/.claude/settings.local.json` returned 200; only `.git` was blocked). `vite.config.ts` adds `server.fs.deny` entries on top of Vite's defaults (which it must repeat, since setting `fs.deny` replaces them): `.claude/**`, `**/*.jks`, `**/*.keystore`, `**/key.properties`, `**/keystore.properties`. The 8c signing material then can't be served even if it lands in the repo folder.
   - F-1 (feature, nit): reword `src/backStack.ts`'s header. Tauri's fallback calls the activity's `onBackPressed()`, and `MainActivity.kt` is what turns that into going to the background.
   - F-2 (feature, nit): drop "over USB" from the Android line in `CLAUDE.md` → Commands (the phone is reached by wireless debugging).
   - **Tests:** none new: config and wording.
   - **Check:** builder gate; with the dev server running, the same probe returns 403 for `/.claude/settings.local.json` and still 200 for the app page (`/`), and the phone still loads the cafe.

9. **Third-review fixes: music watcher on mobile, keystores in git, back listener errors** (added after the third review).
   - F-1 (feature, nit after checking; the reviewer's "fresh database defaults to Spotify" was wrong, the default is YouTube): `music::spawn_watcher` returns at once on mobile (`if cfg!(mobile) { return; }`), so a phone whose saved service is Spotify (the user's, switched before step 4 hid the music bar) stops starting a doomed `osascript` every 3 s. `cfg!` keeps the code compiled, so the Android build has no dead-code warnings.
   - S-1 (security, nit, verified with `git check-ignore`): `src-tauri/gen/android/.gitignore` adds `*.jks` and `*.keystore`, matching the `fs.deny` list, so a keystore saved in the folder in 8c can't be committed.
   - F-2 (feature, nit): `useBackClose` logs a failed `onBackButtonPress` registration or unregistration (`console.error`) instead of leaving an unhandled rejection, so a regression after an upgrade isn't silent.
   - **Tests:** none new: a platform early return, ignore patterns, and error logging, none reachable from the Vitest suite.
   - **Check:** builder gate; `cargo fmt --check`; Android debug build with no Rust warnings; `git check-ignore` now reports both keystore paths ignored; on the phone, back still closes Settings and then backgrounds the app.

10. **Fix the dev-server deny list from step 8** (added after the fourth review). S-1 (security, should-fix, verified): step 8's `server.fs.deny` copied an older, shorter default list, and setting `deny` replaces Vite's defaults, so it removed protection for `*.key`, `*.p12`, `*.pfx`, `*.cer`, `*.der`, `.npmrc` and `.yarnrc.yml`. `vite.config.ts` now repeats Vite 8.3.3's exact list from `node_modules/vite`, then our entries, plus `**/.tauri/**` (the CLI's options file with a local token was served). The comment says to re-check the list after a Vite upgrade. `gen/android/.gitignore` adds `*.p12` and `*.pfx`. **Tests:** none: config. **Check:** builder gate; live probe returns 403 for the `.tauri` file and a `.p12`, `.npmrc` and `.key` path, and 200 for the app page; the phone still loads. After this, only must-fix findings block the feature; the rest go to `DEFECTS.md` or the PR.

## Dependencies

None. No npm or cargo packages are added. Toolchain only, outside the repo: Android Studio (with SDK, Platform-Tools, NDK and its bundled JDK), installed by the user; the `aarch64-linux-android` Rust target.

## Out of scope

- Background timer, phase-end notification, notification permission, the alert channel and its chime (8b). Until then, focus pauses when the screen turns off (the existing sleep detection) and there's no alert on Android.
- Export on Android, Auto Backup, release signing and developer verification (8c). The export buttons stay and fail with an error on the phone until then.
- Emulator targets, iOS, music on mobile, a portrait redesign of the scene (it keeps today's `useFit` scaling), swipe between scenes, a wake lock.

## Risks

- **`afplay`/osascript/curl processes on Android:** gated or never reached (music bar hidden, thumbnail fetch skipped, chime gated).
- **Safe-area insets read as 0 in the Android WebView** while the app is drawn edge-to-edge: checked by screenshot in step 5. If content sits under the bars and `env()` doesn't help, stop and replan (likely a few lines of window-insets config in the generated `MainActivity`).
- **`window.show()` / `visible` on mobile:** sidestepped by `tauri.android.conf.json` making the window visible from the start.
- **Dev server over the LAN:** `tauri android dev` serves Vite over the LAN (`TAURI_DEV_HOST`, already in `vite.config.ts`). On Android 17 the app needs the local network permission for that (step 3). The phone is connected by wireless debugging (the USB debug link never came up on this phone), so the phone and the Mac must share a Wi-Fi network. If the dev server still can't be reached, the fallback is the debug APK from `tauri android build` installed with `adb install`.
- **Breaking the Mac:** every step runs clippy and all tests on the Mac target, and the user runs the Mac smoke checklist at review: tray shows the countdown and menu; closing the window hides it; Settings shows all three toggles and they still apply; launch at login still lists; the DB still has the user's history (dev DB in dev).

## Why

- **Back button via `onBackButtonPress` registered only while something is open**, not via `history.pushState`: history entries have to be popped by hand whenever a layer closes on its own (Cancel, Save, Escape), and a stale entry makes back do nothing visible. Registering the listener only while the stack is non-empty leaves Tauri's fallback in charge the rest of the time. That fallback finishes the activity, so `MainActivity` overrides `onBackPressed()` to move the task to the background instead: a JS handler can't do that (it can only `exit`), and overriding the one method both Tauri fallbacks call is smaller than registering a native callback and getting its priority right against Tauri's.
- **`TAURI_ENV_PLATFORM` at build time** instead of `@tauri-apps/plugin-os` or the user agent: no new dependency, no async call before first render, and dead-code elimination keeps the desktop bundle as it is.
- **A tray stub file** instead of `cfg` at each call site: about ten call sites across five modules stay untouched, as `SPEC.md` decided.
- **`(hover: none)` for the touch CSS** instead of `IS_MOBILE` classes: it describes the actual input, and the Mac never matches it.
- **A debug-only local network permission (step 3)** instead of `adb reverse` or a lower `targetSdk`. `adb reverse` would route the dev server over loopback, which Android doesn't count as the local network, but it has to be set up every session and the CLI rewrites the dev URL to the LAN address on its own. Lowering `targetSdk` to 36 would dodge the rule for every build, release included, and Android raises the minimum target over time. The debug manifest touches only dev builds, and the release app never needs the LAN.
