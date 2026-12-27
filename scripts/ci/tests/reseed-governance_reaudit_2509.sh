#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2509 (2026-12-25): the 2 RESEED-GOVERNANCE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2509.P1 the 2 RESEED-GOVERNANCE keys are literal @verify tags on the keybind_gap_governance_claims tests
# @verify=R2509.P2 the executed PASS receipts for all 2 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/reseed-governance_reaudit_2509.sh [R2509.P1|R2509.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2509.P1|R2509.P2) ;;
  *) echo "reseed-governance_reaudit_2509.sh: unknown scenario $only (want R2509.P1|R2509.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_governance_claims.rs"
README="docs/evidence/reseed-governance-reaudit/2026-12-25/README.md"
if wants R2509.P1; then
  missing=""
  for key in \
    RESEED.1 \
    RESEED.2 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2509.P1 the 2 RESEED-GOVERNANCE keys are literal @verify tags on the keybind_gap_governance_claims tests"
  else
    bad "R2509.P1 RESEED-GOVERNANCE literal tags missing:$missing"
  fi
fi
if wants R2509.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      reseed_1_closed_reviews_contribute_no_item_and_check_passes \
      reseed_2_restaged_review_reuses_carriers_and_refuses_change \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2509.P2 the executed PASS receipts for all 2 RESEED-GOVERNANCE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2509.P2 RESEED-GOVERNANCE executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
