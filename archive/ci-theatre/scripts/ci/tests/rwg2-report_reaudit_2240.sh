#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2240 (2026-12-25): the 3 RWG2-REPORT keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2240.P1 the 3 RWG2-REPORT keys are literal @verify tags on the keybind_gap_spec_evidence tests
# @verify=R2240.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/rwg2-report_reaudit_2240.sh [R2240.P1|R2240.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2240.P1|R2240.P2) ;;
  *) echo "rwg2-report_reaudit_2240.sh: unknown scenario $only (want R2240.P1|R2240.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_spec_evidence.rs"
README="docs/evidence/rwg2-report-reaudit/2026-12-25/README.md"
if wants R2240.P1; then
  missing=""
  for key in \
    RWG2.1 \
    RWG2.2 \
    RWG2.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2240.P1 the 3 RWG2-REPORT keys are literal @verify tags on the keybind_gap_spec_evidence tests"
  else
    bad "R2240.P1 RWG2-REPORT literal tags missing:$missing"
  fi
fi
if wants R2240.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      rwg2_1_eighteen_artifact_instance_packages_closed \
      rwg2_2_benefit_baseline_carries_evidence \
      rwg2_3_four_receipts_measured_honestly \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2240.P2 the executed PASS receipts for all 3 RWG2-REPORT keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2240.P2 RWG2-REPORT executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
