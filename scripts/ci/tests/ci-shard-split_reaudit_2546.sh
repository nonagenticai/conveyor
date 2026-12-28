#!/usr/bin/env bash
# Offline re-audit contract for conveyor#2546 (2026-12-25): the 3 CI-SHARD-SPLIT keys are literal @verify
# tags bound to executed passing tests.
#
# @verify=R2546.P1 the 3 CI-SHARD-SPLIT keys are literal @verify tags on the keybind_gap_ci tests
# @verify=R2546.P2 the executed PASS receipts for all 3 keys are recorded
#
# Offline: source tags and the recorded evidence README only; no network.
# Usage: bash scripts/ci/tests/ci-shard-split_reaudit_2546.sh [R2546.P1|R2546.P2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
only="${1:-}"
case "$only" in
  ""|R2546.P1|R2546.P2) ;;
  *) echo "ci-shard-split_reaudit_2546.sh: unknown scenario $only (want R2546.P1|R2546.P2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
ACT="crates/actions/tests/keybind_gap_ci.rs"
README="docs/evidence/ci-shard-split-reaudit/2026-12-25/README.md"
if wants R2546.P1; then
  missing=""
  for key in \
    CI-SHARD-SPLIT.1 \
    CI-SHARD-SPLIT.2 \
    CI-SHARD-SPLIT.3 \
  ; do
    grep -qF "@verify=$key" "$ACT" || missing="$missing $key"
  done
  if [ -z "$missing" ]; then
    ok "R2546.P1 the 3 CI-SHARD-SPLIT keys are literal @verify tags on the keybind_gap_ci tests"
  else
    bad "R2546.P1 CI-SHARD-SPLIT literal tags missing:$missing"
  fi
fi
if wants R2546.P2; then
  missing=""
  if [ -s "$README" ]; then
    for fn in \
      shard_splitter_emits_disjoint_non_empty_groups_per_shard \
      shard_job_builds_and_runs_exactly_its_planned_group \
      compile_once_shard_split_is_pinned_offline_with_mutation_controls \
    ; do
      grep -qF "$fn" "$README" || missing="$missing receipt:$fn"
    done
    grep -qF "run 51706624323" "$README" || missing="$missing run-id"
    grep -qF "b9b96f9849" "$README" || missing="$missing merge-sha"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R2546.P2 the executed PASS receipts for all 3 CI-SHARD-SPLIT keys are recorded with run 51706624323 at b9b96f9849"
  else
    bad "R2546.P2 CI-SHARD-SPLIT executed receipts missing:$missing"
  fi
fi
if [ "$fail" -ne 0 ]; then exit 1; fi
