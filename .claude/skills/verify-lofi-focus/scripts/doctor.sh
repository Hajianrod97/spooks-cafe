#!/usr/bin/env bash
# Read-only check that the running instance is the one launch.sh started, on this source, with
# its own data. Prints OK or FAIL per line; exits 1 on any FAIL. If it fails, relaunch.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd -P)
. "$HERE/lib.sh"

bad=0
ok() { echo "OK    $*"; }
fail() { echo "FAIL  $*"; bad=1; }

if [ ! -f "$RUN/app.pid" ] || [ ! -f "$RUN/vite.pid" ]; then
  fail "no verification run here ($RUN): run scripts/launch.sh"
  exit 1
fi
APP=$(cat "$RUN/app.pid")
VITE=$(cat "$RUN/vite.pid")

if ours app "$BIN"; then ok "app is up (pid $APP, the verify build, started when launched)"; else fail "app pid $APP is not the process launch.sh started (dead, another command, or another start time)"; fi
if ours vite "node_modules/.bin/vite"; then ok "vite is up (pid $VITE, started when launched)"; else fail "vite pid $VITE is not the process launch.sh started (dead, another command, or another start time)"; fi

if [ -z "$WD_PORT" ]; then
  fail "no WebDriver port recorded in $RUN/port"
elif [ "$(listener "$WD_PORT")" = "$APP" ]; then
  ok "port $WD_PORT (WebDriver) is the app's"
else
  fail "port $WD_PORT is not owned by the app (owner: '$(listener "$WD_PORT")')"
fi
[ "$(listener $VITE_PORT)" = "$VITE" ] && ok "port $VITE_PORT (page) is our vite's" || fail "port $VITE_PORT is not owned by our vite (owner: '$(listener $VITE_PORT)')"

# The proof that the data is isolated: the open database is under the run's folder.
if lsof -p "$APP" 2>/dev/null | grep -qF "$RUN/home/Library/Application Support/Lofi Focus/lofi-focus-dev.db"; then
  ok "database is open under $RUN/home"
else
  fail "the app does not have its database open under $RUN/home: do NOT drive it"
fi

if [ "$(fingerprint)" = "$(cat "$RUN/fingerprint")" ]; then
  ok "source unchanged since launch (commit $(cut -c1-7 "$RUN/commit"))"
else
  fail "source changed since launch: relaunch so the build is this branch's"
fi

if curl -s --max-time 3 "http://127.0.0.1:$WD_PORT/status" | grep -q '"ready": *true'; then ok "WebDriver reports ready"; else fail "WebDriver /status is not ready"; fi

exit $bad
