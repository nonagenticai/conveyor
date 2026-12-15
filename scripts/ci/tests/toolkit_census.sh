#!/usr/bin/env bash
# conveyor#2092 P4.3 (TOOL.20) — the catalogue-divergence binding.
#
# The 2026-11-26 catalogue names six toolkits; the live re-measure proves four. The census must
# report the divergence and give each missing toolkit a disposition. The self-test proves the
# checker refuses an undispositioned or empty-reason row.
#
# Run: bash scripts/ci/tests/toolkit_census.sh
#
# @verify=TOOL.20
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I scripts/ci/tools/toolkit_census.py --self-test

report="$(python3 -I scripts/ci/tools/toolkit_census.py --compare 2026-11-26)"
printf '%s\n' "$report"

for needle in \
  "catalogue=6" \
  "live=4" \
  "missing=2" \
  "retrieval: draft_by_design" \
  "scientific: pending_live_proof"
do
  if ! grep -Fq "$needle" <<<"$report"; then
    echo "toolkit_census: report missing '$needle'" >&2
    exit 1
  fi
done

echo "OK: TOOL.20 records the six-vs-four divergence and both dispositions"
