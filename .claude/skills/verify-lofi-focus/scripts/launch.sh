#!/usr/bin/env bash
# Starts an isolated verification instance of the Mac app from empty data and prints READY when
# it is usable. Options: --real-time (minutes stay minutes), --chime (leave the chime on).
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd -P)
. "$HERE/lib.sh"
# cargo is on the user's fish PATH only; this script runs under bash.
export PATH="$HOME/.cargo/bin:$PATH"

REALTIME=0 CHIME=0
for arg in "$@"; do
  case $arg in
    --real-time) REALTIME=1 ;;
    --chime) CHIME=1 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done

# Refuse before starting anything: a port we didn't open belongs to someone else's instance (most
# likely the user's own `tauri dev`), and driving it would mix their data into the proof.
for name in app vite; do
  if [ -f "$RUN/$name.pid" ] && alive "$(cat "$RUN/$name.pid")"; then
    echo "FAIL: a verification run is already live ($name pid $(cat "$RUN/$name.pid")). Run scripts/cleanup.sh first." >&2
    exit 1
  fi
done
pid=$(listener $VITE_PORT)
if [ -n "$pid" ]; then
  echo "FAIL: port $VITE_PORT is already in use by pid $pid ($(cmdline "$pid")). It isn't ours, so nothing was started and nothing was touched." >&2
  exit 1
fi
[ -x "$ROOT/node_modules/.bin/vite" ] || { echo "FAIL: no node_modules; run npm install first." >&2; exit 1; }

rm -rf "$RUN"
mkdir -p "$RUN/home"
READY=0
# From here on we own things, so a failure tears down exactly what this run started.
trap '[ "$READY" = 1 ] || { echo "launch failed: tearing down" >&2; "$HERE/cleanup.sh" >&2 || true; }' EXIT

echo "building (incremental; the first build in a fresh checkout takes minutes)..."
if ! (cd "$ROOT/src-tauri" && CARGO_TARGET_DIR="$ROOT/src-tauri/target/verify" cargo build --features webdriver) >"$RUN/build.log" 2>&1; then
  tail -25 "$RUN/build.log" >&2
  exit 1
fi

# Vite directly, not `npm run dev`: one pid that cleanup can own, with no wrapper to leave behind.
# Each process is started from this shell, never from `( cd && cmd & )`: that backgrounds the
# whole list, so `$!` becomes a wrapper's pid and the port check below can never match. Stdin and
# both output streams go away from the caller's, or a pipe such as `| tail` waits for them forever.
cd "$ROOT"
nohup node_modules/.bin/vite </dev/null >"$RUN/vite.log" 2>&1 &
echo $! >"$RUN/vite.pid"
started "$!" >"$RUN/vite.start"
for _ in $(seq 1 60); do
  [ "$(listener $VITE_PORT)" = "$(cat "$RUN/vite.pid")" ] && break
  sleep 0.5
done
[ "$(listener $VITE_PORT)" = "$(cat "$RUN/vite.pid")" ] || { echo "FAIL: Vite didn't take port $VITE_PORT" >&2; tail -10 "$RUN/vite.log" >&2; exit 1; }

# A random port per run, not a fixed well-known one. The plugin answers any request that reaches
# it (no Host or Origin check), so a DNS-rebinding web page could drive the app while a run is
# live. A random port makes that page's job harder, not impossible; what it could reach is this
# run's isolated copy of the data. Picked here, just before the app starts, not before the build:
# a cold build takes minutes, long enough for a stranger to take a port chosen at the start.
for _ in $(seq 1 50); do
  WD_PORT=$((30000 + RANDOM % 10000))
  [ -z "$(listener $WD_PORT)" ] && break
  WD_PORT=
done
[ -n "$WD_PORT" ] || { echo "FAIL: found no free port in 30000-39999" >&2; exit 1; }
echo "$WD_PORT" >"$RUN/port"

# HOME points at the run's folder, so the database, window state and any login item land there.
# cargo above kept the real HOME, which it needs.
APP_ENV=(HOME="$RUN/home" TAURI_WEBDRIVER_PORT="$WD_PORT")
[ "$REALTIME" = 1 ] || APP_ENV+=(LOFI_FAST=1)
cd "$ROOT/src-tauri"
# `env` execs nohup, which execs the binary, so `$!` stays the app's own pid.
nohup env "${APP_ENV[@]}" "$BIN" </dev/null >"$RUN/app.log" 2>&1 &
echo $! >"$RUN/app.pid"
started "$!" >"$RUN/app.start"
fingerprint >"$RUN/fingerprint"
git -C "$ROOT" rev-parse HEAD >"$RUN/commit"

# Drive only our own app: if something else took the port after we picked it, the app's server
# failed to bind, and the commands below would go to a stranger. Wait for the app itself to own it.
for _ in $(seq 1 120); do
  [ "$(listener "$WD_PORT")" = "$(cat "$RUN/app.pid")" ] && break
  sleep 0.5
done
if [ "$(listener "$WD_PORT")" != "$(cat "$RUN/app.pid")" ]; then
  echo "FAIL: port $WD_PORT is not owned by our app (owner: '$(listener "$WD_PORT")'); not driving it" >&2
  tail -10 "$RUN/app.log" >&2
  exit 1
fi

V=(node "$HERE/verify.mjs")
# Usable means the page has rendered and the Rust side answered, not that the process is up.
"${V[@]}" wait --role button --name "Start focus" --timeout 120 || { tail -15 "$RUN/app.log" >&2; exit 1; }

if [ "$CHIME" = 0 ]; then
  # The way a user does it, so the chime stays off for this run only (its database is fresh).
  "${V[@]}" click --role button --name Settings
  "${V[@]}" wait --role checkbox --name "Chime when a phase ends" --timeout 10
  "${V[@]}" click --role checkbox --name "Chime when a phase ends"
  "${V[@]}" click --role button --name Save
  "${V[@]}" wait --css "dialog[open]" --gone --timeout 10
  chime=$("${V[@]}" sql "select chime from settings where id = 1" | tail -1 | tr -d ' ')
  [ "$chime" = 0 ] || { echo "FAIL: chime is still on after Save (settings.chime = $chime)" >&2; exit 1; }
fi

READY=1
echo "READY: app pid $(cat "$RUN/app.pid"), vite pid $(cat "$RUN/vite.pid"), WebDriver http://127.0.0.1:$WD_PORT"
echo "  data: $RUN/home (isolated)  time: $([ "$REALTIME" = 1 ] && echo real || echo 'minutes run as seconds')  chime: $([ "$CHIME" = 1 ] && echo on || echo off)"
