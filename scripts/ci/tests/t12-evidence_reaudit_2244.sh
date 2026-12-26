#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2244 (2026-12-25): the 3 T12-EVIDENCE keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2244.P1 the 3 T12-EVIDENCE keys are literal @verify tags on the keybind_gap_spec_evidence tests
# @verify=R2244.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/t12-evidence_reaudit_2244.sh [R2244.P1|R2244.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2244.P1|R2244.P2) ;;
  *) echo "t12-evidence_reaudit_2244.sh: unknown scenario $only (want R2244.P1|R2244.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_spec_evidence.rs"
README="docs/evidence/t12-evidence-reaudit/2026-12-25/README.md"
if wants R2244.P1; then
  missing=""
  for key in \
    T12E.1 \
    T12E.2 \
    T12E.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2244.P1 the 3 T12-EVIDENCE keys are literal @verify tags on the keybind_gap_spec_evidence tests"
  else
    bad "R2244.P1 T12-EVIDENCE literal tags missing:$missing"
  fi
fi
if wants R2244.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      t12e_1_unsupported_baseline_withdrawn_post_recorded \
      t12e_2_sound_deltas_b8_b7_recorded \
      t12e_3_build_docs_index_pin_and_check \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2244.P2 the executed PASS receipts for all 3 T12-EVIDENCE keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2244.P2 T12-EVIDENCE executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
