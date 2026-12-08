# Fix: the webview has no content security policy

**Bug:** `app.security.csp` is `null` in `src-tauri/tauri.conf.json`, so the webview will load images, scripts and connections from any origin. For the TV artwork, the Rust prefix checks (`https://i.scdn.co/` in `music/spotify.rs`, `https://i.ytimg.com/` in `music/youtube.rs`) are the only limit. There should be a second layer in the webview that only allows the app's own files plus those two image hosts. DEFECTS.md → Tooling and hardening, "`csp` is `null`".

**Reproduction:**
- `node -e '…require("./src-tauri/tauri.conf.json").app.security'` → `csp = null`, `devCsp = undefined`.
- `grep -c Content-Security-Policy dist/index.html` → `0`. Nothing injects a policy into the built page.
- In a built debug app (step 1 Check), running `Object.assign(new Image(), {src: "https://example.com/x.png"})` in the devtools console sends the request. No CSP error appears.

**Root cause:** `src-tauri/tauri.conf.json:28`, `"csp": null`. Tauri 2.12 injects a CSP only when this is set (`manager/mod.rs` `csp()`), so with `null` the browser default applies: anything is allowed. Confidence: high, because the config, the Tauri source and the built HTML all agree.

Gotcha found in the Tauri source: `csp()` is applied in `get_asset`, which serves only the embedded assets. `tauri dev` loads the Vite server (`localhost:1420`) directly, so **no CSP applies in dev**. Verification has to use a built app.

**Security review:** on.

## Affects

Every webview load in the built app:
- **Images:** the art is Vite-bundled. Small SVGs are inlined as `data:` URIs, and CSS `mask-image: url("data:…")` (`Scene.tsx` `maskTo`, `menu.css:336`) also counts as `img-src`. TV `<img>` (`Scene.tsx:199`) loads from `i.scdn.co` / `i.ytimg.com`.
- **Styles:** React `style={{}}` writes through CSSOM, which `style-src` doesn't restrict. Production CSS comes from `<link>` files. There are no inline `<style>` tags.
- **Fonts:** Fredoka and Kalam have no `@font-face`, so they're system fonts or fallbacks. No font loads.
- **Scripts:** a single `<script type="module">` bundle from `'self'`.
- **IPC:** Tauri invoke uses `ipc:` / `http://ipc.localhost` and needs `connect-src`.
- **Dev:** unaffected (see the gotcha above).

## Steps

1. **Reproduce in a test, then set the policy.**
   **Test:** `src/csp.test.ts` (Vitest) reads `src-tauri/tauri.conf.json` and asserts that `app.security.csp`:
   - has `default-src 'self'`;
   - has an `img-src` of exactly `'self' data: https://i.scdn.co https://i.ytimg.com`, with no `*`, bare `https:` or `http:`;
   - has `connect-src` including `ipc: http://ipc.localhost`.
   Today it fails because `csp` is `null`.
   **Fix:** in `tauri.conf.json`:
   ```json
   "csp": {
     "default-src": "'self'",
     "img-src": "'self' data: https://i.scdn.co https://i.ytimg.com",
     "connect-src": "ipc: http://ipc.localhost",
     "object-src": "'none'"
   }
   ```
   No `'unsafe-inline'`, because nothing needs it (see Affects). If the built app shows a violation, report it and amend the plan rather than loosening the policy on the fly.
   Add a line to `CLAUDE.md` → Critical gotchas: the CSP applies only to built apps, and a new remote image host must be added to `img-src`.
   **Check:**
   - The test fails before the fix and passes after. `npm test`, `npm run lint` and `cargo test` pass.
   - `npm run tauri build -- --debug` (a debug bundle uses the dev DB and has devtools; `release:install` stays user-only). In the built app:
     - The cafe art, masks/tints, menu checkmarks and shop thumbnails all render.
     - Spotify artwork and the YouTube thumbnail show on the TV.
     - The devtools console has no CSP violations.
     - The probe `new Image()` to `example.com` is now refused with a CSP error.
   - The user checks these visually.

## Dependencies

None.

## Out of scope

- A tighter `dev` policy (`devCsp`). It does nothing while dev loads the Vite server directly.
- Tauri capability and permission audit (`src-tauri/capabilities/default.json`). Log it to DEFECTS.md if it's worth doing.
