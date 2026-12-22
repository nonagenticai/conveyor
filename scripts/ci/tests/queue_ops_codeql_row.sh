#!/usr/bin/env bash
# queue_ops_codeql_row.sh — acceptance harness for conveyor#3255.
#
# Asserts the queue-operations triage table's CodeQL row names the repository's real
# CodeQL remedy (the GitHub default setup) and no longer sends an operator to re-run or
# fix a `codeql.yml` that does not exist in this tree. Executed from the checked-out
# tree and reported as `ok: QUEUEOPS.1` (or `FAIL: QUEUEOPS.1`, exit 1). The scenario
# attestation runs `bash scripts/ci/tests/queue_ops_codeql_row.sh QUEUEOPS.1` and reads
# that line; with no argument every scenario runs. No compile, no repository mutation.
#
# @verify=QUEUEOPS.1 the CodeQL row sends the operator to the default setup, not a phantom file
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

# A hook-injected GIT_DIR would redirect any git probe away from the real checkout.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_COMMON_DIR GIT_PREFIX \
      GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES

target="${1:-all}"
fail=0
ok() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }
wants() { [ "$target" = "all" ] || [ "$target" = "$1" ]; }

SKILL=.claude/skills/queue-operations/SKILL.md
PHANTOM='re-run or fix `codeql.yml`'

# ---- QUEUEOPS.1 ---------------------------------------------------------------------------
if wants QUEUEOPS.1; then
  if [ ! -f "$SKILL" ]; then
    bad "QUEUEOPS.1 $SKILL is missing from the tree"
  else
    row="$(grep -F 'code scanning (CodeQL)' "$SKILL" || true)"
    if [ -z "$row" ]; then
      bad "QUEUEOPS.1 the triage table carries no CodeQL row"
    elif printf '%s' "$row" | grep -qF "$PHANTOM"; then
      bad "QUEUEOPS.1 the row still directs the operator to the phantom codeql.yml"
    elif ! printf '%s' "$row" | grep -qF 'default setup'; then
      bad "QUEUEOPS.1 the row does not name the GitHub default setup"
    elif ! printf '%s' "$row" | grep -qF 'gh api repos/nonagenticai/conveyor/code-scanning/default-setup'; then
      bad "QUEUEOPS.1 the row does not name the default-setup check command"
    else
      ok "QUEUEOPS.1 the CodeQL row names the default setup, not a phantom workflow"
    fi
  fi
fi

exit "$fail"