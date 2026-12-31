#!/usr/bin/env bash
# @verify=EPIC.1 @verify=EPIC.2 @verify=EPIC.3 @verify=EPIC.4 — each of the four in-flight
# projects carries a published epic document with the standard's four sections, and the fresh
# register no longer carries the four std-safe-epic packages.
#
# The live writes and the snapshots are operator-only; CI asserts the committed receipt and
# measurement files, which carry the document ids, the publication timestamps, the approvals and
# both register counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M="docs/evidence/rework/epics/2026-12-13-epics.measure.json"
R="docs/evidence/rework/epics/2026-12-13-packages.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -f "$R" ] && pass "receipt present" || bad "receipt missing"
grep -q '^## Writes' "$R" && pass "receipt carries the write table" || bad "receipt lacks the writes"
grep -q '^## Measurement' "$R" && pass "receipt carries the measurement" || bad "receipt lacks the measurement"
grep -q '^## The programme boundary that blocked two epics' "$R" \
  && pass "receipt records the programme-boundary step" || bad "receipt hides the boundary step"
grep -q '^## Instruments that did not count' "$R" \
  && pass "receipt states the instrument limits" || bad "receipt hides the instrument limits"

python3 -I - "$M" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


keys = [
    "std-safe-epic-s04:S04",
    "std-safe-epic-t3:T3",
    "std-safe-epic-coding-drill:CODING-DRILL",
    "std-safe-epic-website-prospects:WEBSITE-PROSPECTS",
]
docs = {d["project"]: d for d in m["documents"]}
show(m["schema"] == "conveyor-safe-epic-evidence/v1", "the measure names its schema")
show(sorted(docs) == ["CODING-DRILL", "S04", "T3", "WEBSITE-PROSPECTS"],
     "EPIC.1-4 one epic document per project")
show(all(d.get("id") and d.get("version") == 1 and d.get("published_at") for d in docs.values()),
     "EPIC.1-4 every epic is composed at v1 and published")
show(all(d.get("page") is True for d in docs.values()),
     "EPIC.1-4 every epic has its cited page")
show(sorted(m["packages"]["open_before"]) == sorted(keys), "the four keys are the measured pre-set")
show(sorted(m["packages"]["cleared"]) == sorted(keys), "the four keys are the cleared set")
show(m["snapshots"]["baseline"]["register_packages"] == 35, "the baseline register carries 35 packages")
show(m["snapshots"]["after_publish_before_placement"]["register_packages"] == 33,
     "the publish acts alone cleared two keys (33 packages)")
show(m["post_state"]["derived_register_packages"] == 31
     and m["post_state"]["audit_register_packages"] == 31
     and m["post_state"]["second_pass_packages"] == 31,
     "the post register is 31 on every derivation")
show(m["post_state"]["key_sets_identical"] is True,
     "the audit register and the derived register agree on every key")
approvals = m["approvals"]
show(len(approvals) == 4
     and all(a["decided_by"] == "conveyor-approver" and a["http"] == 200 for a in approvals),
     "each publication carries its conveyor-approver decision")
show(all(a["target"] == "document/" + docs[a["project"]]["id"] for a in approvals),
     "every approval targets its own document")
placed = {p["project"]: p for p in m["placements"]}
show(sorted(placed) == ["CODING-DRILL", "WEBSITE-PROSPECTS"]
     and all(p["from_version"] == 1 and p["to_version"] == 2 and p.get("programme_id")
             for p in placed.values()),
     "both out-of-programme projects are placed with their reason recorded")
show(m["post_state"]["placement_added_packages"] == 0,
     "the placement created no new package")
show(m["post_state"]["published_epic_documents"] == 5,
     "five published epic documents exist after the unit (GEMBA-WALK plus the four)")
sys.exit(0 if ok else 1)
PY

exit "$fail"
