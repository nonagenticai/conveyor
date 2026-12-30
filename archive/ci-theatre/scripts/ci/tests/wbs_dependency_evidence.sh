#!/usr/bin/env bash
# @verify=WBS.1 @verify=WBS.2 — the four projects carry an acceptance-carrying work package, the
# programme's dependency edges are typed, and the fresh register no longer carries the five keys.
#
# The live writes and the snapshots are operator-only; CI asserts the committed receipt and
# measurement files, which carry the action row ids, both register counts and the graph counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M="docs/evidence/rework/wbs/2026-12-13-wbs.measure.json"
R="docs/evidence/rework/wbs/2026-12-13-packages.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -f "$R" ] && pass "receipt present" || bad "receipt missing"
grep -q '^## Writes' "$R" && pass "receipt carries the write table" || bad "receipt lacks the writes"
grep -q '^## Measurement' "$R" && pass "receipt carries the measurement" || bad "receipt lacks the measurement"
grep -q '^## Instruments that did not count' "$R" && pass "receipt states the instruments that did not count" \
  || bad "receipt hides the instrument limits"

python3 -I - "$M" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


five = [
    "wbs_absent:CODING-DRILL",
    "wbs_absent:M0",
    "wbs_absent:T20",
    "wbs_absent:WEBSITE-PROSPECTS",
    "dependency_untyped:programme",
]
nodes = m["live_writes"]["wbs_nodes"]
show(m["schema"] == "conveyor-wbs-evidence/v1", "the measure names its schema")
show(sorted(p["project"] for p in nodes) == ["CODING-DRILL", "M0", "T20", "WEBSITE-PROSPECTS"],
     "WBS.1 one work_package node per project")
show(all(p["kind"] == "work_package" and p.get("card_id") and p.get("id") for p in nodes),
     "WBS.1 every node is a work_package with its card and row id")
show(sorted(m["packages"]["open_before"]) == sorted(five), "WBS.1/2 the five keys are the measured pre-set")
show(sorted(m["packages"]["cleared"]) == sorted(five), "WBS.1/2 the five keys are the cleared set")
show(m["snapshots"]["baseline"]["register_packages"] == 40, "the baseline register carries 40 packages")
show(m["post_state"]["register_packages"] == 35, "the post register carries 35 packages (40 - 5)")
show(m["post_state"]["audit_register_packages"] == 35
     and m["post_state"]["audit_register_key_set_identical"] is True,
     "the audit's own register rebuild agrees with the derived register")
edge = m["live_writes"]["dependency_edge"]
show(edge["depends_on"] == [{"to": "M0", "kind": "needs"}], "WBS.2 the M2 edge names its typed relation")
show(m["post_state"]["dependencies"]["post"]["untyped_edges"] == 0,
     "WBS.2 no dependency edge is untyped after the write")
show(m["post_state"]["dependencies"]["post"]["needs"]
     == m["post_state"]["dependencies"]["pre"]["needs"] + 1,
     "WBS.2 the edge is typed, not deleted")
show(m["second_pass"]["byte_identical"] is True and m["second_pass"]["register_packages"] == 35,
     "the second derivation is byte-identical at 35 packages")
show(len(m["live_writes"]["specs"]) == 4 and all(s["scenarios"] >= 1 for s in m["live_writes"]["specs"]),
     "WBS.1 every linked card carries its work-package spec")
show(m["post_state"]["wbs_nodes"] == 115 and m["post_state"]["cards_with_spec"] == 8,
     "the post snapshot carries the new nodes and specs")
sys.exit(0 if ok else 1)
PY

exit "$fail"
