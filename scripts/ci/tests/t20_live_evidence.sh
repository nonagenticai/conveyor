#!/usr/bin/env bash
# conveyor#1987 — the T20 live backing's committed receipt.
#
# The operator path cannot run in CI; this check asserts the receipt the live apply wrote, the
# same way `check-p0-live-evidence.sh` asserts P0's. The live acceptance itself was the run
# recorded under docs/evidence/asset-authoring/t20/.
#
# @verify=T20LIVE.1 — the apply wrote one receipt per write; the journal holds the
#                     supersede/update/approve sequence for both diagram rows.
# @verify=T20LIVE.2 — the journal names the two approved heads the read-back verified.
# @verify=T20LIVE.3 — the entry-repair run's receipts are committed beside the apply.
# @verify=T20LIVE.4 — the completeness fixture that makes the gate's refusal witnessed exists.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

root=docs/evidence/asset-authoring/t20
journal="$root/journal.jsonl"
fail=0
missing() { echo "FAIL: missing $1" >&2; fail=1; }
receipts() { ls "$1" 2>/dev/null | wc -l | tr -d ' '; }

[ -f "$journal" ] || missing "$journal"
for run in 20261209T192311Z 20261209T193601Z; do
  [ -d "$root/$run" ] || missing "$root/$run"
done

if [ -f "$journal" ]; then
  # T20LIVE.1 — the apply's lifecycle receipts.
  for action in architecture.artifacts_supersede architecture.artifacts_update \
                architecture.artifacts_approve; do
    grep -q "\"action\":\"$action\"" "$journal" \
      || { echo "FAIL: the journal has no $action receipt" >&2; fail=1; }
  done

  # T20LIVE.2 — the two approved heads, by id.
  for id in 01a25c4c-6bc8-726a-97b5-b61a04d6fee3 \
            01a25c4f-b1ca-7c89-9b89-19137b4afb59; do
    grep -q "$id" "$journal" \
      || { echo "FAIL: the journal does not name the approved head $id" >&2; fail=1; }
  done
fi

# T20LIVE.3 — the apply receipt set and the entry-repair run are both committed.
if [ -d "$root/20261209T192311Z" ] && [ "$(receipts "$root/20261209T192311Z")" -lt 50 ]; then
  echo "FAIL: the apply run carries fewer than 50 write receipts" >&2
  fail=1
fi
if [ -d "$root/20261209T193601Z" ] && [ "$(receipts "$root/20261209T193601Z")" -lt 10 ]; then
  echo "FAIL: the entry-repair run carries fewer than 10 write receipts" >&2
  fail=1
fi

# T20LIVE.4 — the harness self-test witnesses the completeness refusal.
grep -q 'COMPLETE.1 an outstanding row fails --coverage --complete' scripts/model-artefacts.py \
  || { echo "FAIL: the COMPLETE.1 fixture is absent from the harness self-test" >&2; fail=1; }

[ "$fail" -eq 0 ] || exit 1
echo "t20 live evidence: both approved heads named; supersede/update/approve receipts and the entry repair committed; COMPLETE.1 present (T20LIVE.1-4)"
