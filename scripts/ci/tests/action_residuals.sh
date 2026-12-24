#!/usr/bin/env bash
# action_residuals.sh — the executed per-scenario proof for the action residual unit (#2997).
#
# Usage:
#   bash scripts/ci/tests/action_residuals.sh ACT.OWNER.1
#   bash scripts/ci/tests/action_residuals.sh ACT.OWNER.2
#
# scenario_attest.py runs this harness for the Verify: lines in the issue body and reads its
# `ok: <ID>` / `FAIL: <ID>` lines. Each id runs the real check and exits non-zero unless it
# passed.
#
# @verify=ACT.OWNER.1
# @verify=ACT.OWNER.2
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

id="${1:-}"

run() {
  local log rc=0
  log="$(mktemp "${TMPDIR:-/tmp}/action-residuals.XXXXXX")"
  "$@" >"$log" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id"
  else
    echo "FAIL: $id — exit $rc: $(tail -1 "$log" 2>/dev/null)"
  fi
  rm -f "$log"
  return "$rc"
}

case "$id" in
  ACT.OWNER.1)
    # The claims feed is built from the ledger and checked against the registry: every non-PROVEN
    # action row resolves to the open unit #2997, and every resolved owner is an OPEN unit.
    python3 scripts/build-coverage.py >/dev/null 2>&1 || {
      echo "FAIL: ACT.OWNER.1 — build-coverage.py failed"
      exit 1
    }
    run python3 -I scripts/ci/check-claims-feed.py
    ;;
  ACT.OWNER.2)
    # Every non-PROVEN action row is owned (a residual or a write binding), the residual set is
    # exact, and no residual is reported PROVEN.
    python3 -I scripts/claims/action-residuals.py --check >/dev/null 2>&1 || {
      echo "FAIL: ACT.OWNER.2 — action-residuals.py --check failed"
      exit 1
    }
    run python3 -I scripts/verify-claims.py --summary --bindings scripts/claims/write-bindings.json
    ;;
  *)
    echo "FAIL: ${id:-<none>} — unknown scenario (expected ACT.OWNER.1 or ACT.OWNER.2)"
    exit 1
    ;;
esac
