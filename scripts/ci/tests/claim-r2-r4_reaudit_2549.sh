#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2549 (2026-12-25): the 2 CLAIM-R2-R4 keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2549.P1 the 2 CLAIM-R2-R4 keys are literal @verify tags on the keybind_gap_governance_claims tests
# @verify=R2549.P2 the executed PASS receipts for all 2 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/claim-r2-r4_reaudit_2549.sh [R2549.P1|R2549.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2549.P1|R2549.P2) ;;
  *) echo "claim-r2-r4_reaudit_2549.sh: unknown scenario $only (want R2549.P1|R2549.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_governance_claims.rs"
README="docs/evidence/claim-r2-r4-reaudit/2026-12-25/README.md"
if wants R2549.P1; then
  missing=""
  for key in \
    CLM.R2 \
    CLM.R4 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2549.P1 the 2 CLAIM-R2-R4 keys are literal @verify tags on the keybind_gap_governance_claims tests"
  else
    bad "R2549.P1 CLAIM-R2-R4 literal tags missing:$missing"
  fi
fi
if wants R2549.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      clm_r2_non_proven_action_rows_name_owner_and_check_exact \
      clm_r4_probed_screens_cite_shipped_probe_file \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2549.P2 the executed PASS receipts for all 2 CLAIM-R2-R4 keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2549.P2 CLAIM-R2-R4 executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
