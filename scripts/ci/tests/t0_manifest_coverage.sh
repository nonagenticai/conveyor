#!/usr/bin/env bash
# T0 (#4299) — the T0 acceptance manifest backfill (B2/P1.3) and the dropped meta scenarios
# (P2.1): the manifest declares its 12 svc and 7 T0MODEL behavioural @verify scenarios with an
# executable command bound to the named test, the [[scope]] map of T0's requirements, declared outputs and
# benefit B5, and verify-project.py:check_scope_coverage passes for T0 on a fixture snapshot.
#
# @verify=T0M.1 — the T0 manifest declares evidence_class behavioural, T0-scope-coverage, the 12 svc and 7 T0MODEL scenarios with commands naming their tests, the scope map, and no meta/audit id (the 13 dropped ids are recorded in the decision comment)
# @verify=T0M.2 — each manifest scenario command runs at HEAD and exits 0, and the proof harness prints ok: <scenario-id>; the harness refuses an unknown filter and a named test that is ignored or missing
# @verify=T0M.3 — verify-project.py:check_scope_coverage passes for T0 on a fixture snapshot whose approved frozen scope baseline carries RQ-01, RQ-05, RQ-11, the deliverable output and B5, and fails naming the uncovered item or scenario when a scope row or a run is removed
#
# Offline: temp snapshots and receipts only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/t0_manifest_coverage.sh [T0M.1|T0M.2|T0M.3]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|T0M.1|T0M.2|T0M.3) ;;
  *) echo "t0_manifest_coverage: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40
T0_ID = "01a1d039-0d32-7734-98da-fb7f1e2386c7"
DELIVERABLE = "01a1ff47-4f70-70cd-add0-59feb9b25955"
BENEFIT_ID = "01a1e9df-1e42-7199-87e1-23c577c62f8e"
MANIFEST = ROOT / "acceptance" / "programme" / "T0.toml"
PROOF = "scripts/ci/tests/t0_model_contracts_proof.sh"
SVC_IDS = [
    "svc-10.1", "svc-10.2", "svc-10.3", "svc-10.4",
    "svc-11.1", "svc-11.2", "svc-11.3", "svc-11.4",
    "svc-12.1", "svc-12.2", "svc-12.3", "svc-12.4",
]
MODEL_IDS = [f"T0MODEL.{number}" for number in range(1, 8)]
ONE_STORE = "scripts/ci/tests/test_one_store.py"
META_IDS = [
    "T0.1", "T0.2", "T0.3", "T0-CLAIM.1", "T0-CLAIM.2",
    "T0-GATE.1", "T0-GATE.2", "T0-GATE.3", "T0-LIVE.1",
    "T0-REC.1", "T0-REC.2", "T0-REC.3", "T0-REC.4",
]
DECLARED_OUTPUTS = [
    "T0:project-brief", "T0:evidence", "T0:inception-analysis", "T0:architecture-analysis",
    "T0:architecture-design", "T0:architecture-artifact", "T0:statement-of-architecture-work",
    "T0:delivery-contract", "T0:compliance-review", "T0:project-wbs", "T0:project-baseline",
    "T0:project-registers", "T0:change-control", "T0:user-stories", "T0:acceptance-criteria",
    "T0:definition-of-ready", "T0:definition-of-done", "T0:closure-review",
]


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_t0m", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_manifest():
    return tomllib.loads(MANIFEST.read_text(encoding="utf-8"))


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


# ── T0M.1 — the manifest declares only executable scenarios and maps its scope ─────────────


def scenario_t0m1() -> None:
    manifest = load_manifest()
    project = manifest.get("project") or {}
    if project.get("evidence_class") != "behavioural":
        fail(f"T0M.1 evidence_class is {project.get('evidence_class')!r}, expected behavioural")
    if "T0-scope-coverage" not in (project.get("gate_checks") or []):
        fail("T0M.1 gate_checks carries no T0-scope-coverage")
    checks = {str(row.get("id")): row for row in manifest.get("check") or []}
    scope_check = checks.get("T0-scope-coverage") or {}
    if scope_check.get("check") != "scope_coverage":
        fail(f"T0M.1 T0-scope-coverage check is {scope_check.get('check')!r}, expected scope_coverage")

    rows = manifest.get("scenario") or []
    ids = [str(row.get("id") or "") for row in rows]
    if sorted(ids) != sorted(SVC_IDS + MODEL_IDS):
        fail(f"T0M.1 scenario ids are {sorted(ids)}, expected the 12 svc ids and T0MODEL.1-7")
    leaked = sorted(set(ids) & set(META_IDS))
    if leaked:
        fail(f"T0M.1 the manifest still declares meta/audit id(s): {leaked}")
    for row in rows:
        sid = str(row.get("id"))
        command = str(row.get("command") or "")
        if sid == "T0MODEL.7":
            if command != f"python3 -I {ONE_STORE}":
                fail(f"T0M.1 {sid} command {command!r} does not run {ONE_STORE}")
            continue
        if not re.match(rf"bash {re.escape(PROOF)} (crates|apps)/\w+/tests/", command):
            fail(f"T0M.1 {sid} command {command!r} does not run the proof harness on a Rust test")
        ref = command.rsplit(" ", 1)[-1]
        if "::" not in ref:
            fail(f"T0M.1 {sid} command {command!r} names no Rust test <file>::<fn>")
        file, fn = ref.split("::", 1)
        if not (ROOT / file).is_file():
            fail(f"T0M.1 {sid} names missing Rust test file {file}")
        if fn not in (ROOT / PROOF).read_text(encoding="utf-8"):
            fail(f"T0M.1 {sid} names Rust test {ref} the proof harness does not bind")

    declared = set(ids)
    scope_rows = manifest.get("scope") or []
    mapping: dict[tuple[str, str], list[str]] = {}
    for row in scope_rows:
        key = (str(row.get("kind") or ""), str(row.get("id") or ""))
        scenarios = row.get("scenarios") or []
        if not scenarios:
            fail(f"T0M.1 scope row {key} maps to no scenario")
        unknown = sorted(set(scenarios) - declared)
        if unknown:
            fail(f"T0M.1 scope row {key} names undeclared scenario(s) {unknown}")
        mapping[key] = list(scenarios)
    for ref in ("RQ-01", "RQ-05", "RQ-11"):
        if ("requirement", ref) not in mapping:
            fail(f"T0M.1 no [[scope]] row maps requirement {ref}")
    if ("benefit", "B5") not in mapping:
        fail("T0M.1 no [[scope]] row maps benefit B5")
    if ("output", DELIVERABLE) not in mapping:
        fail(f"T0M.1 no [[scope]] row maps the deliverable output {DELIVERABLE}")
    for output in DECLARED_OUTPUTS:
        if ("output", output) not in mapping:
            fail(f"T0M.1 no [[scope]] row maps the declared output {output}")

    raw = MANIFEST.read_text(encoding="utf-8")
    for meta in META_IDS:
        if meta not in raw:
            fail(f"T0M.1 the dropped meta id {meta} is not recorded in the decision comment")
    ok(
        "T0M.1",
        "the T0 manifest declares evidence_class behavioural, T0-scope-coverage, the 12 svc "
        "and 7 T0MODEL scenarios with commands naming their tests, the scope map of RQ-01/RQ-05/RQ-11, "
        "the declared outputs and B5, and records the 13 dropped meta/audit ids",
    )


# ── T0M.2 — every declared scenario command runs at HEAD and binds its Rust test ──────────


def scenario_t0m2() -> None:
    manifest = load_manifest()
    rows = manifest.get("scenario") or []
    if not rows:
        fail("T0M.2 the T0 manifest declares no [[scenario]] row")
    for row in rows:
        sid = str(row.get("id"))
        argv = str(row.get("command") or "").split(" ")
        harness = argv[:1] == ["bash"]
        if len(argv) != 3 or not (harness or argv[:2] == ["python3", "-I"]):
            fail(f"T0M.2 {sid} command {row.get('command')!r} is no bash harness or python3 -I command")
        completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
        if completed.returncode != 0:
            fail(f"T0M.2 {sid} command exited {completed.returncode}: {completed.stdout}{completed.stderr}")
        if harness and f"ok: {sid}" not in completed.stdout:
            fail(f"T0M.2 {sid} command printed no `ok: {sid}` line: {completed.stdout!r}")

    unknown = subprocess.run(
        ["bash", PROOF, "crates/actions/tests/nope.rs::nope"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if unknown.returncode != 2:
        fail(f"T0M.2 an unknown filter exited {unknown.returncode}, expected 2")

    with tempfile.TemporaryDirectory(prefix="t0m2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, capture_output=True)
        for relative in (
            PROOF,
            "scripts/ci/gate_evidence.py",
            "docs/plans/architecture/services/AS-10-board-and-card.md",
        ):
            target = base / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        test_file = base / "crates" / "actions" / "tests" / "board.rs"
        test_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_text(
            "#[ignore]\nfn the_twelve_board_actions_work_over_http() {}\n", encoding="utf-8"
        )
        ignored = subprocess.run(
            ["bash", PROOF, "crates/actions/tests/board.rs::the_twelve_board_actions_work_over_http"],
            cwd=base, capture_output=True, text=True,
        )
        if ignored.returncode == 0 or "is #[ignore]d" not in ignored.stdout:
            fail(f"T0M.2 an ignored named test was not refused: {ignored.stdout}{ignored.stderr}")
        test_file.write_text("fn some_other_test() {}\n", encoding="utf-8")
        missing = subprocess.run(
            ["bash", PROOF, "crates/actions/tests/board.rs::the_twelve_board_actions_work_over_http"],
            cwd=base, capture_output=True, text=True,
        )
        if missing.returncode == 0 or "does not define" not in missing.stdout:
            fail(f"T0M.2 a missing named test was not refused: {missing.stdout}{missing.stderr}")
    ok(
        "T0M.2",
        "each manifest scenario command exits 0 at HEAD and each harness prints its ok line; the "
        "harness refuses an unknown filter and a named test that is ignored or missing",
    )


# ── T0M.3 — scope coverage passes for T0 on a fixture and fails on a gap ──────────────────


def scenario_runs_receipt(manifest: dict, manifest_text: str, base: pathlib.Path, *, drop=None):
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
        "acceptance/programme/T0.toml": sha256_file(base / "acceptance" / "programme" / "T0.toml"),
    }
    for relative in (
        "scripts/programme-record.py",
        "scripts/check-t0-ad-gate.py",
        "scripts/verify-project.py",
        PROOF,
        ONE_STORE,
    ):
        scenario_files[relative] = sha256_file(base / relative)
    return {
        "schema": "scenario-runs/v1",
        "project": "T0",
        "snapshot": {"git_sha": SNAPSHOT_SHA},
        "source_sha": SOURCE_SHA,
        "scenario_files": scenario_files,
        "runs": runs,
    }


def build_fixture(base: pathlib.Path) -> tuple[pathlib.Path, pathlib.Path]:
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    write_json(
        data / "programme.json",
        {
            "projects": [
                {
                    "key": "T0",
                    "id": T0_ID,
                    "programme_id": "prog-1",
                    "status": "active",
                    "meta": {"tranche": 0},
                }
            ]
        },
    )
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(
        data / "msp.json",
        {
            "project_baselines": [
                {
                    "id": "baseline-t0",
                    "project_id": T0_ID,
                    "kind": "scope",
                    "approved_by": "approver-1",
                    "taken_by": "taker-1",
                    "snapshot": {
                        "frozen": True,
                        "project_id": T0_ID,
                        "register": [
                            {"id": "req-01", "code": "RQ-01", "kind": "requirement", "title": "Delivery-item standard (D69)"},
                            {"id": "req-05", "code": "RQ-05", "kind": "requirement", "title": "Decision ladder enforcement"},
                            {"id": "req-11", "code": "RQ-11", "kind": "requirement", "title": "Three interaction surfaces only"},
                            {"id": BENEFIT_ID, "code": "B5", "kind": "benefit", "title": "One model store"},
                        ],
                        "wbs": [
                            {
                                "id": DELIVERABLE,
                                "code": "T0-deliverable",
                                "kind": "deliverable",
                                "title": "The T0 model and contracts deliverable",
                            }
                        ],
                    },
                }
            ]
        },
    )
    write_json(data / "artefacts.json", {"documents": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-27T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")

    manifest_path = base / "acceptance" / "programme" / "T0.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(MANIFEST, manifest_path)
    for relative in (
        "scripts/programme-record.py",
        "scripts/check-t0-ad-gate.py",
        "scripts/verify-project.py",
        PROOF,
        ONE_STORE,
    ):
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / relative, target)
    return data, manifest_path


def run_scope_coverage(base: pathlib.Path, manifest_doc: dict, manifest_path: pathlib.Path, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / "T0" / "scenario-runs.json", receipt)
    module = load_verify_project()
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = manifest_path
    return module.check_scope_coverage(snapshot, "T0", {})


def scenario_t0m3() -> None:
    manifest = load_manifest()
    with tempfile.TemporaryDirectory(prefix="t0m3-") as tmp:
        base = pathlib.Path(tmp)
        _data, manifest_path = build_fixture(base)
        receipt = scenario_runs_receipt(manifest, manifest_path.read_text(encoding="utf-8"), base)
        passed, detail = run_scope_coverage(base, manifest, manifest_path, receipt)
        if not passed:
            fail(f"T0M.3 check_scope_coverage failed for T0 on the fixture: {detail}")
        if "5 baseline item(s)" not in detail or "19 @verify scenario(s)" not in detail:
            fail(f"T0M.3 the coverage detail is not the expected 5 items / 19 scenarios: {detail}")

        dropped = dict(manifest)
        dropped["scope"] = [
            row for row in manifest["scope"]
            if not (row.get("kind") == "benefit" and row.get("id") == "B5")
        ]
        failed, why = run_scope_coverage(base, dropped, manifest_path, receipt)
        if failed or "benefit B5" not in why:
            fail(f"T0M.3 dropping the B5 scope row was not refused naming benefit B5: {why}")

        partial = scenario_runs_receipt(
            manifest, manifest_path.read_text(encoding="utf-8"), base, drop="svc-12.4"
        )
        failed, why = run_scope_coverage(base, manifest, manifest_path, partial)
        if failed or "svc-12.4" not in why:
            fail(f"T0M.3 dropping the svc-12.4 run was not refused naming svc-12.4: {why}")
    ok(
        "T0M.3",
        "check_scope_coverage passes for T0 on the fixture (5 baseline items mapped to 19 "
        "scenarios, 19 passing keyed runs at the snapshot SHA) and fails naming benefit B5 or "
        "svc-12.4 when a scope row or a run is removed",
    )


SCENARIOS = {"T0M.1": scenario_t0m1, "T0M.2": scenario_t0m2, "T0M.3": scenario_t0m3}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
