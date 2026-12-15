#!/usr/bin/env bash
# acceptance_record_live.sh — the P0 acceptance-record regeneration is a recorded LIVE leg.
#
# @verify=RESB.8 — the regeneration command and its blocker are recorded in the #2237 live
# register; the record is never claimed as regenerated at this baseline.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

REG="docs/evidence/live-legs-2237.md"
[ -f "$REG" ] || { echo "acceptance_record_live: missing $REG" >&2; exit 1; }

grep -Fq 'P0 acceptance record regeneration' "$REG" \
  || { echo "acceptance_record_live: the register does not name the P0 acceptance-record leg" >&2; exit 1; }
grep -Fq 'verify-project.py --project P0' "$REG" \
  || { echo "acceptance_record_live: the register does not name the regeneration command" >&2; exit 1; }
grep -Fq 'live record' "$REG" \
  || { echo "acceptance_record_live: the register does not name the live-record prerequisite" >&2; exit 1; }
grep -Fq '#18' "$REG" \
  || { echo "acceptance_record_live: the register does not name the deployment blocker" >&2; exit 1; }

echo "acceptance_record_live: OK"
