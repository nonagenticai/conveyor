#!/usr/bin/env bash
# conveyor — the BLOG-B-023 article project's acceptance-manifest fixture (#4252, #4253).
#
# @verify=B023PKG.1 — the BLOG-B-023 manifest declares evidence_class behavioural, its scope-coverage gate check, the one plan scenario bound to the proof harness, and exactly the plan's requirement, deliverable and 9 declared outputs as scope rows; each removed or altered row is refused by name
# @verify=B023PKG.2 — the manifest's scenario command exits 0 and prints its ok line at HEAD; the harness refuses an unknown filter, and refuses a plan or trace matrix whose tranche, capability, disposition, WBS or trace is altered
# @verify=B023PKG.3 — verify-project.py check_scope_coverage passes on a fixture snapshot whose approved frozen baseline carries the requirement and deliverable, and fails naming the item or scenario when a scope row or the run is removed
#
# Offline: temp snapshots, receipts and plan copies only; no network, no database, no compile.
# The fixture baseline is synthetic. It does not say the live project has an approved baseline.
# Usage: bash scripts/ci/tests/blog_b023_manifest_coverage.sh [B023PKG.1|B023PKG.2|B023PKG.3]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|B023PKG.1|B023PKG.2|B023PKG.3) ;;
  *) echo "blog_b023_manifest_coverage: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
KEY = "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING"
SCENARIO = "BLOG-B-023.1"
PROOF = "scripts/ci/tests/blog_b023_acceptance_proof.sh"
MANIFEST = f"acceptance/programme/{KEY}.toml"
PLAN = "docs/plans/architecture/a3-remediation-plan.json"
MATRIX = "docs/plans/architecture/a2-trace-matrix.json"
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def load_json(relative: str) -> dict:
    return json.loads((ROOT / relative).read_text(encoding="utf-8"))


def load_manifest() -> dict:
    path = ROOT / MANIFEST
    if not path.is_file():
        fail(f"no manifest at {MANIFEST}")
    return tomllib.loads(path.read_text(encoding="utf-8"))


def plan_project(plan: dict) -> dict:
    return next(row for row in plan["projects"] if row["key"] == KEY)


# ── B023PKG.1 — the manifest is behavioural and maps exactly the plan's scope ──────────


def manifest_problems(manifest: dict, project: dict) -> list[str]:
    problems: list[str] = []
    head = manifest.get("project") or {}
    if head.get("key") != KEY:
        problems.append(f"manifest key is {head.get('key')!r}")
    if head.get("evidence_class") != "behavioural":
        problems.append(f"evidence_class is {head.get('evidence_class')!r}")
    checks = {str(row.get("id")): row for row in manifest.get("check") or []}
    gate_checks = [str(item) for item in head.get("gate_checks") or []]
    coverage = f"{KEY}-scope-coverage"
    if coverage not in gate_checks:
        problems.append(f"gate_checks carries no {coverage}")
    if (checks.get(coverage) or {}).get("check") != "scope_coverage":
        problems.append(f"{coverage} is not a scope_coverage check")
    for item in gate_checks:
        if item not in checks:
            problems.append(f"gate_checks names {item} with no [[check]] row")
    scenarios = {str(row.get("id")): row for row in manifest.get("scenario") or []}
    if sorted(scenarios) != sorted(project["scenario_ids"]):
        problems.append(f"scenario ids are {sorted(scenarios)}")
    for identifier, row in scenarios.items():
        if row.get("command") != f"bash {PROOF} {identifier}":
            problems.append(f"{identifier} command {row.get('command')!r} is not the proof harness")
    expected = {("requirement", item) for item in project["requirements"]}
    expected |= {("output", item) for item in project["wbs"]["deliverables"]}
    expected |= {("output", item) for item in project["declared_outputs"]}
    listed = [(str(row.get("kind")), str(row.get("id"))) for row in manifest.get("scope") or []]
    for item in sorted(expected - set(listed)):
        problems.append(f"no [[scope]] row maps {item[0]} {item[1]}")
    for item in sorted(set(listed) - expected):
        problems.append(f"[[scope]] row {item[0]} {item[1]} is not in the plan")
    if len(listed) != len(set(listed)):
        problems.append("a [[scope]] row is repeated")
    for row in manifest.get("scope") or []:
        named = row.get("scenarios") or []
        if not named or set(named) - set(scenarios):
            problems.append(f"scope row {row.get('id')} maps to {named}")
    return problems


def scenario_1() -> None:
    manifest = load_manifest()
    project = plan_project(load_json(PLAN))
    if len(project["declared_outputs"]) != 9:
        fail(f"B023PKG.1 the plan declares {len(project['declared_outputs'])} outputs, expected 9")
    problems = manifest_problems(manifest, project)
    if problems:
        fail("B023PKG.1 " + "; ".join(problems))
    raw = (ROOT / MANIFEST).read_text(encoding="utf-8")
    if "Prior ids: none dropped" not in raw:
        fail("B023PKG.1 the manifest does not record that no prior id was dropped")
    for index, row in enumerate(manifest["scope"]):
        broken = copy.deepcopy(manifest)
        del broken["scope"][index]
        if not any(str(row["id"]) in item for item in manifest_problems(broken, project)):
            fail(f"B023PKG.1 removing scope row {row['id']} was not refused by name")

    def paperwork(doc: dict) -> None:
        doc["project"]["evidence_class"] = "document"

    def ungated(doc: dict) -> None:
        doc["project"]["gate_checks"].remove(f"{KEY}-scope-coverage")

    def unbound(doc: dict) -> None:
        doc["scenario"][0]["command"] = "true"

    for mutate, needle in (
        (paperwork, "evidence_class"),
        (ungated, "scope-coverage"),
        (unbound, "not the proof harness"),
    ):
        broken = copy.deepcopy(manifest)
        mutate(broken)
        if not any(needle in item for item in manifest_problems(broken, project)):
            fail(f"B023PKG.1 the {mutate.__name__} mutation was not refused")
    print(
        "ok: B023PKG.1 the manifest is behavioural, gates on scope coverage and maps RQ-13, the "
        "deliverable and the 9 declared outputs to the plan's one scenario; 14 mutations refused"
    )


# ── B023PKG.2 — the scenario command proves the registration and refuses a broken plan ──


def run_proof(cwd: pathlib.Path, identifier: str) -> subprocess.CompletedProcess:
    return subprocess.run(["bash", PROOF, identifier], cwd=cwd, capture_output=True, text=True)


def scenario_2() -> None:
    for row in load_manifest()["scenario"]:
        done = subprocess.run(
            str(row["command"]).split(" "), cwd=ROOT, capture_output=True, text=True
        )
        if done.returncode != 0 or f"ok: {row['id']} " not in done.stdout:
            fail(f"B023PKG.2 {row['id']} exited {done.returncode}: {done.stdout}{done.stderr}")
    unknown = run_proof(ROOT, "NOPE.1")
    if unknown.returncode != 2:
        fail(f"B023PKG.2 an unknown filter exited {unknown.returncode}, expected 2")

    def tranche(plan, _matrix):
        plan_project(plan)["tranche"] = 4

    def capability(plan, _matrix):
        plan_project(plan)["capability"] = "C-04"

    def missing(plan, _matrix):
        plan["projects"] = [row for row in plan["projects"] if row["key"] != KEY]

    def archived(plan, _matrix):
        for row in plan["dispositions"]["untranched_rows"]:
            if row.get("key") == KEY:
                row["disposition"] = "archive"

    def unlisted(plan, _matrix):
        for row in plan["tranches"]:
            row["projects"] = [item for item in row["projects"] if item != KEY]

    def no_deliverable(plan, _matrix):
        plan["wbs_nodes"] = [
            row for row in plan["wbs_nodes"]
            if not (row.get("project_key") == KEY and row.get("kind") == "deliverable")
        ]

    def untraced(_plan, matrix):
        matrix["requirements"]["RQ-13"]["projects"].remove(KEY)

    cases = (
        (tranche, "tranche is 4"),
        (capability, "capability is 'C-04'"),
        (missing, "carries 0 project row(s)"),
        (archived, "disposition is ['archive']"),
        (unlisted, "tranches listing the project is []"),
        (no_deliverable, "deliverable node count is 0"),
        (untraced, "A2 RQ-13 names the project is False"),
    )
    with tempfile.TemporaryDirectory(prefix="b023pkg2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, check=True, capture_output=True)
        target = base / PROOF
        target.parent.mkdir(parents=True)
        shutil.copyfile(ROOT / PROOF, target)
        write_json(base / PLAN, load_json(PLAN))
        write_json(base / MATRIX, load_json(MATRIX))
        control = run_proof(base, SCENARIO)
        if control.returncode != 0:
            fail(f"B023PKG.2 the unaltered copy exited {control.returncode}: {control.stdout}")
        for mutate, needle in cases:
            plan, matrix = load_json(PLAN), load_json(MATRIX)
            mutate(plan, matrix)
            write_json(base / PLAN, plan)
            write_json(base / MATRIX, matrix)
            done = run_proof(base, SCENARIO)
            if done.returncode != 1 or needle not in done.stdout or "ok:" in done.stdout:
                fail(
                    f"B023PKG.2 the {mutate.__name__} mutation exited {done.returncode} "
                    f"without naming {needle!r}: {done.stdout}{done.stderr}"
                )
    print(
        f"ok: B023PKG.2 the scenario command passes at HEAD, an unknown filter exits 2 and "
        f"{len(cases)} altered plan or matrix copies are refused by name"
    )


# ── B023PKG.3 — scope coverage passes on a fixture snapshot and fails on a gap ──────────


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_b023pkg", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build_fixture(base: pathlib.Path, plan: dict) -> pathlib.Path:
    project = plan_project(plan)
    deliverable = next(
        row for row in plan["wbs_nodes"] if row["id"] == project["wbs"]["deliverables"][0]
    )
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    write_json(
        data / "programme.json",
        {
            "projects": [
                {
                    "key": KEY,
                    "id": project["id"],
                    "programme_id": "prog-1",
                    "status": "active",
                    "meta": {"tranche": 0},
                }
            ]
        },
    )
    baseline = {
        "id": "baseline-fixture",
        "project_id": project["id"],
        "kind": "scope",
        "approved_by": "approver-1",
        "taken_by": "taker-1",
        "snapshot": {
            "frozen": True,
            "project_id": project["id"],
            "register": [
                {"id": f"req-{code}", "code": code, "kind": "requirement", "title": code}
                for code in project["requirements"]
            ],
            "wbs": [
                {
                    "id": deliverable["id"],
                    "code": "fixture-deliverable",
                    "kind": "deliverable",
                    "title": deliverable["title"],
                }
            ],
        },
    }
    write_json(data / "msp.json", {"project_baselines": [baseline]})
    write_json(
        data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []}
    )
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(
        data / "manifest.json",
        {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-28T00:00:00Z"},
    )
    outputs = base / "docs" / "design" / "docs" / "outputs.js"
    outputs.parent.mkdir(parents=True)
    outputs.write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")
    for relative in (MANIFEST, PROOF):
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / relative, target)
    return data


def scenario_3() -> None:
    module = load_verify_project()
    manifest = load_manifest()
    with tempfile.TemporaryDirectory(prefix="b023pkg3-") as tmp:
        base = pathlib.Path(tmp)
        data = build_fixture(base, load_json(PLAN))

        def coverage(document: dict, runs: list[dict]) -> tuple[bool, str]:
            receipt = {
                "schema": "scenario-runs/v1",
                "project": KEY,
                "snapshot": {"git_sha": SNAPSHOT_SHA},
                "source_sha": SOURCE_SHA,
                "scenario_files": {
                    relative: "sha256:" + hashlib.sha256((base / relative).read_bytes()).hexdigest()
                    for relative in (MANIFEST, PROOF)
                },
                "runs": runs,
            }
            write_json(base / f"docs/evidence/rework/{KEY}/scenario-runs.json", receipt)
            snapshot = module.Snapshot(data)
            snapshot.acceptance_manifest = document
            snapshot.acceptance_manifest_path = base / MANIFEST
            return module.check_scope_coverage(snapshot, KEY, {})

        runs = [
            {
                "id": row["id"],
                "command": row["command"],
                "status": "passed",
                "exit": 0,
                "scenario_keys": [row["id"]],
            }
            for row in manifest["scenario"]
        ]
        passed, detail = coverage(manifest, runs)
        if not passed or "2 baseline item(s)" not in detail or "1 @verify scenario(s)" not in detail:
            fail(f"B023PKG.3 coverage on the fixture returned {passed}: {detail}")
        dropped = copy.deepcopy(manifest)
        dropped["scope"] = [row for row in dropped["scope"] if row["id"] != "RQ-13"]
        passed, detail = coverage(dropped, runs)
        if passed or "requirement RQ-13" not in detail:
            fail(f"B023PKG.3 a dropped RQ-13 scope row was not refused by name: {detail}")
        passed, detail = coverage(manifest, [])
        if passed:
            fail(f"B023PKG.3 a receipt with no run was accepted: {detail}")
        failed_run = [dict(runs[0], status="failed", exit=1)]
        passed, detail = coverage(manifest, failed_run)
        if passed or SCENARIO not in detail:
            fail(f"B023PKG.3 a failed run was not refused naming {SCENARIO}: {detail}")
    print(
        "ok: B023PKG.3 check_scope_coverage passes on the synthetic approved baseline and refuses "
        "a dropped RQ-13 row, a missing run and a failed run"
    )


SCENARIOS = {"B023PKG.1": scenario_1, "B023PKG.2": scenario_2, "B023PKG.3": scenario_3}
for identifier, run in SCENARIOS.items():
    if ONLY in ("", identifier):
        run()
PY
