#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1978 (2026-12-25): the 1 ASSURANCE-CATCHUP keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R1978.P1 the 1 ASSURANCE-CATCHUP keys are literal @verify tags on the keybind_gap_ci tests
# @verify=R1978.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/assurance-catchup_reaudit_1978.sh [R1978.P1|R1978.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1978.P1|R1978.P2) ;;
  *) echo "assurance-catchup_reaudit_1978.sh: unknown scenario $only (want R1978.P1|R1978.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_ci.rs"
README="docs/evidence/assurance-catchup-reaudit/2026-12-25/README.md"

if wants R1978.P1; then
  missing=""
  for key in \
    B3.1 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R1978.P1 the 1 ASSURANCE-CATCHUP keys are literal @verify tags on the keybind_gap_ci tests"
  else
    bad "R1978.P1 ASSURANCE-CATCHUP literal tags missing:$missing"
  fi
fi

if wants R1978.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      forced_catchup_workflow_dispatches_both_daily_workflows \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R1978.P2 the executed PASS receipts for all 1 ASSURANCE-CATCHUP keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R1978.P2 ASSURANCE-CATCHUP executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
