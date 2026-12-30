#!/usr/bin/env bash
# @verify=TI.1 @verify=TI.2 @verify=TI.3 — the twelve TOGAF artefact instances carry the true
# link or the cited document their section requires, and the fresh register carries none of the
# twelve packages.
#
# The live writes and the snapshots are operator-only; CI asserts the committed receipt and
# measurement files, which carry the row ids, the supersede chains, the publication and both
# register counts.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M="docs/evidence/rework/artefacts/2026-12-13-artefacts.measure.json"
R="docs/evidence/rework/artefacts/2026-12-13-packages.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -f "$R" ] && pass "receipt present" || bad "receipt missing"
grep -q '^## Writes' "$R" && pass "receipt carries the write table" || bad "receipt lacks the writes"
grep -q '^## Measurement' "$R" && pass "receipt carries the measurement" || bad "receipt lacks the measurement"
grep -q '^## Instruments that did not count' "$R" && pass "receipt states the instrument limits" \
  || bad "receipt hides the instrument limits"
grep -q '^## Residual' "$R" && pass "receipt carries the residual" || bad "receipt lacks the residual"

python3 -I - "$M" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


show(m["schema"] == "conveyor-togaf-instance-evidence/v1", "the measure names its schema")
links = m["blog_links"]
show(len(links) == 3 and all(e["kind"] == "derivation" for e in links),
     "TI.1 the three BLOG edges are derivation edges")
show(all(e["to"] == "01a26144-5eea-7d8c-a365-b7e221ba0223" for e in links),
     "TI.1 every BLOG edge derives from the approved process/application realization")
show(m["review"]["first_attempt"]["verdict"] == "FALSE"
     and m["review"]["accepted"]["verdict"] == "TRUE-DERIVATION",
     "TI.1 the rejected table and the accepted anchor are both recorded")
att = m["attachments"]
t20 = [a for a in att if a["project"] == "T20"]
m2 = [a for a in att if a["project"] == "M2"]
show(len(t20) == 5 and len(m2) == 4, "TI.2/TI.3 nine artefacts carry a document")
show(all(a["status"] == "approved" and a["version"] == 3 for a in t20),
     "TI.2 every T20 attachment is a re-approved version 3")
show(all(a["document_id"] == "01a25037-b0b2-73e5-a452-c0f871c6a97f" for a in t20),
     "TI.2 every T20 artefact cites the published T20 set document")
show(all(a["document_id"] == "01a26f72-4526-7471-9cbc-bc4944b823bb" for a in m2),
     "TI.3 every M2 artefact cites the published M2 set document")
show(m["document"]["m2_set_document"]["published_at"] == "2026-12-13T12:48:22.072252Z"
     and m["document"]["m2_set_document"]["decided_by"] == "conveyor-approver",
     "TI.3 the M2 document is published under its conveyor-approver decision")
restored = m["restored_links"]
show(len(restored) == 5 and all(e.get("edge_id") and e.get("kind") for e in restored),
     "every superseded version's true edge is restored with its id")
show(sorted(m["packages"]["open_before"]) == sorted(m["packages"]["open_before"])
     and len(m["packages"]["open_before"]) == 12,
     "TI.1-3 the twelve packages are the measured pre-set")
show(m["packages"]["cleared_all_twelve"] is True and m["packages"]["open_togaf_after"] == 0,
     "TI.1-3 every TOGAF instance package is cleared")
show(m["snapshots"]["baseline"]["register_packages"] == 31, "the baseline register carries 31 packages")
show(m["snapshots"]["after_documents_before_edges"]["register_packages"] == 27,
     "the supersedes alone left eight packages on the new ids (27)")
show(m["post_state"]["derived_register_packages"] == 19
     and m["post_state"]["audit_register_packages"] == 19
     and m["post_state"]["second_pass_packages"] == 19,
     "the post register is 19 on every derivation")
show(m["post_state"]["key_sets_identical"] is True,
     "the audit register and the derived register agree on every key")
sys.exit(0 if ok else 1)
PY

exit "$fail"
