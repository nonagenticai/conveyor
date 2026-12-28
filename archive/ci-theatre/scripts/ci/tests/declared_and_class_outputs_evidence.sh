#!/usr/bin/env bash
# @verify=OUT.1 @verify=OUT.2 — every declared category and every class category of the six
# projects is published or recorded as a determination, and the fresh register carries none of
# the nine packages.
#
# The publications and the gate decisions are operator acts; CI asserts the committed ledger,
# measure and receipt, and runs the determination unit test itself.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M="docs/evidence/rework/outputs/2026-12-13-outputs.measure.json"
L="docs/evidence/rework/outputs/2026-12-13-ledger.txt"
R="docs/evidence/rework/outputs/2026-12-13-packages.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -f "$L" ] && pass "publication ledger present" || bad "ledger missing"
[ -f "$R" ] && pass "receipt present" || bad "receipt missing"
grep -q '^## Publications' "$R" && pass "receipt carries the publications" || bad "receipt lacks them"
grep -q '^## The determination surface (code)' "$R" && pass "receipt carries the code semantics" \
  || bad "receipt lacks the code semantics"
grep -q '^## Instruments that did not count' "$R" && pass "receipt states the limits" \
  || bad "receipt hides the limits"

python3 -I - "$M" "$L" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ledger = [line.split() for line in open(sys.argv[2], encoding="utf-8") if line.strip()]
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


show(m["schema"] == "conveyor-output-publication-evidence/v1", "the measure names its schema")
pubs = m["publications"]["rows"]
show(len(pubs) == 63 and len(ledger) == 63, "63 publications, one ledger row each")
show(all(p["document_id"] and p["published_at"] for p in pubs), "every publication names its id and timestamp")
by = m["publications"]["by_project"]
show(by == {"BLOG-PROGRAMME": 17, "T20": 16, "M0": 15, "M2": 15}, "the four projects carry their class sets")
keys = [
    "unpublished_declared_output:M0", "unpublished_declared_output:T20", "unpublished_declared_output:M2",
    "project_class_outputs:BLOG-PROGRAMME", "project_class_outputs:CODING-DRILL", "project_class_outputs:M0",
    "project_class_outputs:M2", "project_class_outputs:T20", "project_class_outputs:WEBSITE-PROSPECTS",
]
show(sorted(m["packages"]["open_before"]) == sorted(keys), "OUT.1/OUT.2 the nine keys are the measured pre-set")
show(sorted(m["packages"]["cleared"]) == sorted(keys), "OUT.1/OUT.2 the nine keys are the cleared set")
det = {d["project"]: d for d in m["determinations"]}
show(sorted(det) == ["BLOG-PROGRAMME", "CODING-DRILL", "WEBSITE-PROSPECTS"]
     and all(d["output_class"] == "none" and d["reason"] for d in det.values()),
     "each determination records the value and its reason")
show(det["BLOG-PROGRAMME"].get("track") == "v2", "BLOG's true track is recorded beside its determination")
code = m["code"]
show(len(code["files"]) == 3 and "none" in code["semantics"], "the code semantics are recorded")
show(m["snapshots"]["baseline"]["register_packages"] == 19, "the baseline register carries 19 packages")
show(m["snapshots"]["after_m0_t20_m2"]["register_packages"] == 13, "the 46 publications cleared six keys (13)")
show(m["snapshots"]["after_determinations"]["register_packages"] == 21,
     "BLOG's instanced class is recorded, not hidden (21)")
show(m["post_state"]["derived_register_packages"] == 10
     and m["post_state"]["audit_register_packages"] == 10
     and m["post_state"]["second_pass_packages"] == 10
     and m["post_state"]["key_sets_identical"] is True,
     "the post register is 10 on every derivation")
show("project_baselines" in m["acceptance_notes"]["five_blog_artefact_packages"],
     "the five record-row artefact packages are explained")
sys.exit(0 if ok else 1)
PY

[ -f scripts/ci/tests/test_output_class_determination.py ] \
  && pass "the determination unit test is committed" || bad "the determination unit test is missing"
python3 -I scripts/ci/tests/test_output_class_determination.py >/dev/null && pass "the unit test passes" \
  || bad "the unit test fails"

exit "$fail"
