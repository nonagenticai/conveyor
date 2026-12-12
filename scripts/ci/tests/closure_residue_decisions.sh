#!/usr/bin/env bash
# @verify=RESB.3 — the pack-write decision is recorded.
#
# D-RES-1 (the design pack is read-only; the app screen remains the only write surface) must be
# recorded in the decisions directory, and ADR 0034 must carry all four D-RES decisions.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

grep -rq 'the design pack is read-only' docs/evidence/closure-residue-decisions.md \
  || { echo "closure_residue_decisions: the pack-write decision is not recorded" >&2; exit 1; }

adr=docs/evidence/closure-residue-decisions.md
if [ ! -f "$adr" ]; then
  echo "closure_residue_decisions: $adr is missing" >&2
  exit 1
fi
for key in D-RES-1 D-RES-2 D-RES-3 D-RES-4; do
  grep -q "### $key" "$adr" \
    || { echo "closure_residue_decisions: $adr does not carry $key" >&2; exit 1; }
done

echo "closure_residue_decisions: OK"
