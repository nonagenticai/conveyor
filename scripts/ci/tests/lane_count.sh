#!/usr/bin/env bash
# The lane count finishes inside the branch guard's timeout, and a count that fails is visible.
#   @verify=LANECNT.1 closed lanes are looked up in one query per batch
#   @verify=LANECNT.2 only a lane that is positively closed leaves the count
#   @verify=LANECNT.3 an unreadable count admits the lane and says so with the cause
# Offline: no network, no gh. The live wall time is measured by hand (`board.py --lane-count`).
# Usage: bash scripts/ci/tests/lane_count.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
# check <id> <output> <needle>...: every needle is a line the instrument prints on success.
check() {
  local id="$1" out="$2" needle
  shift 2
  for needle in "$@"; do
    if ! grep -qF -- "$needle" <<<"$out"; then
      echo "FAIL: $id: missing: $needle"
      fail=1
      return
    fi
  done
  echo "ok: $id"
}

board=$(python3 scripts/ci/board.py --self-test) || fail=1
guards=$(python3 .claude/hooks/tests/test-guards.py) || fail=1

check LANECNT.1 "$board" \
  "ok: wip — one query answers five lanes and skips the known-open one" \
  "ok: wip — a batch and one more lane cost two queries" \
  "ok: wip — no lane costs no query"
check LANECNT.2 "$board" \
  "ok: wip — closed and merged are residue; open and unknown stay lanes" \
  "ok: wip — an answer without data is an error, never a count"
check LANECNT.3 "$guards" "PASS lane-count-timeout-visible" "PASS lane-count-unknown-allow" \
  "PASS lane-count-junk-allow"
[ "$fail" -eq 0 ]
