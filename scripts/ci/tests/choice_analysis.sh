#!/usr/bin/env bash
# conveyor#1485 — the choice analysis, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=CHA.1  a dossier is authored for every project from the record (56 plans, each with the
#                 Why / What was delivered / Outcome / Links headings), and a project without a
#                 decision record is named as such rather than omitted (the seeder's fixture)
#   @verify=CHA.2  a summary is authored for every tranche (17 plans), its Metrics naming the
#                 review rows it counts (the seeder's fixture and the plan built from the pack)
#   @verify=SPF.3  the choice-analysis pins follow the installed snapshot's dossier and tranche
#                 counts; the pin moves only with the pack that carries them (#1781)
#   @verify=CHA.3  the shortcut register gives every measured finding exactly one disposition, and
#                 every code-owned finding names an executable test (the committed register)
#   @verify=CHA.4  every anomaly carries a disposition: the three non-conformant reviews are
#                 superseded, the draft artefact is recorded, and the two re-reviews are named
#
# Publication note: the two categories this unit adds are compiled into the image
# (`crates/domain/src/output_standard.rs` `include_str!`), so the 66 documents publish after the
# deploy that carries them; the at-head evidence is the authored set, and the post-deploy run is
# recorded on the issue.  The analysis document itself uses the deployed `evidence` category.
#
# Usage: bash scripts/ci/tests/choice_analysis.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

"$py" -I scripts/publish-choice-documents.py --self-test >/dev/null
"$py" -I scripts/build-choice-analysis.py --self-test >/dev/null

# CHA.1 + CHA.2 — the plan builds from the record the pack carries: 56 dossiers and 17 summaries.
# The 2026-12-06 refresh added M0/T20 and tranches 14–16; the 2026-12-07 publish added
# DESIGN-PUBLISH, the 2026-12-07 snapshot adds BLOG-PROGRAMME, and the 2026-12-09 publish adds
# CONVEYOR-1921-SRE-GRANT-PROBE. The pins follow the record, never the reverse.
plan="$("$py" -I scripts/publish-choice-documents.py --check --snapshot docs/design/data)"
echo "$plan" | head -1 | grep -q "dossiers: 56 · tranche summaries: 17"
echo "$plan" | grep -c "^  project-dossier" | grep -q "^56$"
echo "$plan" | grep -c "^  tranche-summary" | grep -q "^17$"

"$py" -I <<'PY'
import importlib.util
import json
import re
from pathlib import Path

register_path = Path("docs/evidence/choice-analysis/shortcut-register.json")
register = json.loads(register_path.read_text(encoding="utf-8"))
assert register["schema"] == "conveyor-choice-analysis/v1", register.get("schema")
findings = register["findings"]
assert len(findings) >= 18, len(findings)
ids = [row["id"] for row in findings]
assert len(set(ids)) == len(ids), "a finding is repeated"

# CHA.3 — one disposition per finding; a code-owned finding names an executable test.
for row in findings:
    disposition = row["disposition"]
    assert disposition["kind"] in {"issue", "determination"}, row["id"]
    if disposition["kind"] == "issue":
        assert isinstance(disposition["issue"], int), row["id"]
    else:
        assert disposition.get("determination"), row["id"]
    if row["kind"] == "code":
        command = disposition.get("test")
        assert command, row["id"]
        match = re.search(r"(scripts/[\w./-]+\.(?:py|sh))", command)
        assert match and Path(match.group(1)).exists(), (row["id"], command)
owned = {row["disposition"]["issue"] for row in findings
         if row["disposition"]["kind"] == "issue"}
for issue in (1555, 1556, 853, 1478, 1547):
    assert issue in owned, (issue, sorted(owned))

# CHA.4 — every anomaly carries its disposition.
non_conformant = [row for row in findings if row["id"].startswith("anomaly:non_conformant:")]
drafts = [row for row in findings if row["id"].startswith("anomaly:draft_artefact:")]
reviews = [row for row in findings if row["id"].startswith("anomaly:re_review:")]
assert len(non_conformant) == 3, len(non_conformant)
assert len(drafts) == 1, len(drafts)
assert len(reviews) == 2, len(reviews)
for row in non_conformant:
    assert "superseded" in row["disposition"]["determination"], row["id"]
for row in drafts:
    assert "draft" in row["disposition"]["determination"], row["id"]
for row in reviews:
    assert "re-review" in row["disposition"]["determination"], row["id"]

# The analysis document's body carries the evidence category's required headings.
spec = importlib.util.spec_from_file_location("bca", "scripts/build-choice-analysis.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
body = module.analysis_body(register)
for heading in ("Claim", "Evidence", "Verification", "Links", "Gap"):
    assert f"## {heading}" in body, heading

# The issue map is the reconciliation the register's owners came from.
issues = json.loads(Path("docs/evidence/choice-analysis/issues.json").read_text(encoding="utf-8"))
assert issues["seed_live_drift"] == 1555
assert issues["measured_code"]["instrument_followups"]["issue"] == 1556

print(f"choice analysis: {len(findings)} findings, {len(non_conformant)} non-conformant "
      f"superseded, {len(drafts)} draft recorded, {len(reviews)} re-reviews named")
PY
