#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2227 (2026-12-25): the 1 RWG-REPORT keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2227.P1 the 1 RWG-REPORT keys are literal @verify tags on the keybind_gap_spec_evidence tests
# @verify=R2227.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/rwg-report_reaudit_2227.sh [R2227.P1|R2227.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2227.P1|R2227.P2) ;;
  *) echo "rwg-report_reaudit_2227.sh: unknown scenario $only (want R2227.P1|R2227.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_spec_evidence.rs"
README="docs/evidence/rwg-report-reaudit/2026-12-25/README.md"
if wants R2227.P1; then
  missing=""
  for key in \
    RWG.1 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2227.P1 the 1 RWG-REPORT keys are literal @verify tags on the keybind_gap_spec_evidence tests"
  else
    bad "R2227.P1 RWG-REPORT literal tags missing:$missing"
  fi
fi
if wants R2227.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      rwg_1_t0_t1_t2_t11_receipts_and_duplicates_retired \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2227.P2 the executed PASS receipts for all 1 RWG-REPORT keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2227.P2 RWG-REPORT executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
