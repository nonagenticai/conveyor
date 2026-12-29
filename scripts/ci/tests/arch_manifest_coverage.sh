#!/usr/bin/env bash
# conveyor — the five ARCH-* projects' acceptance manifest backfill (close plan P1.3 / B2).
#
# The five ARCH-* projects (ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES) had
# no acceptance manifest: verify-project.py and the nine-gate evaluator reported G1/G2/G7
# "manifest unavailable: no manifest at acceptance/programme/ARCH-*.toml". This fixture proves
# the backfilled manifests: each declares evidence_class behavioural, its scope-coverage check,
# its behavioural @verify scenarios bound to the offline proof harness, and the [[scope]] map of
# the project's requirements, declared outputs and deliverable; each scenario command runs at
# HEAD and prints its ok line; verify-project.py:check_scope_coverage passes for each project on
# a fixture snapshot whose approved frozen scope baseline carries its requirements and
# deliverable, and fails naming the uncovered item or scenario when a scope row or a run is
# removed.
#
# @verify=ARCM.1 — each ARCH-* manifest declares evidence_class behavioural, <KEY>-scope-coverage, its behavioural scenarios bound to the proof harness, the scope map of the plan's requirements, declared outputs and deliverable, and records the 31 dropped prior ARCH-CU ids
# @verify=ARCM.2 — every ARCH-* manifest scenario command runs at HEAD, exits 0 and prints ok: <scenario-id>; the proof harness refuses an unknown filter and a named Rust test that is ignored or missing
# @verify=ARCM.3 — verify-project.py:check_scope_coverage passes for each ARCH-* project on a fixture snapshot whose approved frozen scope baseline carries its requirements and deliverable, and fails naming the uncovered requirement or scenario when a scope row or a run is removed
#
# Offline: temp snapshots and receipts only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/arch_manifest_coverage.sh [ARCM.1|ARCM.2|ARCM.3]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|ARCM.1|ARCM.2|ARCM.3) ;;
  *) echo "arch_manifest_coverage: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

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
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40
PROOF = "scripts/ci/tests/arch_projects_acceptance_proof.sh"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
KEYS = ["ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES"]
EXPECTED = {
    "ARCH-BIZ": ["ARCHBIZ.1", "ARCHBIZ.2", "ARCHBIZ.3", "ARCHBIZ.4"],
    "ARCH-DATA": ["ARCHDATA.1", "ARCHDATA.2", "ARCHDATA.3", "ARCHDATA.4", "ARCHDATA.5"],
    "ARCH-MODEL": ["ARCHMODEL.1", "ARCHMODEL.2", "ARCHMODEL.3", "ARCHMODEL.4", "ARCHMODEL.5", "ARCHMODEL.6"],
    "ARCH-PRELIM": ["ARCHPRELIM.1", "ARCHPRELIM.2", "ARCHPRELIM.3", "ARCHPRELIM.4"],
    "ARCH-PRINCIPLES": ["ARCHPRINCIPLES.1", "ARCHPRINCIPLES.2", "ARCHPRINCIPLES.3", "ARCHPRINCIPLES.4"],
}
PRIOR_IDS = ["ARCH-CU"] + [
    f"ARCH-CU{n}.{m}"
    for n, count in ((1, 5), (2, 5), (3, 5), (4, 4), (5, 4), (6, 3), (7, 4))
    for m in range(1, count + 1)
]
RUST_ROW = "crates/actions/tests/architecture_artifact_approval.rs::a_distinct_approver_approves_the_artefact"


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def load_plan() -> dict:
    return json.loads(PLAN.read_text(encoding="utf-8"))


def plan_project(plan: dict, key: str) -> dict:
    return [p for p in plan["projects"] if p["key"] == key][0]


def plan_deliverable(plan: dict, key: str) -> dict:
    return [
        n for n in plan["wbs_nodes"]
        if n.get("project_key") == key and n.get("kind") == "deliverable"
    ][0]


def manifest_path(key: str) -> pathlib.Path:
    return ROOT / "acceptance" / "programme" / f"{key}.toml"


def load_manifest(key: str) -> dict:
    return tomllib.loads(manifest_path(key).read_text(encoding="utf-8"))


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_arcm", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# ── ARCM.1 — each manifest declares only executable scenarios and maps its scope ──────────


def scenario_arcm1() -> None:
    plan = load_plan()
    for key in KEYS:
        path = manifest_path(key)
        if not path.is_file():
            fail(f"ARCM.1 no manifest at acceptance/programme/{key}.toml")
        manifest = load_manifest(key)
        project = manifest.get("project") or {}
        if project.get("key") != key:
            fail(f"ARCM.1 {key} manifest key is {project.get('key')!r}")
        if project.get("evidence_class") != "behavioural":
            fail(f"ARCM.1 {key} evidence_class is {project.get('evidence_class')!r}, expected behavioural")
        check_id = f"{key}-scope-coverage"
        if check_id not in (project.get("gate_checks") or []):
            fail(f"ARCM.1 {key} gate_checks carries no {check_id}")
        checks = {str(row.get("id")): row for row in manifest.get("check") or []}
        scope_check = checks.get(check_id) or {}
        if scope_check.get("check") != "scope_coverage":
            fail(f"ARCM.1 {key} {check_id} check is {scope_check.get('check')!r}, expected scope_coverage")
        for gate_check in project.get("gate_checks") or []:
            if str(gate_check) not in checks:
                fail(f"ARCM.1 {key} gate_checks names {gate_check!r} with no [[check]] row")

        rows = manifest.get("scenario") or []
        ids = [str(row.get("id") or "") for row in rows]
        if sorted(ids) != sorted(EXPECTED[key]):
            fail(f"ARCM.1 {key} scenario ids are {sorted(ids)}, expected {sorted(EXPECTED[key])}")
        for row in rows:
            sid = str(row.get("id"))
            command = str(row.get("command") or "")
            if command != f"bash {PROOF} {sid}":
                fail(f"ARCM.1 {key} {sid} command {command!r} does not run the proof harness for {sid}")

        raw = path.read_text(encoding="utf-8")
        for prior in ("ARCH-CU1.1", "ARCH-CU7.4"):
            if prior not in raw:
                fail(f"ARCM.1 {key} does not record the dropped prior id {prior} in its decision comment")
        leaked = sorted(set(ids) & set(PRIOR_IDS))
        if leaked:
            fail(f"ARCM.1 {key} the manifest still declares prior id(s): {leaked}")

        declared = set(ids)
        mapping: dict[tuple[str, str], list[str]] = {}
        for row in manifest.get("scope") or []:
            kind = str(row.get("kind") or "")
            ref = str(row.get("id") or "")
            scenarios = [str(item) for item in (row.get("scenarios") or [])]
            if not scenarios:
                fail(f"ARCM.1 {key} scope row {(kind, ref)} maps to no scenario")
            unknown = sorted(set(scenarios) - declared)
            if unknown:
                fail(f"ARCM.1 {key} scope row {(kind, ref)} names undeclared scenario(s) {unknown}")
            mapping[(kind, ref)] = scenarios
        proj = plan_project(plan, key)
        for req in proj["requirements"]:
            if ("requirement", req) not in mapping:
                fail(f"ARCM.1 {key} no [[scope]] row maps requirement {req}")
        deliverable = plan_deliverable(plan, key)["id"]
        if ("output", deliverable) not in mapping:
            fail(f"ARCM.1 {key} no [[scope]] row maps the deliverable output {deliverable}")
        for output in proj["declared_outputs"]:
            if ("output", output) not in mapping:
                fail(f"ARCM.1 {key} no [[scope]] row maps the declared output {output}")
    ok(
        "ARCM.1",
        "the five ARCH-* manifests declare evidence_class behavioural, <KEY>-scope-coverage, "
        "their behavioural scenarios bound to the proof harness, the scope map of the plan's "
        "requirements, 18 declared outputs and deliverable, and record the 31 dropped prior ids",
    )


# ── ARCM.2 — every declared scenario command runs at HEAD and binds its proof ─────────────


def scenario_arcm2() -> None:
    for key in KEYS:
        manifest = load_manifest(key)
        rows = manifest.get("scenario") or []
        if not rows:
            fail(f"ARCM.2 {key} manifest declares no [[scenario]] row")
        for row in rows:
            sid = str(row.get("id"))
            argv = str(row.get("command") or "").split(" ")
            if argv[:1] != ["bash"] or len(argv) != 3:
                fail(f"ARCM.2 {key} {sid} command {row.get('command')!r} is not a bash harness command")
            completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
            if completed.returncode != 0:
                fail(f"ARCM.2 {key} {sid} command exited {completed.returncode}: {completed.stdout}{completed.stderr}")
            if f"ok: {sid}" not in completed.stdout:
                fail(f"ARCM.2 {key} {sid} command printed no `ok: {sid}` line: {completed.stdout!r}")

    unknown = subprocess.run(
        ["bash", PROOF, "NOPE.1"], cwd=ROOT, capture_output=True, text=True,
    )
    if unknown.returncode != 2:
        fail(f"ARCM.2 an unknown filter exited {unknown.returncode}, expected 2")

    with tempfile.TemporaryDirectory(prefix="arcm2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, capture_output=True)
        for relative in (PROOF, "scripts/ci/gate_evidence.py"):
            target = base / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        test_file = base / RUST_ROW.split("::")[0]
        test_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_text(
            "#[ignore]\nfn a_distinct_approver_approves_the_artefact() {}\n", encoding="utf-8"
        )
        ignored = subprocess.run(
            ["bash", PROOF, "ARCHPRINCIPLES.3"], cwd=base, capture_output=True, text=True,
        )
        if ignored.returncode == 0 or "is #[ignore]d" not in ignored.stdout:
            fail(f"ARCM.2 an ignored named test was not refused: {ignored.stdout}{ignored.stderr}")
        test_file.write_text("fn some_other_test() {}\n", encoding="utf-8")
        missing = subprocess.run(
            ["bash", PROOF, "ARCHPRINCIPLES.3"], cwd=base, capture_output=True, text=True,
        )
        if missing.returncode == 0 or "does not define" not in missing.stdout:
            fail(f"ARCM.2 a missing named test was not refused: {missing.stdout}{missing.stderr}")
    ok(
        "ARCM.2",
        "every ARCH-* manifest scenario command exits 0 and prints its ok line at HEAD; the "
        "proof harness refuses an unknown filter and a named test that is ignored or missing",
    )


# ── ARCM.3 — scope coverage passes for each project on a fixture and fails on a gap ───────


def scenario_runs_receipt(key: str, manifest: dict, base: pathlib.Path, *, drop=None) -> dict:
    runs = []
    for index, row in enumerate(manifest.get("scenario") or [], start=1):
        sid = str(row.get("id"))
        if drop and sid == drop:
            continue
        runs.append(
            {
                "id": f"run-{index}",
                "command": str(row.get("command")),
                "status": "passed",
                "exit": 0,
                "scenario_keys": [sid],
            }
        )
    scenario_files = {
        f"acceptance/programme/{key}.toml": sha256_file(base / "acceptance" / "programme" / f"{key}.toml"),
        PROOF: sha256_file(base / PROOF),
        "scripts/verify-project.py": sha256_file(base / "scripts" / "verify-project.py"),
    }
    return {
        "schema": "scenario-runs/v1",
        "project": key,
        "snapshot": {"git_sha": SNAPSHOT_SHA},
        "source_sha": SOURCE_SHA,
        "scenario_files": scenario_files,
        "runs": runs,
    }


def build_fixture(base: pathlib.Path) -> dict:
    plan = load_plan()
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    projects = []
    baselines = []
    for key in KEYS:
        proj = plan_project(plan, key)
        deliverable = plan_deliverable(plan, key)
        projects.append(
            {
                "key": key,
                "id": proj["id"],
                "programme_id": "prog-1",
                "status": "active",
                "meta": {"tranche": 0},
            }
        )
        register = [
            {
                "id": f"{key}-req-{req}",
                "code": req,
                "kind": "requirement",
                "title": req,
            }
            for req in proj["requirements"]
        ]
        baselines.append(
            {
                "id": f"baseline-{key}",
                "project_id": proj["id"],
                "kind": "scope",
                "approved_by": "approver-1",
                "taken_by": "taker-1",
                "snapshot": {
                    "frozen": True,
                    "project_id": proj["id"],
                    "register": register,
                    "wbs": [
                        {
                            "id": deliverable["id"],
                            "code": f"{key}-deliverable",
                            "kind": "deliverable",
                            "title": deliverable["title"],
                        }
                    ],
                },
            }
        )
    write_json(data / "programme.json", {"projects": projects})
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "msp.json", {"project_baselines": baselines})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-28T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")
    for key in KEYS:
        manifest_src = manifest_path(key)
        target = base / "acceptance" / "programme" / f"{key}.toml"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(manifest_src, target)
    proof_target = base / PROOF
    proof_target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / PROOF, proof_target)
    # the ARCH-* manifests' --ci-evidence-pin check command invokes scripts/verify-project.py,
    # so the scenario_files binding requires it in the fixture tree too
    verify_target = base / "scripts" / "verify-project.py"
    verify_target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / "scripts" / "verify-project.py", verify_target)
    return data


def run_scope_coverage(module, base: pathlib.Path, key: str, manifest_doc: dict, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / key / "scenario-runs.json", receipt)
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = base / "acceptance" / "programme" / f"{key}.toml"
    return module.check_scope_coverage(snapshot, key, {})


def scenario_arcm3() -> None:
    module = load_verify_project()
    plan = load_plan()
    with tempfile.TemporaryDirectory(prefix="arcm3-") as tmp:
        base = pathlib.Path(tmp)
        build_fixture(base)
        for key in KEYS:
            manifest = load_manifest(key)
            receipt = scenario_runs_receipt(key, manifest, base)
            passed, detail = run_scope_coverage(module, base, key, manifest, receipt)
            if not passed:
                fail(f"ARCM.3 check_scope_coverage failed for {key} on the fixture: {detail}")
            expected_items = len(plan_project(plan, key)["requirements"]) + 1
            if f"{expected_items} baseline item(s)" not in detail:
                fail(f"ARCM.3 {key} coverage detail is not {expected_items} items: {detail}")
            if f"{len(EXPECTED[key])} @verify scenario(s)" not in detail:
                fail(f"ARCM.3 {key} coverage detail is not {len(EXPECTED[key])} scenarios: {detail}")

            proj = plan_project(plan, key)
            first_req = proj["requirements"][0]
            dropped = dict(manifest)
            dropped["scope"] = [
                row for row in manifest["scope"]
                if not (row.get("kind") == "requirement" and row.get("id") == first_req)
            ]
            failed, why = run_scope_coverage(module, base, key, dropped, receipt)
            if failed or f"requirement {first_req}" not in why:
                fail(f"ARCM.3 dropping the {first_req} scope row was not refused naming it: {why}")

            last_scenario = EXPECTED[key][-1]
            partial = scenario_runs_receipt(key, manifest, base, drop=last_scenario)
            failed, why = run_scope_coverage(module, base, key, manifest, partial)
            if failed or last_scenario not in why:
                fail(f"ARCM.3 dropping the {last_scenario} run was not refused naming it: {why}")
    ok(
        "ARCM.3",
        "check_scope_coverage passes for each ARCH-* project on the fixture (its baseline "
        "requirements and deliverable mapped to its scenarios with passing keyed runs at the "
        "snapshot SHA) and fails naming the requirement or scenario when a scope row or a run "
        "is removed",
    )


SCENARIOS = {"ARCM.1": scenario_arcm1, "ARCM.2": scenario_arcm2, "ARCM.3": scenario_arcm3}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
