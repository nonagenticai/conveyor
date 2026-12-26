#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2214 (2026-12-25): the 1 EXEMPTION-FIXTURES keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2214.P1 the 1 EXEMPTION-FIXTURES keys are literal @verify tags on the keybind_gap_governance_claims tests
# @verify=R2214.P2 the executed PASS receipts for all 1 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/exemption-fixtures_reaudit_2214.sh [R2214.P1|R2214.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2214.P1|R2214.P2) ;;
  *) echo "exemption-fixtures_reaudit_2214.sh: unknown scenario $only (want R2214.P1|R2214.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_governance_claims.rs"
README="docs/evidence/exemption-fixtures-reaudit/2026-12-25/README.md"
if wants R2214.P1; then
  missing=""
  for key in \
    EXEMPTDATE.1 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2214.P1 the 1 EXEMPTION-FIXTURES keys are literal @verify tags on the keybind_gap_governance_claims tests"
  else
    bad "R2214.P1 EXEMPTION-FIXTURES literal tags missing:$missing"
  fi
fi
if wants R2214.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      exemptdate_1_exemption_self_test_is_date_independent \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2214.P2 the executed PASS receipts for all 1 EXEMPTION-FIXTURES keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2214.P2 EXEMPTION-FIXTURES executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
