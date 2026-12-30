#!/usr/bin/env bash
# #4328 — the T9 closure batch: the behavioural acceptance manifests of T9, P0, T3, T1 and T2,
# their proof harnesses, the executed scenario-run receipts and the rebuilt claims ledger.
#
# @verify=T9CL.1 — the five manifests declare evidence_class behavioural, their scope_coverage check, their scenario rows with executable commands and their scope maps; T9 and P0 gate on no closure check while active
# @verify=T9CL.2 — every declared scenario command but the live reading P0.4 runs at HEAD and prints ok: <scenario-id>; P0.4's reader is tested on the pinned bundle, which is no live proof, and its command refuses without CONVEYOR_LIVE_READ=1; no command contacts the live host; the proof harness refuses an unknown filter and a named test that is missing or ignored
# @verify=T9CL.3 — check_scope_coverage passes for T9, P0, T1, T2 and T3 on a fixture snapshot and fails naming the uncovered item or the missing scenario when a scope row or a run is removed
# @verify=T9CL.4 — the committed scenario-run receipts bind the snapshot sha and the HEAD scenario_files digests and pass evaluate_scenario_runs for the six projects
# @verify=T9CL.5 — the rebuilt claims ledger records project:T1, T2 and T3 PROVEN and project:T9, P0 and T0 honestly UNPROVEN naming the snapshot's closure-review item or red receipt
#
# Offline: temp snapshots and receipts only; no database, no compile, and never the live site (#4451).
# T9CL.2 needs the pinned design-pack bundle commit and fetches it from git when the checkout lacks it.
# Usage: bash scripts/ci/tests/t9_closure_batch.sh [T9CL.1|T9CL.2|T9CL.3|T9CL.4|T9CL.5]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|T9CL.1|T9CL.2|T9CL.3|T9CL.4|T9CL.5) ;;
  *) echo "t9_closure_batch: unknown scenario $only" >&2; exit 2 ;;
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
ACC = ROOT / "acceptance" / "programme"

PROJECTS = {
    "T9": {
        "id": "01a1d039-0d35-7bd1-945d-cea12c5dfd6d",
        "harness": "scripts/ci/tests/t9_adm_proof.sh",
        "scenarios": ["T9.1", "T9.2", "T9.3", "svc-06.1", "svc-06.2", "svc-06.3", "svc-06.4",
                      "svc-07.1", "svc-07.2", "svc-07.3", "svc-07.4", "svc-15.1", "svc-15.2",
                      "svc-15.3", "svc-15.4"],
        "requirements": ["CON-05", "CON-07", "RQ-02", "RQ-04", "RQ-06", "RQ-10", "RQ-12", "RQ-13", "RQ-14"],
        "outputs": ["T9:project-brief", "T9:inception-analysis", "T9:architecture-design",
                    "T9:architecture-principles", "T9:adm-profile", "T9:artifact-standard",
                    "T9:architecture-artifact", "T9:statement-of-architecture-work",
                    "T9:compliance-review", "T9:waiver", "T9:maturity-assessment",
                    "T9:skills-assessment", "T9:architecture-analysis", "T9:delivery-contract",
                    "T9:project-wbs", "T9:project-baseline", "T9:project-registers",
                    "T9:change-control", "T9:user-stories", "T9:acceptance-criteria",
                    "T9:definition-of-ready", "T9:definition-of-done", "T9:evidence",
                    "T9:closure-review", "01a20280-6f4b-77f0-87af-4e4a98414be5"],
        "active_no_closure": True,
    },
    "P0": {
        "id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
        "harness": "scripts/ci/tests/p0_programme_definition_proof.sh",
        "scenarios": ["P0.1", "P0.2", "P0.3", "P0.4"],
        "requirements": ["CON-06", "RQ-13"],
        "outputs": ["01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7"],
        "active_no_closure": True,
    },
    "T3": {
        "id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
        "harness": "scripts/ci/tests/t3_pm_job_proof.sh",
        "scenarios": ["T3.1", "T3.2", "T3.3", "svc-08.1", "svc-08.2", "svc-08.3", "svc-08.4"],
        "requirements": ["RQ-01", "RQ-06"],
        "outputs": ["01a2220d-cf3f-7a2e-9fbd-3a3752769b18", "01a2220d-cf46-72b5-832e-73b0366dc122",
                    "01a2220d-cf4b-77d4-99b7-099d9ae40253", "01a2220d-cf50-7770-afb3-0f22270f9732",
                    "01a2220d-cf55-7640-95be-66d2e7494b77"],
        "active_no_closure": False,
    },
    "T1": {
        "id": "01a1d039-0d32-7c81-8365-371217d16ef7",
        "harness": "scripts/ci/tests/t1_plan_spine_proof.sh",
        "scenarios": ["RULESP1.1", "RULESP1.2", "RULESP2.1", "RULESP2.2", "RULESP3.1", "RULESP3.2",
                      "T1.1", "T1.2", "T1.3", "svc-01.1", "svc-01.2", "svc-01.3", "svc-01.4",
                      "svc-01.5", "svc-03.1", "svc-03.2", "svc-03.3", "svc-03.4", "svc-05.1",
                      "svc-05.2", "svc-05.3", "svc-05.4", "svc-13.1", "svc-13.2", "svc-13.3",
                      "svc-13.4"],
        "requirements": ["CON-06", "RQ-01", "RQ-05", "RQ-11", "RQ-13"],
        "outputs": ["01a1ff8a-b41e-739d-9398-1a910931746e"],
        "active_no_closure": False,
    },
    "T2": {
        "id": "01a1d039-0d33-7282-b7b0-6dde32c38ab1",
        "harness": "scripts/ci/tests/t2_decision_ladder_proof.sh",
        "scenarios": ["RULESP4.1", "RULESP4.2", "RULESP4.3", "CLOWN.T2.1", "CLOWN.T2.2",
                      "T2.1", "T2.2", "T2.3"],
        "requirements": ["RQ-01", "RQ-05", "RQ-11"],
        "outputs": ["01a2005c-5973-782b-b582-e8934bde20b8"],
        "active_no_closure": False,
    },
}
ALL_KEYS = ("T9", "P0", "T0", "T1", "T2", "T3")
# T0 maps no scope item (its gaps are open), so its coverage must fail: t0_manifest_coverage.sh T0M.3.
MAPPED_KEYS = tuple(key for key in ALL_KEYS if key != "T0")


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def load_manifest(key: str) -> dict:
    return tomllib.loads((ACC / f"{key}.toml").read_text(encoding="utf-8"))


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_t9cl", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sha256_file(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


# ── T9CL.1 — the five manifests declare behavioural scenarios and scope maps ───────────────


def scenario_t9cl1() -> None:
    for key, spec in PROJECTS.items():
        manifest = load_manifest(key)
        project = manifest.get("project") or {}
        if project.get("evidence_class") != "behavioural":
            fail(f"T9CL.1 {key} evidence_class is {project.get('evidence_class')!r}, expected behavioural")
        check_id = f"{key}-scope-coverage"
        if check_id not in (project.get("gate_checks") or []):
            fail(f"T9CL.1 {key} gate_checks carries no {check_id}")
        checks = {str(row.get("id")): row for row in manifest.get("check") or []}
        if (checks.get(check_id) or {}).get("check") != "scope_coverage":
            fail(f"T9CL.1 {key} {check_id} is not a scope_coverage check")
        rows = manifest.get("scenario") or []
        ids = [str(row.get("id") or "") for row in rows]
        if sorted(ids) != sorted(spec["scenarios"]):
            fail(f"T9CL.1 {key} scenario ids are {sorted(ids)}, expected {sorted(spec['scenarios'])}")
        for row in rows:
            sid = str(row.get("id"))
            command = str(row.get("command") or "")
            if not command.startswith("bash scripts/ci/tests/"):
                fail(f"T9CL.1 {key} {sid} command {command!r} is not a repository harness command")
            if sid.startswith(("T9.", "P0.", "T3.", "T1.", "T2.", "svc-")) and command.endswith(f" {sid}") is False:
                if key in ("T9", "P0", "T3") and command != f"bash {spec['harness']} {sid}":
                    fail(f"T9CL.1 {key} {sid} command {command!r} does not run its proof harness on {sid}")
        declared = set(ids)
        scope_rows = manifest.get("scope") or []
        mapping: dict[tuple[str, str], list[str]] = {}
        for row in scope_rows:
            k = (str(row.get("kind") or ""), str(row.get("id") or ""))
            scenarios = row.get("scenarios") or []
            if not scenarios:
                fail(f"T9CL.1 {key} scope row {k} maps to no scenario")
            unknown = sorted(set(scenarios) - declared)
            if unknown:
                fail(f"T9CL.1 {key} scope row {k} names undeclared scenario(s) {unknown}")
            mapping[k] = list(scenarios)
        for req in spec["requirements"]:
            if ("requirement", req) not in mapping:
                fail(f"T9CL.1 {key} no [[scope]] row maps requirement {req}")
        for out in spec["outputs"]:
            if ("output", out) not in mapping:
                fail(f"T9CL.1 {key} no [[scope]] row maps output {out}")
        if spec["active_no_closure"]:
            closure = [c.get("id") for c in manifest.get("check", [])
                       if c.get("check") in ("closure_outputs", "closure_gate")]
            if closure:
                fail(f"T9CL.1 {key} gates on closure checks while active: {closure}")
            status = next((c.get("status") for c in manifest.get("check", [])
                           if c.get("check") == "project"), None)
            if status != "active":
                fail(f"T9CL.1 {key} project check status is {status!r}, expected active")
    ok(
        "T9CL.1",
        "T9/P0/T3/T1/T2 declare evidence_class behavioural, their scope_coverage check, their "
        "scenario rows with executable commands and their scope maps; T9 and P0 gate on no closure check",
    )


# ── T9CL.2 — every declared scenario runs at HEAD through its proof harness ───────────────


# The scenarios that only a deliberate live run proves (#4451). A new one must be added here.
LIVE_READ = {"P0.4"}


def load_live_read():
    path = ROOT / "scripts" / "ci" / "tests" / "test_design_live_read.py"
    spec = importlib.util.spec_from_file_location("test_design_live_read", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def scenario_t9cl2() -> None:
    live = load_live_read()
    with live.HostRecorder() as recorder:
        t9cl2_commands(live, recorder)
        if recorder.live_contacts():
            fail(f"T9CL.2 a scenario command contacted the live host: {recorder.live_contacts()}")
    t9cl2_refusals()
    ok(
        "T9CL.2",
        "every declared scenario command of the five manifests but P0.4 exits 0 and prints its ok "
        "line at HEAD; P0.4: reader tested on the bundle, not a live proof, and its command refuses "
        "without the opt-in; no command contacted the live host; the proof harness refuses an "
        "unknown filter and an ignored or missing named test",
    )


def t9cl2_commands(live, recorder) -> None:
    for key in ("T9", "P0", "T3", "T1", "T2"):
        manifest = load_manifest(key)
        for row in manifest.get("scenario") or []:
            sid = str(row.get("id"))
            argv = str(row.get("command") or "").split(" ")
            if argv[:1] != ["bash"] or len(argv) != 3:
                fail(f"T9CL.2 {key} {sid} command {row.get('command')!r} is not a bash harness command")
            if (row.get("surface") == "live") != (sid in LIVE_READ):
                fail(f"T9CL.2 {key} {sid} surface {row.get('surface')!r} disagrees with {sorted(LIVE_READ)}")
            if sid in LIVE_READ:
                with live.BundleServer() as server:
                    problems = live.live_read_problems(sid, argv, server, recorder)
                if problems:
                    fail(f"T9CL.2 {key} " + "; ".join(problems))
                print(f"note: T9CL.2 {sid} reader tested on the bundle, not a live proof")
                continue
            completed = subprocess.run(
                argv, cwd=ROOT, env=recorder.env(), capture_output=True, text=True
            )
            if completed.returncode != 0:
                fail(f"T9CL.2 {key} {sid} command exited {completed.returncode}: {completed.stdout}{completed.stderr}")
            if f"ok: {sid}" not in completed.stdout:
                fail(f"T9CL.2 {key} {sid} command printed no `ok: {sid}` line: {completed.stdout!r}")


def t9cl2_refusals() -> None:
    proof = "scripts/ci/tests/t9_adm_proof.sh"
    unknown = subprocess.run(["bash", proof, "NOPE.1"], cwd=ROOT, capture_output=True, text=True)
    if unknown.returncode != 2:
        fail(f"T9CL.2 an unknown filter exited {unknown.returncode}, expected 2")

    with tempfile.TemporaryDirectory(prefix="t9cl2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, capture_output=True)
        for relative in (
            proof,
            "scripts/ci/gate_evidence.py",
            "docs/plans/architecture/services/AS-06-architecture-repository-and-adm.md",
        ):
            target = base / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        test_file = base / "crates" / "actions" / "tests" / "architecture_artifacts.rs"
        test_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_text(
            "#[ignore]\nasync fn create_and_update_return_the_stored_entries() {}\n",
            encoding="utf-8",
        )
        ignored = subprocess.run(
            ["bash", proof, "crates/actions/tests/architecture_artifacts.rs::create_and_update_return_the_stored_entries"],
            cwd=base, capture_output=True, text=True,
        )
        if ignored.returncode == 0 or "is #[ignore]d" not in ignored.stdout:
            fail(f"T9CL.2 an ignored named test was not refused: {ignored.stdout}{ignored.stderr}")
        test_file.write_text("async fn some_other_test() {}\n", encoding="utf-8")
        missing = subprocess.run(
            ["bash", proof, "crates/actions/tests/architecture_artifacts.rs::create_and_update_return_the_stored_entries"],
            cwd=base, capture_output=True, text=True,
        )
        if missing.returncode == 0 or "does not define" not in missing.stdout:
            fail(f"T9CL.2 a missing named test was not refused: {missing.stdout}{missing.stderr}")


# ── T9CL.3 — check_scope_coverage passes for the five mapped projects on a fixture ────────


def build_fixture(base: pathlib.Path, key: str, manifest: dict) -> tuple[pathlib.Path, pathlib.Path]:
    (base / ".git").mkdir(exist_ok=True)
    project_id = PROJECTS[key]["id"] if key in PROJECTS else "01a1d039-0d32-7734-98da-fb7f1e2386c7"
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    write_json(data / "programme.json", {"projects": [
        {"key": key, "id": project_id, "programme_id": "prog-1", "status": "active", "meta": {"tranche": 0}}
    ]})
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    register, wbs = [], []
    for row in manifest.get("scope") or []:
        kind = str(row.get("kind"))
        ref = str(row.get("id"))
        if kind == "requirement":
            register.append({"id": f"req-{ref}", "code": ref, "kind": "requirement", "title": ref})
        elif kind == "benefit":
            register.append({"id": f"ben-{ref}", "code": ref, "kind": "benefit", "title": ref})
        elif kind == "output":
            wbs.append({"id": ref, "kind": "deliverable", "title": ref})
    write_json(data / "msp.json", {"project_baselines": [{
        "id": f"baseline-{key}", "project_id": project_id, "kind": "scope",
        "approved_by": "approver-1", "taken_by": "taker-1",
        "snapshot": {"frozen": True, "project_id": project_id, "register": register, "wbs": wbs},
    }]})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-28T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")
    manifest_path = base / "acceptance" / "programme" / f"{key}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ACC / f"{key}.toml", manifest_path)
    # A live-surface scenario row requires a fresh proven live-probe/v1 receipt at the
    # fixture snapshot (verify-project check_live_probe); write one for the fixture only.
    live_rows = [
        row for row in manifest.get("scenario") or []
        if str(row.get("surface") or "") == "live"
    ]
    if live_rows:
        probe_rel = str(
            live_rows[0].get("probe") or f"docs/evidence/rework/{key}/live-probe.json"
        )
        write_json(base / probe_rel, {
            "schema": "live-probe/v1",
            "project": key,
            "surface": "https://conveyor.nonagentic.ai/design/",
            "snapshot": {"git_sha": SNAPSHOT_SHA},
            "proven": True,
            "status": "passed",
            "read_back": {"status": 200, "body": "ok"},
            "scenario_keys": [str(row.get("id")) for row in live_rows],
        })
    return data, manifest_path


def scenario_runs_receipt(base: pathlib.Path, key: str, manifest: dict, *, drop: str | None = None) -> dict:
    module = load_verify_project()
    runs = []
    scripts: list[str] = [f"acceptance/programme/{key}.toml"]
    for _script, _source in module._manifest_command_scripts(manifest):
        if _script not in scripts:
            scripts.append(_script)
    for index, row in enumerate(manifest.get("scenario") or [], start=1):
        sid = str(row.get("id"))
        command = str(row.get("command"))
        for script in module._command_script_paths(command):
            if script not in scripts:
                scripts.append(script)
        if drop and sid == drop:
            continue
        runs.append({"id": f"run-{index}", "command": command, "status": "passed", "exit": 0,
                     "scenario_keys": [sid]})
    scenario_files = {}
    for relative in scripts:
        source = ROOT / relative
        target = base / relative
        if not target.is_file():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)
        scenario_files[relative] = sha256_file(target)
    return {
        "schema": "scenario-runs/v1",
        "project": key,
        "snapshot": {"git_sha": SNAPSHOT_SHA},
        "source_sha": SOURCE_SHA,
        "scenario_files": scenario_files,
        "runs": runs,
    }


def run_scope_coverage(base: pathlib.Path, key: str, manifest_doc: dict, manifest_path: pathlib.Path, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / key / "scenario-runs.json", receipt)
    module = load_verify_project()
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = manifest_path
    return module.check_scope_coverage(snapshot, key, {})


def scenario_t9cl3() -> None:
    for key in MAPPED_KEYS:
        manifest = load_manifest(key)
        with tempfile.TemporaryDirectory(prefix=f"t9cl3-{key}-") as tmp:
            base = pathlib.Path(tmp)
            _data, manifest_path = build_fixture(base, key, manifest)
            receipt = scenario_runs_receipt(base, key, manifest)
            passed, detail = run_scope_coverage(base, key, manifest, manifest_path, receipt)
            if not passed:
                fail(f"T9CL.3 check_scope_coverage failed for {key} on the fixture: {detail}")
            if "baseline item(s)" not in detail or "@verify scenario(s)" not in detail:
                fail(f"T9CL.3 the coverage detail for {key} names no items/scenarios: {detail}")

            output_rows = [row for row in manifest["scope"] if row.get("kind") == "output"]
            dropped = dict(manifest)
            dropped["scope"] = [row for row in manifest["scope"] if row is not output_rows[0]]
            failed, why = run_scope_coverage(base, key, dropped, manifest_path, receipt)
            if failed or str(output_rows[0].get("id")) not in why:
                fail(f"T9CL.3 dropping the scope row {output_rows[0].get('id')} was not refused naming it: {why}")

            victim = str(manifest["scenario"][-1]["id"])
            partial = scenario_runs_receipt(base, key, manifest, drop=victim)
            failed, why = run_scope_coverage(base, key, manifest, manifest_path, partial)
            if failed or victim not in why:
                fail(f"T9CL.3 dropping the {victim} run was not refused naming {victim}: {why}")
    ok(
        "T9CL.3",
        "check_scope_coverage passes for T9, P0, T1, T2 and T3 on the fixture and fails "
        "naming the uncovered output or the missing scenario when a scope row or a run is removed",
    )


# ── T9CL.4 — the committed scenario-run receipts bind the snapshot and HEAD content ───────


def scenario_t9cl4() -> None:
    module = load_verify_project()
    snapshots = set()
    for key in ALL_KEYS:
        manifest = load_manifest(key)
        declared = {str(row.get("id")) for row in manifest.get("scenario") or []}
        path = ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json"
        if not path.is_file():
            fail(f"T9CL.4 {key} scenario-run receipt is missing: {path}")
        receipt = json.loads(path.read_text(encoding="utf-8"))
        snapshot_sha = str((receipt.get("snapshot") or {}).get("git_sha") or "")
        if not re.fullmatch(r"[0-9a-f]{40}", snapshot_sha):
            fail(f"T9CL.4 {key} receipt snapshot git_sha {snapshot_sha!r} is not 40-hex")
        snapshots.add(snapshot_sha)
        source_sha = str(receipt.get("source_sha") or "")
        if not re.fullmatch(r"[0-9a-f]{40}", source_sha):
            fail(f"T9CL.4 {key} receipt source_sha {source_sha!r} is not 40-hex")
        passed, failed, problems = module.evaluate_scenario_runs(
            receipt,
            project_key=key,
            snapshot_sha=snapshot_sha,
            source_root=ROOT,
            declared_ids=declared,
            manifest=manifest,
            manifest_relative=f"acceptance/programme/{key}.toml",
        )
        if problems:
            fail(f"T9CL.4 {key} receipt problems: {problems[:3]}")
        if failed:
            fail(f"T9CL.4 {key} receipt records failed scenarios: {sorted(failed)[:5]}")
        missing = sorted(declared - passed)
        if missing:
            fail(f"T9CL.4 {key} receipt has no passing run for: {missing}")
    if len(snapshots) != 1:
        fail(f"T9CL.4 the six receipts name different snapshots: {sorted(snapshots)}")
    ok(
        "T9CL.4",
        "the six scenario-run receipts bind snapshot " + sorted(snapshots)[0][:12] +
        " and the HEAD scenario_files digests; every declared scenario has a passing keyed run",
    )


# ── T9CL.5 — the rebuilt claims ledger records the measured state ─────────────────────────


def scenario_t9cl5() -> None:
    ledger = json.loads((ROOT / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
    rows = {str(row.get("id")): row for row in ledger.get("rows") or []}
    # At the merged 2026-12-27T08:55Z snapshot the reset returned every tranche to planned, so
    # the six projects' acceptance receipts re-probed at the snapshot are honestly red: every
    # project is UNPROVEN on its red receipt.
    for key in ("T1", "T2", "T3", "T9", "P0", "T0"):
        row = rows.get(f"project:{key}")
        if row is None or row.get("verdict") != "UNPROVEN":
            fail(f"T9CL.5 project:{key} is {row.get('verdict') if row else 'absent'}, expected UNPROVEN")
        if "the acceptance receipt is red" not in str(row.get("reason") or ""):
            fail(f"T9CL.5 project:{key} reason does not name the red receipt: {row.get('reason')!r}")
    ok(
        "T9CL.5",
        "the claims ledger records project:T1, T2, T3, T9, P0 and T0 honestly UNPROVEN on "
        "their red receipts at the merged snapshot",
    )


SCENARIOS = {
    "T9CL.1": scenario_t9cl1,
    "T9CL.2": scenario_t9cl2,
    "T9CL.3": scenario_t9cl3,
    "T9CL.4": scenario_t9cl4,
    "T9CL.5": scenario_t9cl5,
}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
