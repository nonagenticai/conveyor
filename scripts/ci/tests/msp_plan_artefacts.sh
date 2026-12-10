#!/usr/bin/env bash
# conveyor#1977 — the five guide-paired plan artefacts are standardised, live and required.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=A1.1  the four plan categories exist with mandatory MSP templates, and the standard's
#                 own self-test/check accept them.
#   @verify=A1.2  the coverage register names the four categories and the zero-gate is green.
#   @verify=A2.1  SPEC_V2 §8.3 already names the strategies and their plans; the four plan
#                 categories join the checker's §8.3 map, the SPEC pin still matches, and the
#                 P0 definition plan records the five kinds and the preparation_plan rationale.
#   @verify=A3.1  the published source document carries the five sections.
#   @verify=A4.1  the seeder's offline self-test plans twenty kinds idempotently.
#   @verify=A4.2  the live apply's committed receipts carry five compose/submit/approve rows.
#   @verify=A5.1  the conformance audit's self-test refuses a missing plan kind (P2).
#   @verify=A5.2  the definition-set fixture witnesses the two-run twenty-kind union.
#   @verify=A6.1  the study evidence is consistent with the page and its own remeasure fixture.
#
# The live runs behind A3.1/A4.2/A6.1 executed at delivery (2026-12-09T19:06-19:17Z); their
# receipts are committed under docs/evidence/asset-authoring/p0/ and
# docs/evidence/study-snapshot-2026-12-09-p1977/, so this fixture can witness them offline.
#
# Usage: bash scripts/ci/tests/msp_plan_artefacts.sh
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

stamp=20261209T190634Z
ev=docs/evidence/asset-authoring/p0/$stamp

# A1.1 — the four categories, their templates and the standard's gates.
"$py" scripts/check-output-standard.py --self-test >/dev/null
"$py" scripts/check-output-standard.py >/dev/null
"$py" -I - <<'PY'
import json
std = json.loads(open("seed/output-standard.json", encoding="utf-8").read())
for cat in ("information-plan", "communications-plan", "quality-plan", "resource-plan"):
    assert cat in std["categories"], f"{cat} missing from categories"
    template = std["templates"][cat]
    # #2033: the four categories are in scope (their due:false is gone, as the seed's
    # convention omits `due` on every in-scope template); the population is gated by
    # standards_coverage.py, not scheduled out.
    assert template["mandatory"] is True and template.get("due") is not False, cat
    assert template["standard"] == "MSP" and template["level"] == "programme", cat
    assert template["document_authored"] is True, cat
    assert template["document_category"] == cat, cat
    for heading in template["required"]:
        assert f"## {heading}" in template["skeleton"], (cat, heading)
    assert template["verifier"].endswith(f"--check-category {cat}"), cat
print("A1.1 pass — four plan categories, mandatory MSP templates, in scope")
PY

# A1.2 — the coverage register and the zero-gate.
"$py" -I - <<'PY'
import json
categories = json.loads(open("governance/standards-coverage.json", encoding="utf-8").read())["categories"]
for cat in ("information-plan", "communications-plan", "quality-plan", "resource-plan"):
    entry = categories[cat]
    assert entry["standard"] == "MSP" and entry["spec"] == "§8.3", cat
print("A1.2 pass — four coverage entries")
PY
"$py" scripts/ci/standards_coverage.py >/dev/null
echo "A1.2 pass — the zero-gate is green"

# A2.1 — the §8.3 map, the unchanged pin, and the P0 determination.
grep -q '"information-plan"' scripts/check-output-standard.py
if command -v sha256sum >/dev/null 2>&1; then
  spec_sha=$(sha256sum docs/SPEC_V2.md | cut -d' ' -f1)
else
  spec_sha=$(shasum -a 256 docs/SPEC_V2.md | cut -d' ' -f1)
fi
test "$spec_sha" = \
     "$(grep -oE 'SPEC_V2_SHA256: &str = "[0-9a-f]+' crates/actions/src/proof/programme.rs | grep -oE '[0-9a-f]{64}')"
grep -q "information_plan" docs/plans/P0-programme-definition.md
grep -q "preparation_plan" docs/plans/P0-programme-definition.md
echo "A2.1 pass — §8.3 map, SPEC pin and the P0 determination"

# A3.1 — the published source document's five sections.
[ -s "$ev/00-programme-plans.md" ]
for heading in "Information plan" "Communications plan" "Quality plan" "Resource plan" "Programme plan"; do
  grep -qx "## $heading" "$ev/00-programme-plans.md"
done
echo "A3.1 pass — the source document carries five sections"

# A4.1 — the seeder plans twenty kinds offline.
"$py" -I scripts/seed-msp-assets.py --self-test >/dev/null
echo "A4.1 pass — the seeder self-test plans twenty kinds"

# A4.2 — the live apply's committed receipts: five compose/submit/approve rows, and the journal
# rows that point at them.
"$py" -I - "$stamp" <<'PY'
import json
import sys

stamp = sys.argv[1]
journal = [
    json.loads(line)
    for line in open("docs/evidence/asset-authoring/p0/journal.jsonl", encoding="utf-8").read().splitlines()
    if line.strip()
]
run = [row for row in journal if stamp in row.get("evidence", "")]
actions = {row["action"]: 0 for row in run}
for row in run:
    actions[row["action"]] = actions.get(row["action"], 0) + 1
assert len(run) == 15, f"the stamp carries {len(run)} rows, expected 15"
assert actions.get("governed_assets.compose") == 5, actions
assert actions.get("governed_assets.submit") == 5, actions
assert actions.get("governed_assets.approve") == 5, actions
keys = sorted(row["key"] for row in run if row["action"] == "governed_assets.approve")
expected = sorted(f"{kind}_programme_definition" for kind in (
    "information_plan", "communications_plan", "quality_plan", "resource_plan", "programme_plan"))
assert keys == expected, keys
print("A4.2 pass — five plan assets composed, submitted and approved")
PY

# A5.1 — the audit's self-test refuses a missing plan kind.
"$py" scripts/audit-programme-conformance.py --self-test >/dev/null
echo "A5.1 pass — the audit self-test refuses a missing plan kind"

# A5.2 — the two-run twenty-kind union.
bash scripts/ci/tests/msp_definition_set.sh >/dev/null
echo "A5.2 pass — the definition-set fixture witnesses twenty kinds"

# A6.1 — the study evidence and the page agree (the live parity ran at delivery).
bash scripts/ci/tests/study_remeasure.sh >/dev/null
bash scripts/ci/tests/check_study_freshness.sh >/dev/null
echo "A6.1 pass — the study evidence and page agree; the live parity ran at delivery"

echo "msp_plan_artefacts: A1.1-A6.1 pass — five plan artefacts standardised, live and required"
