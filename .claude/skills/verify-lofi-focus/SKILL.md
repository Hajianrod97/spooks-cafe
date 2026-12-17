---
name: verify-lofi-focus
description: Drive Spook's Cafe (the lofi-focus Mac app) the way a user does, through a WebDriver server inside a debug build, and capture proof of what it does. Use to verify a plan's [app] criteria, reproduce a bug in the running app, or prove a change works before finish.
---

# Verify Spook's Cafe

Spook's Cafe is a Tauri 2 Mac app: a React page in WKWebView over a Rust core that owns the timer and the SQLite database. This skill builds a debug copy with the `webdriver` cargo feature, runs it with its own `HOME` (so its data is isolated from the user's), and drives the real page and real backend through W3C WebDriver. Run every script from the repo root.

**It can't observe** (criteria there stay `[you]`): sound (the chime, YouTube, Spotify); anything outside the webview (notifications, the menu bar icon and menu, the hidden YouTube window, OS permission prompts); window chrome (drag regions, ⌘+/⌘− zoom, remembered size and position, always-on-top, launch at login); real input (clicks and keys are synthetic DOM events, `isTrusted: false`, so native hover and keyboard-only focus behaviour are not exercised); real-time durations (minutes run as seconds unless you pass `--real-time`); and Android (not covered).

Before driving a feature, read `verify-map/README.md`, then the feature's page. Its sub-feature IDs are what plans name in `[app]` criteria.

## Launch

```
.claude/skills/verify-lofi-focus/scripts/launch.sh [--real-time] [--chime]
```

From empty data: it builds into `src-tauri/target/verify` (a few seconds when warm, minutes on a cold checkout: allow a 10-minute timeout), starts Vite on port 1420 and the app with `HOME=.verify-run/home` (fresh database, seed tasks, 0 beans, idle, the Counter scene) and `LOFI_FAST=1`, then turns the chime off through Settings. It prints `READY:` with the pids when the page has rendered and the backend answered. Redirect its output to a file rather than piping it.

- A real window opens on the user's screen and a second menu bar icon appears. Say so if it matters; never touch the user's own Spook's Cafe window.
- It refuses, starting nothing, if port 1420 is already in use or a run is already live: that is the user's own `tauri dev` or something else's, not ours. **Never drive an instance this skill didn't start.**
- The app's WebDriver server listens on a random port in 30000–39999 chosen per run (written to `.verify-run/port`; the scripts read it, and `READY:` prints it). It is unauthenticated and the plugin does no Host or Origin check, so for the minutes a run is live a web page in the user's browser using DNS rebinding could in principle reach it. The random port makes that harder, not impossible, and the data it can reach is the run's isolated copy; this is why you never press Play music (it would drive the user's real Spotify). Clean up promptly.
- The data is isolated through `HOME`, with one leak: the page's `localStorage` (the open chalkboard tab and Report view) lives in `~/Library/WebKit/lofi-focus/`, shared with the user's own `tauri dev` runs. Always click the tab you need. Never press Play music.

## Doctor

```
.claude/skills/verify-lofi-focus/scripts/doctor.sh
```

Read-only. Prints OK or FAIL per line and exits 1 on any FAIL. It checks that both processes are ours, that the run's WebDriver port belongs to the app and 1420 to Vite, that the app's open database is under `.verify-run/home`, that the app source is unchanged since launch, and that WebDriver is ready. Run it before the first drive and after anything surprising. On any FAIL, run `cleanup.sh` and `launch.sh` again rather than drive.

## Drive

```
V=.claude/skills/verify-lofi-focus/scripts/verify.mjs      # node $V <command> ...
export VERIFY_LOG=.verify-evidence/<branch>/<sub-feature-id>/actions.log   # optional: records every command and its output
```

Elements are found by ARIA role and accessible name (the `aria-label`, else the label's or the element's own text), or by CSS. Flags: `--role`, `--name` (exact), `--name-has` (substring: use it for names that carry counts, like `Shop, 10 beans`), `--css`, `--text`. A command needs exactly one match and says how many it found if not.

| Command | What it does |
| --- | --- |
| `click <query>` | Click the one match. |
| `type <query> <text>` | Clear the field and type (`--append` keeps its text). |
| `key <Escape\|Enter\|Tab\|Space\|Backspace\|Arrow…\|Home\|End\|char>` | Press a key on whatever has focus. |
| `text <query>` | Print the match's text. |
| `attrs <query>` | Print the match's attributes, `name="value"` per line: ARIA checks such as `aria-hidden` or `aria-label` on elements `snap` doesn't list. Needs a visible element, like every query. |
| `count <query>` | Print how many visible matches. |
| `wait <query> [--gone] [--timeout 30]` | Wait for a match (or its absence); exit 1 on timeout. Use this, never a fixed sleep. |
| `snap [--css <container>]` | One line per interactive element, `role "name" state`: the ARIA view of the screen. |
| `shot <file.png>` | Screenshot of the window's page, after finishing its finite animations. Prints `settled <n> animation(s)`, and a `warning:` when the page is hidden. |
| `reload` | Reload the page (needed after anything written to the database from outside). |
| `sql '<select …>'` | One read-only SELECT on this run's database. Dot-commands, `ATTACH` and file functions such as `writefile()` are refused. |

Stable handles in this app: the chalkboard sections are `role=tab` (Menu, To-do, Report); dialogs are `dialog[open]` (Settings, New to-do, Cafe shop, the task editor, This week's sessions); a task is picked with the hidden radio `--role radio --name-has "LeetCode"`; the timer sign is `.sign-label` and `.sign-clock`, the controls are buttons named `Start focus`, `Pause`, `Resume`, `Discard`, `End break`, `Continue focus`. Run `snap` to see what is on screen rather than guessing.

**A hidden page:** when the app isn't frontmost (the terminal is on top, which is the normal setup), WebKit calls the page hidden and runs no animation frames, so fade-ins stay on their first frame. `shot` finishes the finite animations first, so the image shows the end state, and warns when it did so on a hidden page. Anything else that waits on a frame may still be stale in that shot: cross-check it with `snap` or `text`. Activating the window from a background process doesn't work on macOS 14+.

Worked example, one focus block (seconds, thanks to `LOFI_FAST`):

```
node $V click --role tab --name Menu
node $V click --role radio --name-has LeetCode
node $V click --role button --name "Start focus"
node $V text --css .sign-label                      # Focus
node $V wait --css .sign-label --text Break --timeout 60
node $V sql "select task_id, duration_minutes, completed from sessions"
```

## Evidence

Write evidence to the directory you were given, by default `.verify-evidence/<branch>/` (git-ignored; `/` in the branch name becomes `-`), one subfolder per sub-feature ID. Record the command or action next to each artifact.

- Drive the real user path, not internal setters, test-only endpoints or direct database writes.
- Capture the action and the resulting state, not only the final screen.
- Check side effects (rows, files, messages) through a read-only second view, alongside what's visible.
- Mock only where production already isolates an external system.
- Reading the code is never proof that the app does something.

Here: the action is `VERIFY_LOG` (every command with its output); the resulting state is a `shot` and a `snap` taken before and after the action; the read-only second view is `sql` (sessions, bean_ledger, todos, owned_items, placements, settings). Seeding with `npm run db:grant-beans` against the run's data is a precondition, not proof, and the page for the feature says when it is needed.

## Cleanup

```
.claude/skills/verify-lofi-focus/scripts/cleanup.sh
```

Ends the WebDriver session, stops the app and Vite by their recorded pids (and only if those pids still run our command), checks the ports are free, and removes `.verify-run/`. It never touches `.verify-evidence/`. Safe to run twice. Run it after every failed attempt, too. If it refuses to signal a recorded pid that is still alive (its command line or start time no longer matches), it keeps `.verify-run/`, because that folder is the only record of the pid, and exits 1: check the pid, stop it yourself if it is the run's app, then remove `.verify-run/` and run cleanup again.

## Helpers

All in `scripts/`, all executable except `lib.sh`:

- `launch.sh [--real-time] [--chime]`: starts the isolated instance; prints `READY:` or fails and tears itself down.
- `doctor.sh`: the read-only health check above.
- `cleanup.sh`: stops what the run started and removes its data.
- `verify.mjs <command>`: the WebDriver client in the table above; no dependencies (Node's `fetch`).
- `lib.sh`: paths, ports and the source fingerprint, sourced by the three shell scripts.
