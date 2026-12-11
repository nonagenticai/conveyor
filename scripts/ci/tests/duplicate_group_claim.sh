#!/usr/bin/env bash
# @verify=RESB.2 — the duplicate-group claim is a live leg recorded with its command and blocker.
#
# The duplicate assessment group is retired by a live leg, not by this unit. This check asserts
# the leg is recorded in the register with its exact command, its group and its blocker.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

legs=docs/evidence/live-legs-2237.md
if [ ! -f "$legs" ]; then
  echo "duplicate_group_claim: $legs is missing" >&2
  exit 1
fi

grep -q -- '--claim duplicate-group' "$legs" \
  || { echo "duplicate_group_claim: the --claim duplicate-group command is not recorded" >&2; exit 1; }
grep -q '01a1f2ca-fdf6-7698-b685-e1e94dd454be' "$legs" \
  || { echo "duplicate_group_claim: the group id is not recorded" >&2; exit 1; }
grep -q '#18' "$legs" \
  || { echo "duplicate_group_claim: the #18 blocker is not recorded" >&2; exit 1; }

echo "duplicate_group_claim: OK"
