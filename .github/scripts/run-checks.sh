#!/bin/bash
# run-checks.sh: runs the project's .claude/builder-checks in CI, the same checks the builder's
# git hooks run on the Mac. Copied unchanged into each project (as .github/scripts/run-checks.sh)
# by /create-ci, from ~/harness/plugins/builder/templates/ci/. Don't edit the copy: change the
# harness template, run its tests (tests/ci/run.sh) and copy it again.
#
# Usage (from anywhere in the repo; checks run from its root):
#   run-checks.sh <base>           runs the checks whose paths the changes since <base> touch,
#                                  plus every check with no paths (a PR: base = the PR's base commit).
#                                  Every check when the changes touch CI itself: the checks file,
#                                  .github/workflows/ or this runner. A new check, or a changed setup
#                                  step, is then proven on its own PR, not first after the merge
#   run-checks.sh                  runs every check (a push to the trunk, or a manual run)
#   run-checks.sh --plan [<base>]  prints the names of the checks that would run, one line,
#                                  space-separated with a space at each end (" lint test "), so a
#                                  workflow step can test contains(..., ' test ') before its setup
#
# Reads the file the way bin/builder does: blank lines and # comments are skipped; on-edit, slow and
# full-path lines aren't checks (a check marked slow runs here like any other); a check's paths are
# prefixes ("src/" matches src/a.ts). Fails loudly, never silently passes: on a line it can't read, a missing file, a file with no checks, or a base
# it can't diff against. A failing check doesn't stop the others; the exit code is 1 if any failed.
# Written for bash 3.2 (macOS runners).

set -u
cd "$(git rev-parse --show-toplevel 2>/dev/null)" || { echo "run-checks: not inside a git repo." >&2; exit 1; }
CHECK_LINE='^([a-z0-9][a-z0-9-]*)([[:space:]]*\(([^)]*)\))?:[[:space:]]*(.+)$'
file=.claude/builder-checks

plan=0
if [ "${1:-}" = "--plan" ]; then plan=1; shift; fi
base="${1:-}"
[ $# -le 1 ] || { echo "usage: run-checks.sh [--plan] [<base>]" >&2; exit 2; }

[ -f "$file" ] || { echo "run-checks: no $file in $(pwd). CI has nothing to run." >&2; exit 1; }

if [ -n "$base" ]; then
  git rev-parse -q --verify "$base^{commit}" >/dev/null 2>&1 \
    || { echo "run-checks: can't find the base commit '$base' (check out with fetch-depth: 0)." >&2; exit 1; }
  changed="$(git diff --name-only "$base"...HEAD)" \
    || { echo "run-checks: can't diff against '$base'." >&2; exit 1; }
  ci_change="$(printf '%s\n' "$changed" | grep -E '^(\.claude/builder-checks|\.github/workflows/.*|\.github/scripts/run-checks\.sh)$' | head -1)"
  if [ -n "$ci_change" ]; then
    [ "$plan" = 1 ] || echo "This change touches CI itself ($ci_change), so every check runs."
    base=""
  fi
fi

# Decide what runs. Names go in $selected; lines that can't be read go in $bad.
selected=""; bad=""; names=""; total=0
while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in ''|'#'*) continue ;; esac
  if ! [[ "$line" =~ $CHECK_LINE ]]; then bad="$bad
  $line"; continue; fi
  name="${BASH_REMATCH[1]}"; scope="${BASH_REMATCH[3]}"
  case "$name" in on-edit|slow|full-path) continue ;; esac
  total=$((total + 1))
  case " $names " in *" $name "*) bad="$bad
  $line   (a second check named $name)"; continue ;; esac
  names="$names $name"
  if [ -n "$scope" ] && [ -n "$base" ]; then
    hit=0
    for p in $(printf '%s' "$scope" | tr ',' ' '); do
      while IFS= read -r f; do
        [ -n "$f" ] || continue
        case "$f" in "$p"*) hit=1; break ;; esac
      done <<< "$changed"
      [ "$hit" -eq 1 ] && break
    done
    [ "$hit" -eq 1 ] || continue
  fi
  selected="$selected $name"
done < "$file"

if [ -n "$bad" ]; then echo "run-checks: can't read these lines of $file:$bad" >&2; exit 1; fi
[ "$total" -gt 0 ] || { echo "run-checks: $file has no checks. CI has nothing to run." >&2; exit 1; }

if [ "$plan" = 1 ]; then echo "$selected "; exit 0; fi

if [ -z "$selected" ]; then
  echo "No check covers the files this change touches. Nothing to run."
  exit 0
fi

# Run them, in file order, each in its own log group.
failed=""; passed=""
while IFS= read -r line || [ -n "$line" ]; do
  case "$line" in ''|'#'*) continue ;; esac
  [[ "$line" =~ $CHECK_LINE ]] || continue
  name="${BASH_REMATCH[1]}"; cmd="${BASH_REMATCH[4]}"
  case "$selected " in *" $name "*) ;; *) continue ;; esac
  echo "::group::$name: $cmd"
  if sh -c "$cmd" </dev/null 2>&1; then
    echo "::endgroup::"; echo "pass  $name"; passed="$passed $name"
  else
    echo "::endgroup::"; echo "::error title=Check failed::$name: $cmd"; failed="$failed $name"
  fi
done < "$file"

summary="Passed:${passed:- none}
Failed:${failed:- none}"
echo "$summary"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  { echo "### builder-checks"; echo; echo "- Passed:${passed:- none}"; echo "- Failed:${failed:- none}"; } >> "$GITHUB_STEP_SUMMARY"
fi
[ -z "$failed" ]
