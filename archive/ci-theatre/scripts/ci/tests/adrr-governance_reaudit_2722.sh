#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2722 (2026-12-25): the 2 ADRR-GOVERNANCE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2722.P1 the 2 ADRR-GOVERNANCE keys are literal @verify tags on the keybind_gap_governance_claims tests
# @verify=R2722.P2 the executed PASS receipts for all 2 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/adrr-governance_reaudit_2722.sh [R2722.P1|R2722.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2722.P1|R2722.P2) ;;
  *) echo "adrr-governance_reaudit_2722.sh: unknown scenario $only (want R2722.P1|R2722.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_governance_claims.rs"
README="docs/evidence/adrr-governance-reaudit/2026-12-25/README.md"
if wants R2722.P1; then
  missing=""
  for key in \
    ADRR.1 \
    ADRR.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2722.P1 the 2 ADRR-GOVERNANCE keys are literal @verify tags on the keybind_gap_governance_claims tests"
  else
    bad "R2722.P1 ADRR-GOVERNANCE literal tags missing:$missing"
  fi
fi
if wants R2722.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      adrr_1_spec_d80_d86_rows_approved_and_check_ok \
      adrr_2_conformance_audit_no_adr_rows_complete_gap \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2722.P2 the executed PASS receipts for all 2 ADRR-GOVERNANCE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2722.P2 ADRR-GOVERNANCE executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
