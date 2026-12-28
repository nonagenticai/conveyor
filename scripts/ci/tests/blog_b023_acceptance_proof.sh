#!/usr/bin/env bash
# conveyor — the BLOG-B-023 article project's acceptance proof harness (#4252, #4253).
#
# acceptance/programme/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.toml declares one
# scenario: the owner decision DEC-PROBES (docs/plans/architecture/owner-decisions-2026-12-27.md §4)
# registered the snapshot row as a project. The harness reads the A3 plan and the A2 trace matrix
# and names every trace that is missing or different. It proves the registration only: it does not
# read, and does not claim, the article's review verdict or publication.
#
# @verify=BLOG-B-023.1 the A3 plan carries the B-023 article as a traced tranche-0 project under C-10
#
# Offline: reads two committed JSON files; no network, no database, no compile.
# Usage: bash scripts/ci/tests/blog_b023_acceptance_proof.sh [BLOG-B-023.1]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|BLOG-B-023.1) ;;
  *) echo "blog_b023_acceptance_proof: unknown scenario: $only" >&2; exit 2 ;;
esac

python3 -I - <<'PY'
import json
import pathlib
import sys

ID = "BLOG-B-023.1"
KEY = "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
PROJECT_ID = "01a289fa-bfcd-7993-b813-6b3737433ae9"
SOURCE = "docs/plans/architecture/owner-decisions-2026-12-27.md"
ARCH = pathlib.Path("docs/plans/architecture")
problems: list[str] = []


def expect(what: str, actual, expected) -> None:
    if actual != expected:
        problems.append(f"{what} is {actual!r}, expected {expected!r}")


def load(name: str) -> dict:
    try:
        return json.loads((ARCH / name).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        print(f"FAIL: {ID} cannot read {ARCH / name}: {error}")
        sys.exit(1)


plan = load("a3-remediation-plan.json")
matrix = load("a2-trace-matrix.json")

rows = [row for row in plan["projects"] if row.get("key") == KEY]
if len(rows) != 1:
    print(f"FAIL: {ID} the A3 plan carries {len(rows)} project row(s) for {KEY}, expected 1")
    sys.exit(1)
project = rows[0]
expect("project id", project.get("id"), PROJECT_ID)
expect("tranche", project.get("tranche"), 0)
expect("capability", project.get("capability"), "C-10")
expect("requirements", project.get("requirements"), ["RQ-13"])
expect("scenario ids", project.get("scenario_ids"), [ID])

# registered by the owner decision, not merely present
decisions = [row for row in plan["owner_decisions"] if row.get("id") == "DEC-PROBES"]
expect("DEC-PROBES status", [row.get("status") for row in decisions], ["decided"])
registered = plan["dispositions"]["owner_decision_projects"]["registered_probe_projects"]
expect("DEC-PROBES registers the project", KEY in registered, True)
disposition = [
    row.get("disposition")
    for row in plan["dispositions"]["untranched_rows"]
    if row.get("key") == KEY
]
expect("snapshot-row disposition", disposition, ["registered-as-project"])

# traced: one tranche, a WBS skeleton whose nodes agree with the project row, the scenario source
holding = [row.get("number") for row in plan["tranches"] if KEY in (row.get("projects") or [])]
expect("tranches listing the project", holding, [0])
nodes = [row for row in plan["wbs_nodes"] if row.get("project_key") == KEY]
for kind, field, count in (
    ("phase", "phases", 2),
    ("work_package", "work_packages", 2),
    ("deliverable", "deliverables", 1),
):
    found = sorted(row["id"] for row in nodes if row.get("kind") == kind)
    expect(f"{kind} node count", len(found), count)
    expect(f"{kind} nodes against wbs.{field}", found, sorted(project["wbs"].get(field) or []))
for node in nodes:
    if node.get("kind") != "phase":
        expect(f"{node['kind']} {node['id']} requirements", node.get("requirements"), ["RQ-13"])
        expect(f"{node['kind']} {node['id']} scenarios", node.get("scenarios"), [ID])
sources = [row.get("source") for row in plan["scenario_inventory"] if row.get("id") == ID]
expect("scenario inventory source", sources, [SOURCE])

# the A2 trace matrix carries the same capability and requirement trace
expect("A2 C-10 names the project", KEY in matrix["capabilities"]["C-10"]["projects"], True)
expect("A2 RQ-13 names the project", KEY in matrix["requirements"]["RQ-13"]["projects"], True)

if problems:
    for problem in problems:
        print(f"FAIL: {ID} {problem}")
    sys.exit(1)
print(
    f"ok: {ID} {KEY} is one project in tranche 0 under C-10, registered by DEC-PROBES and traced "
    "to RQ-13, 2 phases, 2 work packages and 1 deliverable"
)
PY
