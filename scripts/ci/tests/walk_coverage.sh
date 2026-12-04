#!/usr/bin/env bash
# Fixture matrix for scripts/build-walk-coverage.py, plus its command-line contract.
# No server, database, network or clock: the census is the frozen comparator.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

B="python3 scripts/build-walk-coverage.py"
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# 1. The rule matrix. The four failure modes (a claim without a registry row, an action claim
#    without the action sheet, a claimed spec that is missing, an expired exemption) live here;
#    a regression is a FAIL line and a non-zero exit.
if out=$($B --self-test 2>&1); then
  ok "self-test exits 0"
else
  bad "self-test exited non-zero"
  printf '%s\n' "$out"
fi
case "$out" in
  *"0 failing"*) ok "self-test reports 0 failing" ;;
  *) bad "self-test reported failures" ;;
esac
case "$out" in
  *FAIL:*) bad "self-test printed a FAIL line" ;;
  *) ok "self-test printed no FAIL line" ;;
esac

# 2. Determinism: two runs, byte-identical. A difference means the instrument depends on
#    wall time or iteration order.
if a=$($B --print 2>&1) && b=$($B --print 2>&1) && [ "$a" = "$b" ]; then
  ok "output is deterministic"
else
  bad "output is not deterministic"
fi

# 3. The frozen census reproduces the measured set: 59 routes, 658 attributes + 28 manual = 686.
#    Re-frozen on the merged main for #1136's eight seat-authority actions (the prior freeze
#    covered #1141's four raci.* actions), for #1243's architecture.artifacts_retire, for
#    #1213's architecture.waivers_list, for #1169's ten collaboration-layer actions, for
#    #1257's four portfolios.* actions, for #1194's benefits.accountable_seat, for #1258's
#    two andon.state|andon.history reads, for #1259's presence.list and runs.nudge, for
#    #1317's workers.leases, for #1308's coach.list and lessons.list|get reads, for #1388's
#    incidents.list, runbooks.mark and runbooks.list, and for T20's three organisation routes
#    (#1182, which add no action); --freeze is the instrument's own maintenance path, and the
#    drift check fails P6 until the census and the code agree.
if printf '%s' "$a" | python3 -c '
import json, sys
d = json.load(sys.stdin)
c = d["counts"]
assert c["routes"] == 59, c
assert c["actions"] == 686, c
assert c["attrs"] == 658, c
assert c["manual"] == 28, c
assert len(d["routes"]) == 59, len(d["routes"])
assert len(d["actions"]) == 686, len(d["actions"])
'; then
  ok "counts are 59 routes / 686 actions (658 attrs + 28 manual)"
else
  bad "counts are not 59 / 686 (658 + 28)"
fi

# 4. The committed record passes claims integrity. At W0 every row is absent by design;
#    --gate=P6 is the strict completeness gate and is exercised by the self-test.
if $B --check >/dev/null 2>&1; then
  ok "--check exits 0 (claims integrity)"
else
  bad "--check exited non-zero"
fi

exit "$fail"
