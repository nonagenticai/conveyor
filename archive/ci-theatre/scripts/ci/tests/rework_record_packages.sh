#!/usr/bin/env bash
# conveyor#1468 — the rework register's record packages, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=U6.1  52 project decision determinations were written (receipts, each with a summary)
#   @verify=U6.2  68 class outputs were composed publishable, across the 13 gap projects
#   @verify=U6.3  the 2 GEMBA-WALK narrative rows were archived, and no other row
#   @verify=U6.4  the categories published are the required set (and no other)
#
# The test reads the committed receipts; the live measurement (`project_decision_record` 0,
# `project_class_outputs` 0 on the published pack) is recorded on the issue after the publish.
#
# Usage: bash scripts/ci/tests/rework_record_packages.sh
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

# Both seeders' own fixtures: the composition, the refusals and the second-run no-ops.
"$py" -I scripts/seed-project-decisions.py --self-test >/dev/null
"$py" -I scripts/publish-project-outputs.py --self-test >/dev/null

# The receipts carry exactly this unit's writes.
"$py" -I <<'PY'
import json
from collections import Counter
from pathlib import Path

journal = Path("docs/evidence/asset-authoring/programme/journal.jsonl")
rows = [
    json.loads(line)
    for line in journal.read_text(encoding="utf-8").splitlines()
    if line.strip()
]
actions = Counter(row["action"] for row in rows)
assert actions["projects.update"] == 53, actions  # 52 projects + GEMBA-WALK's refresh
assert actions["documents.compose"] == 68, actions
assert actions["decisions.transition"] == 2, actions

# U6.1 — every projects.update receipt carries a non-empty decision_record with a summary.
updates = [row for row in rows if row["action"] == "projects.update"]
seen = set()
for row in updates:
    evidence = Path(row["evidence"])
    text = evidence.read_text(encoding="utf-8")
    payload = json.loads(text.split("## input", 1)[1].split("```json", 1)[1].split("```", 1)[0])
    record = (payload.get("meta") or {}).get("decision_record") or {}
    assert record.get("summary"), f"{evidence}: no summary"
    assert record.get("evidence") is not None, f"{evidence}: no evidence list"
    assert record.get("source"), f"{evidence}: no source"
    seen.add(row["key"])
assert len(seen) == 52, f"{len(seen)} distinct projects, expected 52"

# U6.2 — 68 composes, publishable, over the 13 gap projects and the 8 required categories.
composes = [row for row in rows if row["action"] == "documents.compose"]
pairs = set()
categories = Counter()
projects = Counter()
for row in composes:
    text = Path(row["evidence"]).read_text(encoding="utf-8")
    payload = json.loads(text.split("## input", 1)[1].split("```json", 1)[1].split("```", 1)[0])
    assert payload.get("publishable") is True, Path(row["evidence"]).name
    key, category = payload.get("unit"), payload.get("category")
    assert key and category, Path(row["evidence"]).name
    pairs.add((key, category))
    categories[category] += 1
    projects[key] += 1
assert len(pairs) == 68, f"{len(pairs)} distinct (project, category) pairs, expected 68"
assert len(projects) == 13, sorted(projects)
assert set(categories) == {
    "statement-of-architecture-work",
    "delivery-contract",
    "compliance-review",
    "project-wbs",
    "project-baseline",
    "change-control",
    "project-brief",
    "evidence",
}, sorted(categories)

# U6.3 — exactly the two GEMBA-WALK narrative rows were archived.
archived = {row["key"] for row in rows if row["action"] == "decisions.transition"}
assert archived == {
    "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk",
    "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir",
}, sorted(archived)

print(
    f"receipts: {actions['projects.update']} project writes, {actions['documents.compose']} composes "
    f"across {len(projects)} projects / {len(categories)} categories, {actions['decisions.transition']} archives"
)
PY

echo "rework_record_packages: U6.1-U6.4 pass (52 determinations, 68 outputs, the 2 GEMBA-WALK archives)"
