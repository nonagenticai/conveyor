#!/usr/bin/env bash
# seed_rebaseline.sh — the frozen seed and definition state the A3 re-baselined plan (#4148).
#
#   bash scripts/ci/tests/seed_rebaseline.sh A3SEED.1
#   bash scripts/ci/tests/seed_rebaseline.sh A3SEED.2
#   bash scripts/ci/tests/seed_rebaseline.sh A3SEED.3
#   bash scripts/ci/tests/seed_rebaseline.sh all
#
# A3SEED.1  seed/programme.json carries the 80 A3 projects at the A3 tranches and 203 typed needs edges
# A3SEED.2  seed/programme-definition.json carries the 14 tranches, 80 project rows, 14 benefits,
#           18 links, the 534-node WBS skeleton and the 3,155 typed needs edges
# A3SEED.3  the readers and seed-pin harnesses pass on the re-baselined seed
#
# Offline: reads committed files only; no network, no clock, no database.
#
# @verify=A3SEED.1
# @verify=A3SEED.2
# @verify=A3SEED.3
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|A3SEED.1|A3SEED.2|A3SEED.3) ;;
  *) echo "usage: bash scripts/ci/tests/seed_rebaseline.sh [A3SEED.1|A3SEED.2|A3SEED.3|all]" >&2; exit 2 ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
runs() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

if runs A3SEED.1; then
  if python3 -I - <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".")
seed = json.loads((root / "seed/programme.json").read_text(encoding="utf-8"))
plan = json.loads(
    (root / "docs/plans/architecture/a3-remediation-plan.json").read_text(encoding="utf-8")
)
a2 = json.loads(
    (root / "docs/plans/architecture/a2-trace-matrix.json").read_text(encoding="utf-8")
)
projects = {p["key"]: p for p in seed["projects"]}
plan_by = {p["key"]: p for p in plan["projects"]}
problems = []
if len(seed["projects"]) != 80:
    problems.append(f"seed carries {len(seed['projects'])} projects, expected 80")
if sorted(projects) != sorted(plan_by):
    problems.append(
        f"seed project keys differ from the A3 plan: {sorted(set(projects) ^ set(plan_by))[:6]}"
    )
edges = set()
for key, row in projects.items():
    entry = plan_by.get(key)
    if entry is None:
        continue
    meta = row.get("meta") or {}
    if meta.get("tranche") != entry["tranche"]:
        problems.append(
            f"{key}: seed tranche {meta.get('tranche')!r} != A3 tranche {entry['tranche']!r}"
        )
    if row.get("id") != entry["id"]:
        problems.append(f"{key}: seed id {row.get('id')!r} != A3 id {entry['id']!r}")
    for item in meta.get("depends_on") or []:
        if not isinstance(item, dict) or item.get("kind") != "needs" or not item.get("to"):
            problems.append(f"{key}: untyped depends_on entry {item!r}")
            continue
        edges.add((key, item["to"]))
plan_edges = {(e["from"], e["to"]) for e in plan["dependencies"]["edges"]}
if edges != plan_edges:
    problems.append(
        f"seed typed needs edges differ from the A3 203 edges: {sorted(edges ^ plan_edges)[:4]}"
    )
if len(edges) != 203:
    problems.append(f"seed carries {len(edges)} typed needs edges, expected 203")
for key in ("ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES"):
    row = projects.get(key)
    if row is None:
        problems.append(f"seed lacks {key}")
        continue
    meta = row.get("meta") or {}
    got = sorted(
        set(meta.get("expected_outputs") or []) | set(meta.get("closure_outputs") or [])
    )
    declared = sorted(a2["projects"][key].get("outputs") or [])
    if got != declared:
        problems.append(f"{key}: declared outputs {got} != A2 matrix {declared}")
if problems:
    for problem in problems[:20]:
        print(problem, file=sys.stderr)
    sys.exit(1)
PY
  then ok A3SEED.1; else bad A3SEED.1; fi
fi

if runs A3SEED.2; then
  if python3 -I - <<'PY'
import collections
import json
import pathlib
import sys

root = pathlib.Path(".")
defn = json.loads(
    (root / "seed/programme-definition.json").read_text(encoding="utf-8")
)
plan = json.loads(
    (root / "docs/plans/architecture/a3-remediation-plan.json").read_text(encoding="utf-8")
)
problems = []

tranches = defn.get("tranches") or []
if [t.get("number") for t in tranches] != list(range(14)):
    problems.append(f"tranches are {[t.get('number') for t in tranches]}, expected 0-13")
plan_tranches = {t["number"]: t for t in plan["tranches"]}
for row in tranches:
    src = plan_tranches.get(row.get("number"))
    if src is None:
        problems.append(f"tranche {row.get('number')} is not in the A3 plan")
        continue
    if row.get("state") != "planned":
        problems.append(f"tranche {row.get('number')} state is {row.get('state')!r}, not planned")
    if row.get("entry") != src["entry_criteria"]:
        problems.append(f"tranche {row.get('number')} entry differs from the A3 entry_criteria")
    if row.get("exit") != src["exit_criteria"]:
        problems.append(f"tranche {row.get('number')} exit differs from the A3 exit_criteria")
    if sorted(row.get("projects") or []) != sorted(src["projects"]):
        problems.append(f"tranche {row.get('number')} projects differ from the A3 membership")

projects = defn.get("projects") or {}
plan_keys = sorted(p["key"] for p in plan["projects"])
if sorted(projects) != plan_keys:
    problems.append(
        f"definition project rows differ from the A3 80 keys: {sorted(set(projects) ^ set(plan_keys))[:6]}"
    )
for key, entry in projects.items():
    if not isinstance(entry, dict) or not isinstance(entry.get("programme_stage"), str) or not entry["programme_stage"].strip():
        problems.append(f"{key}: definition row lacks programme_stage")
    if "adm_phase" in entry and not isinstance(entry["adm_phase"], str):
        problems.append(f"{key}: adm_phase is not a string")

benefits = defn.get("benefits") or []
benefit_refs = sorted(b.get("reference") for b in benefits)
expected_benefits = sorted(b["benefit"] for b in plan["benefit_schedule"])
if benefit_refs != expected_benefits:
    problems.append(f"benefit refs {benefit_refs} != A3 benefit records {expected_benefits}")
required_benefit = (
    "reference", "description", "category", "target", "baseline",
    "measurement_method", "owner_role", "owner_job_key", "benefit_owner_job_key",
)
for b in benefits:
    for field in required_benefit:
        if not isinstance(b.get(field), str) or not b[field].strip():
            problems.append(f"benefit {b.get('reference')}: missing {field}")

links = defn.get("links") or []
if len(links) != 18:
    problems.append(f"links are {len(links)}, expected 18")
mapped = {l.get("benefit") for l in links}
missing_links = sorted(set(benefit_refs) - mapped)
if missing_links:
    problems.append(f"benefits without a map edge: {missing_links}")
for l in links:
    for field in ("output_ref", "capability_ref", "operational_outcome", "benefit", "strategic_objective"):
        if not isinstance(l.get(field), str):
            problems.append(f"link {l.get('output_ref')!r}: {field} is not a string")

wbs = defn.get("wbs_nodes") or []
kinds = collections.Counter(n.get("kind") for n in wbs)
if len(wbs) != 534 or kinds != {"phase": 160, "work_package": 294, "deliverable": 80}:
    problems.append(f"WBS nodes {len(wbs)} with kinds {dict(kinds)}, expected 534 (160/294/80)")
plan_nodes = {n["id"] for n in plan["wbs_nodes"]}
if {n.get("id") for n in wbs} != plan_nodes:
    problems.append("WBS node ids differ from the A3 skeleton")
wbs_edges = defn.get("wbs_dependencies") or []
if len(wbs_edges) != 3155:
    problems.append(f"WBS dependencies are {len(wbs_edges)}, expected 3155")
if any(e.get("kind") != "needs" for e in wbs_edges):
    problems.append("a WBS dependency edge is not typed needs")
plan_wbs_edges = {(e["from"], e["to"], e["kind"]) for e in plan["wbs_dependencies"]}
if {(e.get("from"), e.get("to"), e.get("kind")) for e in wbs_edges} != plan_wbs_edges:
    problems.append("WBS dependency edges differ from the A3 skeleton")

deps = defn.get("dependencies") or {}
edges = deps.get("edges") or []
if len(edges) != 203:
    problems.append(f"project dependencies are {len(edges)}, expected 203")
if any(e.get("kind") != "needs" for e in edges):
    problems.append("a project dependency edge is not typed needs")
plan_edges = {(e["from"], e["to"]) for e in plan["dependencies"]["edges"]}
if {(e.get("from"), e.get("to")) for e in edges} != plan_edges:
    problems.append("project dependency edges differ from the A3 203 edges")

if len(defn.get("jobs") or []) != 4:
    problems.append("definition jobs changed from the four programme-governance roles")

if problems:
    for problem in problems[:20]:
        print(problem, file=sys.stderr)
    sys.exit(1)
PY
  then ok A3SEED.2; else bad A3SEED.2; fi
fi

if runs A3SEED.3; then
  rc=0
  python3 -I scripts/check-remediation-plan.py --check >/dev/null || {
    echo "FAIL: check-remediation-plan.py --check" >&2; rc=1; }
  python3 -I scripts/check-architecture-trace.py --check >/dev/null || {
    echo "FAIL: check-architecture-trace.py --check" >&2; rc=1; }
  python3 scripts/audit-programme-conformance.py --self-test >/dev/null || {
    echo "FAIL: audit-programme-conformance.py --self-test" >&2; rc=1; }
  bash scripts/ci/tests/remediation_plan.sh all >/dev/null || {
    echo "FAIL: remediation_plan.sh all" >&2; rc=1; }
  bash scripts/ci/tests/architecture_trace_matrix.sh all >/dev/null || {
    echo "FAIL: architecture_trace_matrix.sh all" >&2; rc=1; }
  bash scripts/ci/tests/m0_coherence.sh >/dev/null || {
    echo "FAIL: m0_coherence.sh" >&2; rc=1; }
  bash scripts/ci/tests/t20_delivery.sh >/dev/null || {
    echo "FAIL: t20_delivery.sh" >&2; rc=1; }
  bash scripts/ci/tests/c2_registration.sh >/dev/null || {
    echo "FAIL: c2_registration.sh" >&2; rc=1; }
  if [ "$rc" -eq 0 ]; then ok A3SEED.3; else bad A3SEED.3; fi
fi

exit "$fail"
