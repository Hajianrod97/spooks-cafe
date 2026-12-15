# shellcheck shell=bash
# Shared by launch.sh, doctor.sh and cleanup.sh. Sourced, never run.

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd -P)
RUN=$ROOT/.verify-run
# A separate target dir: the user's own `tauri dev` keeps target/debug (and its warm cache), and
# only this binary carries the WebDriver port.
BIN=$ROOT/src-tauri/target/verify/debug/lofi-focus
VITE_PORT=1420
WD_PORT=4445
# What decides whether the running build is "this branch's": docs and the skill itself don't.
APP_PATHS=(src src-tauri index.html vite.config.ts package.json tsconfig.json)

alive() { kill -0 "$1" 2>/dev/null; }
cmdline() { ps -o command= -p "$1" 2>/dev/null || true; }
# The pid listening on a TCP port, or nothing.
listener() { lsof -nP -iTCP:"$1" -sTCP:LISTEN -t 2>/dev/null | head -1 || true; }

# One hash of the app's source as it is now: the committed trees of APP_PATHS, the uncommitted
# diff and the untracked files. launch.sh records it; doctor.sh compares.
fingerprint() {
  (
    cd "$ROOT" || exit 1
    git rev-parse "${APP_PATHS[@]/#/HEAD:}"
    git diff HEAD -- "${APP_PATHS[@]}"
    git ls-files --others --exclude-standard -z -- "${APP_PATHS[@]}" | xargs -0 -n1 git hash-object
  ) | shasum | cut -d' ' -f1
}
