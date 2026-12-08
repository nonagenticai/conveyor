#!/usr/bin/env bash
# Fixture matrix for scripts/build-walk-coverage.py, plus its command-line contract.
# No server, database, network or clock: the census is the frozen comparator.
#
# The two instrument scenarios of conveyor#1457 bind here (the acceptance commands are the
# instrument's own --check and --gate=P6 runs):
#   @verify=walk-parity.4 — every app-only action carries a disposition
#   @verify=walk-parity.5 — the committed exemptions and census carry the new affordances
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

# 3. The frozen census reproduces the measured set: 63 routes, 742 attributes + 42 manual = 784.
#    Re-frozen for #1804's storyboard board: eight `storyboards.*`/`vo_lines.set` actions and
#    the two console routes (`/storyboards`, `/storyboards/:id`, recorded absent in the walk),
#    merged with main's #1444 ops actions.
#    Re-frozen on the merged main for #1136's eight seat-authority actions (the prior freeze
#    covered #1141's four raci.* actions), for #1243's architecture.artifacts_retire, for
#    #1213's architecture.waivers_list, for #1169's ten collaboration-layer actions, for
#    #1257's four portfolios.* actions, for #1194's benefits.accountable_seat, for #1258's
#    two andon.state|andon.history reads, for #1259's presence.list and runs.nudge, for
#    #1317's workers.leases, for #1308's coach.list and lessons.list|get reads, for #1388's
#    incidents.list, runbooks.mark and runbooks.list, for T20's three organisation routes
#    (#1182, which add no action), for #1420's six `dev.*` composition actions, for
#    #1466's console recipes route (the sixtieth route, no new action), for #1452's
#    actions.available, for #1606's capability_agents.usage, and for #1590–#1594's fifteen
#    MSP/TOGAF actions, and for #1595's SAFe 6.0 conformance (P2-P9: 48 actions across
#    levels, work items, PI commitments, portfolio governance, predictability and the
#    runway) and P8's gate_kinds.list, and for #1682's five manual media_discovery.*
#    actions, and for #1702's /documents route (the sixty-first route; the document family was already censused); --freeze is the instrument's
#    own maintenance path, and the drift check fails P6 until the census and the code agree.
if printf '%s' "$a" | python3 -c '
import json, sys
d = json.load(sys.stdin)
c = d["counts"]
assert c["routes"] == 63, c
assert c["actions"] == 784, c
assert c["attrs"] == 742, c
assert c["manual"] == 42, c
assert len(d["routes"]) == 63, len(d["routes"])
assert len(d["actions"]) == 784, len(d["actions"])
'; then
  ok "counts are 63 routes / 784 actions (742 attrs + 42 manual)"
else
  bad "counts are not 63 / 784 (742 + 42)"
fi

# 4. The committed record passes claims integrity. At W0 every row is absent by design;
#    --gate=P6 is the strict completeness gate and is exercised by the self-test.
if $B --check >/dev/null 2>&1; then
  ok "--check exits 0 (claims integrity)"
else
  bad "--check exited non-zero"
fi

# 5. The publish guard: a record is publishable only when every route registered in the router
#    (total minus absent) is verified. `routes_registered` in the record counts unverified
#    routes, so 0/59 must be refused even though routes_registered is 59.
guard=$(mktemp -d)
trap 'rm -rf "$guard"' EXIT
mk() {
  python3 - "$guard/$1" "$2" "$3" "$4" <<'PY'
import json, sys
path, total, absent, verified = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
json.dump(
    {
        "summary": {
            "routes_total": total,
            "routes_absent": absent,
            "routes_verified": verified,
            "routes_registered": total - absent - verified,
        }
    },
    open(path, "w"),
)
PY
}
mk zero.json 59 0 0
mk full.json 59 0 59
mk absent.json 59 2 57
if python3 scripts/ci/require-walk-verified.py "$guard/zero.json" >/dev/null 2>&1; then
  bad "the guard accepted the report-less record (0/59)"
else
  ok "the guard refuses the report-less record"
fi
if python3 scripts/ci/require-walk-verified.py "$guard/full.json" >/dev/null 2>&1; then
  ok "the guard accepts a 59/59 record"
else
  bad "the guard refused the verified record"
fi
if python3 scripts/ci/require-walk-verified.py "$guard/absent.json" >/dev/null 2>&1; then
  ok "the guard accepts 57/57 with 2 absent routes"
else
  bad "the guard refused a complete record with absent routes"
fi

exit "$fail"
