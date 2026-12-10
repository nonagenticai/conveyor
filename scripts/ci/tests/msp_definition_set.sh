#!/usr/bin/env bash
# conveyor#1481 — the typed MSP definition set, bound to executed checks.
# conveyor#1977 — the twenty-kind union, witnessed across two live applies.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=U3.1  twenty approved typed rows cover P0 across two applies (the seeder's fixture: 20 creates;
#                 15 live on 2026-12-04, 5 on 2026-12-09)
#   @verify=U3.2  refined_vision's determination is recorded (the P0 plan item and the manifest)
#   @verify=U3.3  the five programme narrative rows are archived through decisions.transition
#                 (the 2026-12-04 apply; the 2026-12-09 apply writes no transition)
#   @verify=U3.4  the two GEMBA-WALK rows are never touched (the refusal set, absent from both applies' receipts)
#   @verify=U3.5  each apply is receipted and a second run writes nothing (idempotency)
#
# The test reads the committed receipts and the seeder's own fixtures; the live measurement
# (`msp_assets_typed` 0 on the published pack) is recorded on the issue after the publish.
# Two applies make the union: 50 receipts on 2026-12-04 (15 composes, 15 submits, 15 approvals,
# 5 archives) plus 15 on 2026-12-09 (5 composes, 5 submits, 5 approvals) — 65 receipts, 20 kinds.
#
# Usage: bash scripts/ci/tests/msp_definition_set.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

stamp="20261204T144001Z"
new_stamp="20261209T190634Z"

# U3.1 + U3.5 — the seeder's fixture: 20 creates, 5 archives, a second run writes nothing.
"$py" -I scripts/seed-msp-assets.py --self-test >/dev/null

# U3.2 — the determination is recorded in both the plan and the manifest.
grep -q "15\. \*\*Refined vision\*\*" docs/plans/P0-programme-definition.md
grep -q "SPEC_V2 §8.3 requires refined_vision" scripts/seed-msp-assets.py

# U3.1/U3.3/U3.4/U3.5 — the committed receipts carry exactly this unit's writes.
"$py" -I - "$stamp" <<'PY'
import json
import sys
from pathlib import Path

stamp = sys.argv[1]
journal = Path("docs/evidence/asset-authoring/p0/journal.jsonl")
rows = [
    json.loads(line)
    for line in journal.read_text(encoding="utf-8").splitlines()
    if line.strip()
]
run = [row for row in rows if stamp in row.get("evidence", "")]
assert len(run) == 50, f"the run carries {len(run)} receipts, expected 50"
composed = [row for row in run if row["action"] == "governed_assets.compose"]
assert len(composed) == 15, f"{len(composed)} composes, expected 15"
assert {row["action"] for row in run} == {
    "governed_assets.compose",
    "governed_assets.submit",
    "governed_assets.approve",
    "decisions.transition",
}, sorted({row["action"] for row in run})
archived = [row for row in run if row["action"] == "decisions.transition"]
assert len(archived) == 5, f"{len(archived)} transitions, expected 5"
carried = {
    "solution_intent",
    "programme_appraisal",
    "options_appraisal",
    "blueprint_states",
    "licensing_frame",
}
assert {row["key"] for row in archived} == carried, sorted(row["key"] for row in archived)
assert composed + archived, "the run is empty"
print("receipts: 50 (15 composes, 15 submits, 15 approvals, 5 archives)")
PY

# conveyor#1977 — the 2026-12-09 apply: five new kinds, 15 receipts, no decisions.transition;
# and the union of compose keys across both applies covers the twenty kinds.
"$py" -I - "$stamp" "$new_stamp" <<'PY'
import json
import sys
from pathlib import Path

old_stamp, new_stamp = sys.argv[1], sys.argv[2]
journal = Path("docs/evidence/asset-authoring/p0/journal.jsonl")
rows = [
    json.loads(line)
    for line in journal.read_text(encoding="utf-8").splitlines()
    if line.strip()
]
run = [row for row in rows if new_stamp in row.get("evidence", "")]
assert len(run) == 15, f"the new run carries {len(run)} receipts, expected 15"
composed = [row for row in run if row["action"] == "governed_assets.compose"]
assert len(composed) == 5, f"{len(composed)} composes, expected 5"
submitted = [row for row in run if row["action"] == "governed_assets.submit"]
approved = [row for row in run if row["action"] == "governed_assets.approve"]
assert len(submitted) == 5, f"{len(submitted)} submits, expected 5"
assert len(approved) == 5, f"{len(approved)} approvals, expected 5"
assert {row["action"] for row in run} == {
    "governed_assets.compose",
    "governed_assets.submit",
    "governed_assets.approve",
}, f"unexpected actions (decisions.transition must be absent): {sorted({row['action'] for row in run})}"
new_carried = {
    "information_plan_programme_definition",
    "communications_plan_programme_definition",
    "quality_plan_programme_definition",
    "resource_plan_programme_definition",
    "programme_plan_programme_definition",
}
assert {row["key"] for row in composed} == new_carried, sorted(row["key"] for row in composed)

old_run = [row for row in rows if old_stamp in row.get("evidence", "")]
old_carried = {row["key"] for row in old_run if row["action"] == "governed_assets.compose"}
assert len(old_carried) == 15, f"{len(old_carried)} old compose keys, expected 15"
union = old_carried | new_carried
assert len(union) == 20, f"the two applies cover {len(union)} distinct kinds, expected 20"
print("receipts: 15 (5 composes, 5 submits, 5 approvals, 0 transitions); union across both applies: 20 kinds")
PY

# U3.1 — the five new kinds' keys resolve from their compose inputs.
for kind in information_plan communications_plan quality_plan resource_plan programme_plan; do
  key="${kind}_programme_definition"
  if ! grep -q "\"key\": \"$key\"" "docs/evidence/asset-authoring/p0/$new_stamp/"*-governed_assets.compose-*.txt; then
    echo "msp_definition_set: $key missing from the 2026-12-09 compose inputs" >&2
    exit 1
  fi
done

# U3.4 — the foreign rows are named as refused and never appear in this unit's receipts.
grep -q "correction_the_demo_credit_p1" scripts/seed-msp-assets.py
if grep -q "correction_the_demo_credit_p1\|reopen_gemba_walk" \
   docs/evidence/asset-authoring/p0/"$stamp"/*.txt \
   docs/evidence/asset-authoring/p0/"$new_stamp"/*.txt; then
  echo "msp_definition_set: a GEMBA-WALK row appears in this unit's receipts" >&2
  exit 1
fi

echo "msp_definition_set: U3.1-U3.5 pass (20 kinds composed across two applies — 15 on 2026-12-04 plus 5 on 2026-12-09; 65 receipts total, 5 archives, idempotent self-test, the determination, foreign rows untouched)"
