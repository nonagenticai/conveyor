#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1993 (2026-12-25): the 1 WEB-SUITE-TRACE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R1993.P1 the 1 WEB-SUITE-TRACE keys are literal @verify tags on the keybind_gap_ci tests
# @verify=R1993.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/web-suite-trace_reaudit_1993.sh [R1993.P1|R1993.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1993.P1|R1993.P2) ;;
  *) echo "web-suite-trace_reaudit_1993.sh: unknown scenario $only (want R1993.P1|R1993.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_ci.rs"
README="docs/evidence/web-suite-trace-reaudit/2026-12-25/README.md"

if wants R1993.P1; then
  missing=""
  for key in \
    suite-stays-green \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R1993.P1 the 1 WEB-SUITE-TRACE keys are literal @verify tags on the keybind_gap_ci tests"
  else
    bad "R1993.P1 WEB-SUITE-TRACE literal tags missing:$missing"
  fi
fi

if wants R1993.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      web_suite_uploads_playwright_evidence_and_drag_spec_waits_on_persisted_move \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R1993.P2 the executed PASS receipts for all 1 WEB-SUITE-TRACE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R1993.P2 WEB-SUITE-TRACE executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
