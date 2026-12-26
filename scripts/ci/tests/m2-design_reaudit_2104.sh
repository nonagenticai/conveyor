#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2104 (2026-12-25): the 2 M2-DESIGN keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2104.P1 the 2 M2-DESIGN keys are literal @verify tags on the keybind_gap_spec_evidence tests
# @verify=R2104.P2 the executed PASS receipts for all 2 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/m2-design_reaudit_2104.sh [R2104.P1|R2104.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R2104.P1|R2104.P2) ;;
  *) echo "m2-design_reaudit_2104.sh: unknown scenario $only (want R2104.P1|R2104.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ACT="crates/actions/tests/keybind_gap_spec_evidence.rs"
README="docs/evidence/m2-design-reaudit/2026-12-25/README.md"

if wants R2104.P1; then
  missing=""
  for key in \
    M2.6 \
    M2.7 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2104.P1 the 2 M2-DESIGN keys are literal @verify tags on the keybind_gap_spec_evidence tests"
  else
    bad "R2104.P1 M2-DESIGN literal tags missing:$missing"
  fi
fi

if wants R2104.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      m2_6_coverage_has_one_owner_and_destination \
      m2_7_orchestration_design_maps_run_and_providers \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2104.P2 the executed PASS receipts for all 2 M2-DESIGN keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2104.P2 M2-DESIGN executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
