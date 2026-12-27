#!/usr/bin/env bash
# Offline re-audit contract for conveyor#3050 (2026-12-25): the 3 COD-DUP5 keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R3050.P1 the 3 COD-DUP5 keys are literal @verify tags on the keybind_gap_coding_toolkit tests
# @verify=R3050.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/cod-dup5_reaudit_3050.sh [R3050.P1|R3050.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R3050.P1|R3050.P2) ;;
  *) echo "cod-dup5_reaudit_3050.sh: unknown scenario $only (want R3050.P1|R3050.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_coding_toolkit.rs"
README="docs/evidence/cod-dup5-reaudit/2026-12-25/README.md"
if wants R3050.P1; then
  missing=""
  for key in \
    COD-DUP5-DIGEST \
    COD-DUP5-PROBE \
    COD-DUP5-PUBLISH \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R3050.P1 the 3 COD-DUP5 keys are literal @verify tags on the keybind_gap_coding_toolkit tests"
  else
    bad "R3050.P1 COD-DUP5 literal tags missing:$missing"
  fi
fi
if wants R3050.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      cod_dup5_digest_pins_agree_with_the_spec_and_test_files \
      cod_dup5_probe_asserts_the_duplication_capability_and_presence_harness_runs \
      cod_dup5_publish_surface_carries_artifact_tool_and_duplication_type \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R3050.P2 the executed PASS receipts for all 3 COD-DUP5 keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R3050.P2 COD-DUP5 executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
