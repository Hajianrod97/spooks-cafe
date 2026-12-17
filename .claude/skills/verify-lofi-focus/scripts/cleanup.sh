#!/usr/bin/env bash
# Stops what launch.sh started (by recorded pid, and only if the pid still runs our command), then
# removes the run's folder. Never touches .verify-evidence/. Safe to run twice. If it refused to
# signal a recorded pid that is still alive, it keeps the folder (the only record of that pid) and
# exits 1.
set -uo pipefail
HERE=$(cd "$(dirname "$0")" && pwd -P)
. "$HERE/lib.sh"

if [ ! -d "$RUN" ]; then
  echo "nothing to clean up"
  exit 0
fi

# End the WebDriver session first, only if the app is ours.
if [ -f "$RUN/app.pid" ] && [ -f "$RUN/session" ] && [ "$(listener $WD_PORT)" = "$(cat "$RUN/app.pid")" ]; then
  curl -s --max-time 3 -X DELETE "http://127.0.0.1:$WD_PORT/session/$(cat "$RUN/session")" >/dev/null || true
fi

# A pid can be reused once its process dies, so match the command line and the recorded start time
# before signalling (see lib.sh `started`). Never by name. Returns 1 when it left a live pid alone:
# unlike "already gone" or "stopped", that pid may still be our app, so the record must outlive it.
stop() {
  local name=$1 expect=$2 pid
  [ -f "$RUN/$name.pid" ] || return 0
  pid=$(cat "$RUN/$name.pid")
  alive "$pid" || return 0
  if [[ "$(cmdline "$pid")" != *"$expect"* || "$(started "$pid")" != "$(cat "$RUN/$name.start" 2>/dev/null)" ]]; then
    echo "pid $pid is no longer our $name (now: $(cmdline "$pid"), started $(started "$pid")); leaving it alone"
    return 1
  fi
  kill "$pid"
  for _ in $(seq 1 20); do alive "$pid" || break; sleep 0.5; done
  if alive "$pid"; then kill -9 "$pid"; echo "$name (pid $pid) needed SIGKILL"; fi
  echo "stopped $name (pid $pid)"
}
refused=0
stop app "$BIN" || refused=1
stop vite "node_modules/.bin/vite" || refused=1

for port in $VITE_PORT $WD_PORT; do
  pid=$(listener "$port")
  [ -z "$pid" ] || echo "note: port $port is held by pid $pid ($(cmdline "$pid")), which this run didn't start"
done

if [ "$refused" = 1 ]; then
  echo "kept $RUN: it is the only record of the pid(s) above. If a pid is our leftover app or vite, stop it yourself; once none is running, remove $RUN and run again." >&2
  exit 1
fi

# The path check keeps a wrong $RUN from ever reaching rm.
case "$RUN" in
  */.verify-run) rm -rf "$RUN" ;;
  *) echo "refusing to remove $RUN" >&2; exit 1 ;;
esac
echo "cleaned up; evidence (if any) is untouched in $ROOT/.verify-evidence"
