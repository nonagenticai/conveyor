#!/usr/bin/env bash
# Scenario-attestation harness for conveyor#2581 (conformance audit).
#
# Runs the three acceptance gates and prints one `ok: <id>` line per scenario on success:
#   AUDIT-CORPUS  — python3 scripts/proof/conformance-corpus.py --check
#   AUDIT-VERDICTS — bash proof/scripts/audit-witnesses.sh
#   AUDIT-PUBLISH — python3 scripts/proof/tests/test_conformance.py
# Exits non-zero and prints `FAIL: <id>: ...` (with the failing command's output) if any gate fails.
# Self-contained and offline: Python 3 and bash only.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

run_gate() {
  local id="$1"
  shift
  local output rc
  output="$("$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf 'FAIL: %s: %s (exit %d)\n' "$id" "$*" "$rc" >&2
    if [ -n "$output" ]; then
      printf '%s\n' "$output" >&2
    fi
    return 1
  fi
  printf 'ok: %s\n' "$id"
}

status=0
run_gate AUDIT-CORPUS python3 scripts/proof/conformance-corpus.py --check || status=1
run_gate AUDIT-VERDICTS bash proof/scripts/audit-witnesses.sh || status=1
run_gate AUDIT-PUBLISH python3 scripts/proof/tests/test_conformance.py || status=1
exit "$status"
