#!/usr/bin/env bash
# conveyor#1481 — the typed MSP definition set, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=U3.1  fifteen approved typed rows compose on P0 (the seeder's fixture: 15 creates)
#   @verify=U3.2  refined_vision's determination is recorded (the P0 plan item and the manifest)
#   @verify=U3.3  the five programme narrative rows are archived through decisions.transition
#   @verify=U3.4  the two GEMBA-WALK rows are never touched (the refusal set, absent from the journal)
#   @verify=U3.5  the apply is receipted and a second run writes nothing (idempotency)
#
# The test reads the committed receipts and the seeder's own fixtures; the live measurement
# (`msp_assets_typed` 0 on the published pack) is recorded on the issue after the publish.
#
# Usage: bash scripts/ci/tests/msp_definition_set.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

stamp="20261204T144001Z"

# U3.1 + U3.5 — the seeder's fixture: 15 composes, 5 archives, a second run writes nothing.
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

# U3.4 — the foreign rows are named as refused and never appear in this unit's receipts.
grep -q "correction_the_demo_credit_p1" scripts/seed-msp-assets.py
if grep -q "correction_the_demo_credit_p1\|reopen_gemba_walk" \
   docs/evidence/asset-authoring/p0/"$stamp"/*.txt; then
  echo "msp_definition_set: a GEMBA-WALK row appears in this unit's receipts" >&2
  exit 1
fi

echo "msp_definition_set: U3.1-U3.5 pass (15 composes, 5 archives, idempotent self-test, the determination, foreign rows untouched)"
