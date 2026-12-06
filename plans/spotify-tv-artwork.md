# Spotify artwork on the TV

**Goal:** When Spotify is the music service, the shelf TV in the counter scene shows the current track's album art, the same way it already shows the YouTube station's thumbnail. This is the `SPEC.md` → Future item, designed in a grilling round on 2026-12-05.

**Decisions from the grilling round:**
- The artwork URL travels in the music snapshot, and `<img>` loads it directly.
- Only `https://i.scdn.co/` URLs are accepted.
- With no artwork or a failed load, the TV shows the drawn play button, silently.
- Paused art dims through the existing `.tv-screen.off` class.
- Square art is cropped by `object-fit: cover`.
- Art swaps instantly on a song change.
- The art appears on the TV only.
- Tests are Rust unit tests.

**Contract:**
- `MusicSnapshot` gains `artwork_url: Option<String>`, serialized as `artworkUrl: string | null` in `src/types.ts`.
  - It is Spotify only, read from the app, never stored, and cleared on a switch to YouTube, all like `now_playing`.
- `spotify::Status` gains `artwork_url: Option<String>`.
- `spotify::status()`'s AppleScript returns a 4th line: `artwork url of current track`.
- No new commands or events. The existing `music` event carries the field.

**Security review:** on. A URL from another app's output ends up in an `<img src>`.

## Affects

- `src-tauri/src/music.rs`:
  - `spawn_watcher` copies status into the snapshot.
  - `change()` clears Spotify-only fields when the service isn't Spotify, and `artwork_url` must be cleared there too.
  - `load()` builds the snapshot, so it needs the new field.
  - `publish()` refreshes the tray only on `playing`/`service` changes. Artwork changes must not add tray rebuilds (they won't, because the condition is unchanged).
- `src-tauri/src/music/spotify.rs` `status()`: the parsing of `playing`, `volume` and `track` (the `now_playing` line) is at risk when a 4th line is added. A mis-split would break the music bar's track title and the play/pause sync.
- **Struct literals:**
  - `music.rs` test `save_and_load_round_trip`.
  - `youtube.rs` test `desired_state_is_a_quoted_js_string`.
  - `load()`.

  All three need the new field to compile. The round-trip test must also assert that `artwork_url` isn't persisted.
- `src/cafe/useTvThumbnail.ts` → `src/cafe/Scene.tsx`: the TV overlay.
  - The YouTube path must keep working unchanged.
  - `brokenThumbnail` is keyed by URL, so a new track's URL gets a fresh try.
- `src/MusicBar.tsx` and `src-tauri/src/tray.rs` read the snapshot but don't use the new field. No change to either.
- `docs/ARCHITECTURE.md` → Music (YouTube thumbnails and Spotify bullets).

## Steps

1. **Pin today's Spotify status parsing** `[tests]`.
   - Move the line parsing out of `spotify::status()` into a pure `fn parse_status(out: &str) -> Option<Status>`. It's a straight move with no behavior change.
   - Before coding, the user runs `! osascript -e 'tell application "Spotify" to artwork url of current track'` with a track playing. This confirms the property exists and returns an `https://i.scdn.co/image/…` URL. If it doesn't, stop and replan.
   - **Tests** (in `spotify.rs`): `parse_status` reads:
     - playing, volume and track from 3-line output;
     - `paused` as not playing;
     - an empty track line as `None`;
     - garbage or empty output as `None`.
   - **Check:** `cargo test` (new tests pass on the moved code), `cargo clippy -- -D warnings`.

2. **Read and carry the artwork URL in Rust.**
   - Add `artwork url of current track` to the AppleScript in its own `try`, so a failure leaves the track line intact. It's output as a 4th line.
   - `parse_status` keeps it only if it starts with `https://i.scdn.co/`, the same pattern as `youtube::og_image`'s ytimg check.
   - Add `artwork_url` to `Status` and `MusicSnapshot` (`None` in `load()`).
   - Set it in `spawn_watcher` next to `now_playing`, and clear it in `change()` when the service isn't Spotify.
   - **Tests:**
     - `parse_status` reads a valid artwork line.
     - It rejects `http://`, other hosts (`https://evil.com/…`, `https://i.scdn.co.evil.com/…`) and an empty line.
     - 3-line output still parses, with no artwork.
     - The round-trip test asserts `artwork_url: None` after load.
   - **Check:** `cargo test`, `cargo clippy -- -D warnings`.

3. **Show it on the TV, and update the docs.**
   - Add `artworkUrl: string | null` to `MusicSnapshot` in `src/types.ts`.
   - `useTvThumbnail` returns `music.artworkUrl` when the service is Spotify, and keeps its YouTube effect as is. The hook's call order doesn't change: the effect still runs, and the branch is on the return value.
   - `Scene.tsx` doesn't change: the existing dimming and `onError` fallback apply.
   - Update `docs/ARCHITECTURE.md` → Music, and `SPEC.md`:
     - Move the item from Future into the "Cafe details" TV sentence.
   - **Tests:** none new. The hook gains only a one-line service branch, with no logic worth a Vitest (decided in grilling).
   - **Check:** `npm run lint`, `npm test`, `npx tsc --noEmit`, `cargo test`.
   - **Manual check in `npm run tauri dev`:**
     - Art appears.
     - It changes within ~3 s of a skip.
     - It dims on pause.
     - The play button returns when Spotify quits or the network is off.
     - YouTube's thumbnail still shows after switching back.

## Dependencies

None.

## Out of scope

- Art in the music bar or the tray.
- A fade between songs.
- Letterboxing or a placeholder image.
- Fetching or caching art through Rust.
- Art for the YouTube path beyond what exists.

## Risks

- **`artwork url` missing or empty in the installed Spotify version.** Step 1's `osascript` check catches this before any code depends on it.
- **The extra AppleScript line breaks parsing.** The artwork read has its own `try`, and `parse_status` tests cover 3- and 4-line output.
- **A track title containing a newline would shift lines.** This was already true for the track line. The host check means a shifted line can't become a non-scdn URL, so the worst case is no art.
- **More `music` events?** None: artwork only changes with the track, which already emits through `now_playing`.

## Why

- **Snapshot plus direct `<img>`, not a Rust fetch:** the 3 s poll already runs the AppleScript, and `"csp": null` lets the webview load the CDN image. YouTube needs a fetch only because it scrapes `og:image`.
- **Host check in Rust at the boundary** (convention 3): the URL comes from another app's output. Once it's checked there, React trusts the snapshot.
- **Step 1 extracts `parse_status`:** today's parsing is untested and lives inside a function that shells out. Making it pure lets the regression tests pin behavior before the 4th line is added.
