#!/usr/bin/env bash
# The lane limit is the owner's number in the constant, both gates and the documents.
#   @verify=LANE100.1 the boundaries follow the constant
#   @verify=LANE100.2 the claim gate admits 99 lanes and refuses 100
#   @verify=LANE100.3 the branch guard enforces the same number
#   @verify=LANE100.4 no live document still says fifty
# Offline: no network, no gh.
# Usage: bash scripts/ci/tests/lane_limit.sh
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

wip=$(python3 scripts/ci/wip.py) || fail=1
board=$(python3 scripts/ci/board.py --self-test) || fail=1
guards=$(python3 .claude/hooks/tests/test-guards.py) || fail=1

check LANE100.1 "$wip" "ok: 99 lanes -> below the cap" "ok: 100 lanes -> at the cap" \
  "ok: 101 lanes -> over the cap"
check LANE100.2 "$board" "ok: wip — 99 lanes -> claim allowed" \
  "ok: wip — 100 lanes -> refused, the cap named" \
  "ok: wip — 100 lanes + override -> allowed"
check LANE100.3 "$guards" "PASS cap-fallback-matches               fallback=100 gate=100" \
  "PASS lane-99-switch-allow" "PASS lane-100-switch-deny" "PASS lane-100-override-allow"
check LANE100.4 "$guards" "PASS cap-documents-match                stale=none"
[ "$fail" -eq 0 ]
