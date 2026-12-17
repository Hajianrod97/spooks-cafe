#!/usr/bin/env bash
# Tests scripts/cleanup.sh against throwaway copies of the skill's scripts, so the real repo and
# any live .verify-run are never touched: lib.sh derives ROOT (and so RUN and BIN) from where it
# sits, and the copies sit in a temp tree. Prints PASS or FAIL per case; exits 1 on any FAIL.
set -uo pipefail

SRC=$(cd "$(dirname "$0")/../scripts" && pwd -P)
# pwd -P: ps shows the resolved path, and cleanup.sh matches the command line against $BIN.
TMP=$(cd "$(mktemp -d "${TMPDIR:-/tmp}/verify-cleanup-test.XXXXXX")" && pwd -P)
PIDS=()
finish() {
  for p in "${PIDS[@]:-}"; do [ -z "$p" ] || kill "$p" 2>/dev/null; done
  case "$TMP" in */verify-cleanup-test.*) rm -r "$TMP" ;; esac
}
trap finish EXIT

fails=0 bad=0
fail() { echo "FAIL  $1: $2"; bad=1; fails=1; }
# Closes a case: bad is per case, fails is for the exit code.
report() {
  if [ "$bad" = 0 ]; then echo "PASS  $1"; else echo "$OUT" | sed 's/^/      /'; fi
  bad=0
}

# A fresh copy of the scripts under $TMP/<case>; prints the repo root of that copy.
tree() {
  local scripts=$TMP/$1/.claude/skills/verify-lofi-focus/scripts
  mkdir -p "$scripts" "$TMP/$1/.verify-run/home"
  cp "$SRC/lib.sh" "$SRC/cleanup.sh" "$scripts/"
  echo "$TMP/$1"
}

# Stands in for the verify build: a script at $BIN, so `ps` shows /bin/bash <BIN> and the command
# line matches what cleanup.sh expects. A loop of short sleeps, not one long sleep, so killing it
# leaves no orphan holding on for long. Prints the pid.
spawn_app() {
  local root=$1 bin=$1/src-tauri/target/verify/debug/lofi-focus pid
  mkdir -p "$(dirname "$bin")"
  printf '#!/bin/bash\nwhile :; do sleep 1; done\n' >"$bin"
  chmod +x "$bin"
  "$bin" </dev/null >/dev/null 2>&1 &
  pid=$!
  PIDS+=("$pid")
  # The fork shows the parent's command line until bash has exec'd the script.
  for _ in $(seq 1 50); do
    [[ "$(ps -o command= -p "$pid")" == *"$bin"* ]] && break
    sleep 0.1
  done
  echo "$pid"
}

# The start time as launch.sh records it, using the copy's own lib.sh.
start_of() { ( . "$1/.claude/skills/verify-lofi-focus/scripts/lib.sh"; started "$2" ); }

# Runs the copy's cleanup.sh; sets OUT and CODE.
run_cleanup() {
  OUT=$(bash "$1/.claude/skills/verify-lofi-focus/scripts/cleanup.sh" 2>&1)
  CODE=$?
}

# --- 1. Our pid, but the recorded start time is wrong: cleanup must refuse AND keep its record.
root=$(tree wrong-start)
pid=$(spawn_app "$root")
echo "$pid" >"$root/.verify-run/app.pid"
echo "Thu Jan  1 00:00:00 1970" >"$root/.verify-run/app.start"
run_cleanup "$root"
name=wrong-start
[ "$CODE" -ne 0 ] || fail $name "exited 0 after refusing a live pid"
[ -f "$root/.verify-run/app.pid" ] || fail $name ".verify-run/app.pid was deleted while pid $pid is still alive"
kill -0 "$pid" 2>/dev/null || fail $name "refused pid $pid should have been left running"
report $name

# --- 2. Launch was killed between writing app.pid and app.start: no start time to compare.
root=$(tree missing-start)
pid=$(spawn_app "$root")
echo "$pid" >"$root/.verify-run/app.pid"
run_cleanup "$root"
name=missing-start
[ "$CODE" -ne 0 ] || fail $name "exited 0 after refusing a live pid"
[ -f "$root/.verify-run/app.pid" ] || fail $name ".verify-run/app.pid was deleted while pid $pid is still alive"
kill -0 "$pid" 2>/dev/null || fail $name "refused pid $pid should have been left running"
report $name

# --- 3. Our own app, recorded properly: stopped, record removed, exit 0 (the path that must not break).
root=$(tree our-app)
pid=$(spawn_app "$root")
echo "$pid" >"$root/.verify-run/app.pid"
start_of "$root" "$pid" >"$root/.verify-run/app.start"
run_cleanup "$root"
name=our-app
[ "$CODE" -eq 0 ] || fail $name "exited $CODE"
! kill -0 "$pid" 2>/dev/null || fail $name "our app (pid $pid) is still running"
[ ! -e "$root/.verify-run" ] || fail $name ".verify-run was not removed"
report $name

exit $fails
