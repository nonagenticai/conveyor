#!/usr/bin/env bash
# conveyor — the B2 acceptance-manifest backfill for the 25 projects whose plan scenario ids
# are bound by an executable repository script (scripts/ci/tests/test_audit_<key>.py).
#
# Close plan B2 (docs/plans/conveyor-status-overview-2026-12-27.md §2.1): the manifests of
# S02, S03, S04, S05, S06, S06b, S06c, S06d, S07, S08, S10, S11, S12, S13, S14, S15, S16,
# S18, S19, S20, S21, T12, T14, T18 and T19F declare evidence_class behavioural, their
# <KEY>-scope-coverage check, the [[scenario]] rows bound to the repository script that
# exercises each plan scenario id, and the [[scope]] map of every approved-baseline item.
#
# @verify=B2M.1 — the 25 manifests declare evidence_class behavioural, <KEY>-scope-coverage in gate_checks and as a scope_coverage check, [[scenario]] rows for the plan's scenario ids bound to the audit script, and [[scope]] rows mapping every installed-baseline item, plan requirement and declared output to declared scenarios
# @verify=B2M.2 — every declared scenario command is a repository script/harness that exists at HEAD and is bindable by scripts/ci/scenario_runs.py
# @verify=B2M.3 — verify-project.py:check_scope_coverage passes for the backfilled projects on a fixture snapshot carrying their installed approved scope baseline and fails naming the uncovered item or scenario when a scope row or a run is removed
# @verify=B2M.4 — scripts/ci/tests/ci_wiring.sh runs this harness and this harness declares all four scenarios
#
# Offline: temp snapshots and receipts only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/b2_manifest_backfill.sh [B2M.1|B2M.2|B2M.3|B2M.4]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|B2M.1|B2M.2|B2M.3|B2M.4) ;;
  *) echo "b2_manifest_backfill: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import shutil
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
ACC = ROOT / "acceptance" / "programme"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40

# key -> (audit test slug, per-scenario command overrides)
PROJECTS = {
    "S02": ("s02", {}),
    "S03": ("s03", {}),
    "S04": ("s04", {}),
    "S05": ("s05", {}),
    "S06": ("s06", {}),
    "S06b": ("s06b", {}),
    "S06c": ("s06c", {}),
    "S06d": ("s06d", {}),
    "S07": ("s07", {}),
    "S08": ("s08", {}),
    "S10": ("s10", {}),
    "S11": ("s11", {}),
    "S12": ("s12", {}),
    "S13": ("s13", {}),
    "S14": ("s14", {}),
    "S15": ("s15", {"S15.4": "scripts/ci/tests/s15_step5_record.py"}),
    "S16": ("s16", {}),
    "S18": ("s18", {}),
    "S19": ("s19", {}),
    "S20": ("s20", {}),
    "S21": ("s21", {}),
    "T12": ("t12", {}),
    "T14": ("t14", {}),
    "T18": ("t18", {}),
    "T19F": ("t19f", {}),
}
SAMPLE = ["S02", "S04", "S15", "T12"]

# The approved scope-baseline items of the installed design-pack snapshot (1ad0891c9c, bundle
# 20261229T124935Z) per project: (kind, ref). Static like svc_closure_batch.sh's lists so the
# harness runs offline without the installed snapshot; B2M.3 builds its fixture from it.
BASELINE = {
    "S02": [("output", "01a1ff85-f9d6-75b3-93cf-65b5df192376")],
    "S03": [("output", "01a20063-7a23-7454-b5b6-0fedd41baf93")],
    "S04": [("output", "01a20255-94ae-76d9-9cbf-a9fe7eef56cb"), ("output", "01a20255-a3e5-7454-9f11-2ca19de99a6a"), ("output", "01a20255-b2e2-70b9-89e9-e0ad09906d65"), ("output", "01a20255-c415-7518-a1d6-60954194e06f"), ("output", "01a20255-d447-7dbe-be52-d911f68c4f72"), ("output", "01a20255-e361-73f9-9671-f7378860f15f"), ("output", "01a20255-f291-77c1-977c-6d0f211a48d1"), ("output", "01a20256-0308-79d7-94e9-1aaccf4311a3"), ("output", "01a20256-122d-71bc-a0b0-517791be4f50"), ("output", "01a20256-20c9-7430-bdff-63db10f7704a"), ("output", "01a20256-2ff6-7697-95cc-6fa50021a1a0")],
    "S05": [("benefit", "01a223e8-9355-7ac7-a953-738f572afc46"), ("benefit", "01a223e8-8d1b-7dee-9f5a-14aec268319e"), ("benefit", "01a223e8-8780-7f0e-9d95-2ba1b7dd818d"), ("output", "01a223e8-99e0-73dc-8e5c-196b876e2c5e")],
    "S06": [("benefit", "01a2282d-6a98-7abf-9182-243249642d64"), ("benefit", "01a2282d-5e61-7684-aa9b-17f4d10b4901"), ("benefit", "01a2282d-5221-7021-a0d2-c81ca5c1aa7d"), ("output", "01a2282d-77ad-7071-83f8-c5015a5f0c60")],
    "S06b": [("benefit", "01a22864-478a-7a0b-a02f-0018e62e913b"), ("benefit", "01a22864-401c-7280-8304-00e22e476246"), ("benefit", "01a22864-37be-727a-b023-3e26aeb152e7"), ("output", "01a22864-4ea7-7acc-af32-b4e520470682")],
    "S06c": [("benefit", "01a2290d-3dde-784c-8f5d-8a1ce420e58f"), ("benefit", "01a2290d-3690-7ca2-9eaf-ce18c4d260ec"), ("benefit", "01a2290d-2ec5-7e77-b9a0-4d4b8636962d"), ("benefit", "01a2290d-27ea-7425-8d45-7e69a93c7259"), ("output", "01a2290d-4578-7a89-8922-10c0a0cacdbd")],
    "S06d": [("benefit", "01a2292f-b918-7a3c-9c73-f1ee3a70fea7"), ("benefit", "01a2292f-b221-706e-b848-413d9b04f071"), ("benefit", "01a2292f-aac1-77c1-b79f-c215e5d90698"), ("output", "01a2292f-c019-735e-a8c0-709b2193be0a")],
    "S07": [("benefit", "01a223ec-d951-7b4b-bbac-caf9af8dbe12"), ("benefit", "01a223ec-d3c7-7637-a1d6-0daaa925c54c"), ("benefit", "01a223ec-cd49-75d5-9ac5-40ad2b6828a6"), ("output", "01a223ec-df3b-7697-aed0-ee0dd963747f")],
    "S08": [("benefit", "01a22836-c594-7d66-8158-9f8efa7242aa"), ("output", "01a22836-d22e-7ffb-b162-d0271366e5d9")],
    "S10": [("benefit", "01a22869-02f7-7545-93d0-2e265fd9c428"), ("benefit", "01a22868-fb95-76f7-9631-d9a8bc1172d8"), ("benefit", "01a22868-f510-7836-9669-eea0c270ab3e"), ("benefit", "01a22868-ee6b-7057-bb44-7dfb08d60a3a"), ("benefit", "01a22868-e7d9-718b-924e-63dd2dafdf2c"), ("output", "01a22869-0a4b-7b87-acdd-e320b07b02c5")],
    "S11": [("benefit", "01a2286d-e612-7ebb-ab1a-648cbe075343"), ("benefit", "01a2286d-dfe6-72c4-8c30-0805b946dc6a"), ("benefit", "01a2286d-d9b9-78db-aff6-38ee7fb75707"), ("benefit", "01a2286d-d36f-7b38-94f8-72418c102ad2"), ("output", "01a2286d-ec76-7a48-8d93-036454d9df3c")],
    "S12": [("benefit", "01a22b5b-687d-738a-8d50-c75ac6e773a1"), ("benefit", "01a22b5b-5ccc-7034-9f59-211128f8cc92"), ("benefit", "01a22b5b-5131-7432-8e1f-56eb5fe54789"), ("output", "01a22b5b-751a-7aac-93cb-3687396cbb08")],
    "S13": [("benefit", "01a22939-008c-7945-a1f7-a6adc2540cd6"), ("benefit", "01a22938-f9d9-7102-9084-871eefd66dd7"), ("benefit", "01a22938-f36e-7593-a6c2-3b06249f5fe2"), ("benefit", "01a22938-eb6b-7098-a992-3c42c4f46ddc"), ("output", "01a22939-075b-7bb2-8b22-730b744bc4eb")],
    "S14": [("benefit", "01a22b9c-9618-711d-8996-de418e936dc5"), ("output", "01a22b9c-a2eb-70a7-b4f4-db4b26e1b54a")],
    "S15": [("benefit", "01a22912-553c-741d-b96a-814d2b8f3df3"), ("benefit", "01a22912-4e1e-72ec-9f2e-14ca3ea04593"), ("benefit", "01a22912-4660-76cb-ab7f-b99c2e928fa8"), ("benefit", "01a22912-3f06-7c43-ae4d-da2167d556a9"), ("output", "01a22912-5d78-79aa-8d9a-c5b2534a8544")],
    "S16": [("benefit", "01a22919-60e1-77c8-b339-54752a84dc0d"), ("benefit", "01a22919-59b5-72e9-8a6e-8fb40ee54655"), ("benefit", "01a22919-51ec-7a72-8f40-e072e1845a57"), ("benefit", "01a22919-4a33-7ed8-9e7f-fbc7c449148c"), ("output", "01a22919-6874-7475-a125-0459d491f6ea")],
    "S18": [("benefit", "01a22b25-8d42-7a8f-afb7-ae0fa5599563"), ("benefit", "01a22b25-7cba-71b1-9338-c918c477b398"), ("benefit", "01a22b25-6e29-729a-a228-1a66c579660d"), ("output", "01a22b25-9cdd-76c8-897b-4c7ea4bb209e")],
    "S19": [("benefit", "01a22941-fd08-7421-af3e-9312f622e495"), ("benefit", "01a22941-f63e-7dd8-bb48-00e61d4214f3"), ("benefit", "01a22941-f022-769d-a0e2-c08a789ff922"), ("benefit", "01a22941-e95f-7e39-a7e3-8e0fae6f0f2a"), ("output", "01a22942-0301-7741-8577-7f9d31e64a75")],
    "S20": [("benefit", "01a22b2f-ce7f-7ba3-824c-f66d42876088"), ("benefit", "01a22b2f-bf59-7d19-926f-90a755b5dc79"), ("benefit", "01a22b2f-afe4-7b0a-8da8-cf2552cbcf2e"), ("benefit", "01a22b2f-a067-7449-b2d2-ce762e314e03"), ("output", "01a22b2f-de76-7f9e-965c-393fa91636df")],
    "S21": [("benefit", "01a22b3c-edc4-79ac-aa7d-a61871c94ae0"), ("benefit", "01a22b3c-ded1-7504-923e-739fa38e75c1"), ("benefit", "01a22b3c-ce2d-7c6c-9e83-f86005827dbb"), ("benefit", "01a22b3c-bf43-748e-8eaf-be417201b017"), ("output", "01a22b3c-fc6a-7753-b0cd-b880259bbcbf")],
    "T12": [("benefit", "01a22d2b-04c0-73e7-9773-a12af5b178ec"), ("benefit", "01a22d2a-f84a-7f29-9b82-94e270faa590"), ("output", "01a22d2b-11b6-70d3-81ed-0582ec03a182")],
    "T14": [("benefit", "01a223a0-46e3-798b-a124-878226068ed7"), ("benefit", "01a223a0-36f0-75dd-9ccb-30bb348cf1c8"), ("benefit", "01a223a0-2811-747d-a6fc-45bf5f4ae932"), ("output", "01a223a0-5762-74b2-954c-348dd6a88cd4")],
    "T18": [("benefit", "01a22405-227c-7f20-88af-7efc946a0123"), ("benefit", "01a22405-1c0b-74a3-9ccb-c6edf6b4b0e1"), ("output", "01a22405-291a-72f4-9829-d62d4702c217")],
    "T19F": [("benefit", "01a22872-7126-77e4-982d-6cc2f8439e00"), ("benefit", "01a22872-69af-7ea1-bfce-7f7cd881f6d3"), ("benefit", "01a22872-6318-711f-88cd-6e8ba17dbf4e"), ("output", "01a22872-790a-7458-bb0c-cdcfa4cfff33")],
}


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


def load_manifest(key: str) -> dict:
    return tomllib.loads((ACC / f"{key}.toml").read_text(encoding="utf-8"))


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_b2m", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_scenario_runs():
    spec = importlib.util.spec_from_file_location(
        "scenario_runs_b2m", ROOT / "scripts" / "ci" / "scenario_runs.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def expected_command(key: str, sid: str) -> str:
    slug, overrides = PROJECTS[key]
    if sid in overrides:
        return f"python3 {overrides[sid]}"
    return f"python3 scripts/ci/tests/test_audit_{slug}.py"


# ── B2M.1 — the 25 manifests declare the behavioural scenarios and the scope map ──────────


def scenario_b2m1() -> None:
    plan = load_plan()
    for key in PROJECTS:
        manifest = load_manifest(key)
        project = manifest.get("project") or {}
        if project.get("evidence_class") != "behavioural":
            fail(f"B2M.1 {key} evidence_class is {project.get('evidence_class')!r}, expected behavioural")
        check_id = f"{key}-scope-coverage"
        if check_id not in (project.get("gate_checks") or []):
            fail(f"B2M.1 {key} gate_checks carries no {check_id}")
        checks = {str(row.get("id")): row for row in manifest.get("check") or []}
        if (checks.get(check_id) or {}).get("check") != "scope_coverage":
            fail(f"B2M.1 {key} {check_id} is not a scope_coverage check")
        ids = [str(row.get("id") or "") for row in manifest.get("scenario") or []]
        wanted = list(plan_project(plan, key).get("scenario_ids") or [])
        if sorted(ids) != sorted(wanted):
            fail(f"B2M.1 {key} scenario ids are {sorted(ids)}, expected {sorted(wanted)}")
        for row in manifest.get("scenario") or []:
            sid = str(row.get("id"))
            command = str(row.get("command") or "")
            if command != expected_command(key, sid):
                fail(f"B2M.1 {key} {sid} command {command!r} is not {expected_command(key, sid)!r}")
        declared = set(ids)
        mapping: dict[tuple[str, str], list[str]] = {}
        for row in manifest.get("scope") or []:
            ident = (str(row.get("kind") or ""), str(row.get("id") or ""))
            scenarios = list(row.get("scenarios") or [])
            if not scenarios:
                fail(f"B2M.1 {key} scope row {ident} maps to no scenario")
            unknown = sorted(set(scenarios) - declared)
            if unknown:
                fail(f"B2M.1 {key} scope row {ident} names undeclared scenario(s) {unknown}")
            mapping[ident] = scenarios
        for kind, ref in BASELINE[key]:
            if (kind, ref) not in mapping:
                fail(f"B2M.1 {key} no [[scope]] row maps baseline {kind} {ref}")
        for req in plan_project(plan, key).get("requirements") or []:
            if ("requirement", str(req)) not in mapping:
                fail(f"B2M.1 {key} no [[scope]] row maps requirement {req}")
        for out in plan_project(plan, key).get("declared_outputs") or []:
            if ("output", str(out)) not in mapping:
                fail(f"B2M.1 {key} no [[scope]] row maps declared output {out}")
    ok(
        "B2M.1",
        "S02, S03, S04, S05, S06, S06b, S06c, S06d, S07, S08, S10, S11, S12, S13, S14, S15, "
        "S16, S18, S19, S20, S21, T12, T14, T18 and T19F declare evidence_class behavioural, "
        "their <KEY>-scope-coverage check, their plan scenario rows bound to the audit script "
        "and the scope map of every installed-baseline item, plan requirement and declared output",
    )


# ── B2M.2 — every scenario command is a bindable repository script at HEAD ────────────────


def scenario_b2m2() -> None:
    runs = load_scenario_runs()
    for key in PROJECTS:
        manifest = load_manifest(key)
        for row in manifest.get("scenario") or []:
            sid = str(row.get("id"))
            command = str(row.get("command") or "")
            try:
                kind, _argv, path = runs._command_kind(command, ROOT)
            except Exception as error:  # Refusal or any parse failure
                fail(f"B2M.2 {key} {sid} command {command!r} is not bindable: {error}")
            if kind not in ("harness", "script"):
                fail(f"B2M.2 {key} {sid} command kind is {kind!r}")
            if not path.is_file():
                fail(f"B2M.2 {key} {sid} command script {path} does not exist at HEAD")
    ok(
        "B2M.2",
        "every declared scenario command is a repository script/harness that exists at HEAD "
        "and is bindable by scripts/ci/scenario_runs.py",
    )


# ── B2M.3 — check_scope_coverage passes on the fixture and fails on a gap ─────────────────


def scenario_receipt(module, key: str, manifest: dict, base: pathlib.Path, *, drop=None) -> dict:
    runs = []
    files: dict[str, str] = {}
    for script, _source in module._manifest_command_scripts(manifest):
        if (base / script).is_file():
            files[script] = sha256_file(base / script)
    for index, row in enumerate(manifest.get("scenario") or [], start=1):
        sid = str(row.get("id"))
        if drop and sid == drop:
            continue
        command = str(row.get("command"))
        runs.append(
            {
                "id": f"run-{index}",
                "command": command,
                "status": "passed",
                "exit": 0,
                "scenario_keys": [sid],
            }
        )
        script = command.split()[-1]
        files[script] = sha256_file(base / script)
    files[f"acceptance/programme/{key}.toml"] = sha256_file(
        base / "acceptance" / "programme" / f"{key}.toml"
    )
    return {
        "schema": "scenario-runs/v1",
        "project": key,
        "snapshot": {"git_sha": SNAPSHOT_SHA},
        "source_sha": SOURCE_SHA,
        "scenario_files": files,
        "runs": runs,
    }


def build_fixture(module, base: pathlib.Path, keys: list[str]) -> None:
    plan = load_plan()
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    projects = []
    baselines = []
    for key in keys:
        proj = plan_project(plan, key)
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
            {"id": ref, "kind": kind, "title": ref}
            for kind, ref in BASELINE[key]
            if kind != "output"
        ]
        wbs = [
            {"id": ref, "kind": "output", "title": ref}
            for kind, ref in BASELINE[key]
            if kind == "output"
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
                    "wbs": wbs,
                },
            }
        )
    write_json(data / "programme.json", {"projects": projects})
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "msp.json", {"project_baselines": baselines})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-29T00:00:00Z"})
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")
    for key in keys:
        target = base / "acceptance" / "programme" / f"{key}.toml"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ACC / f"{key}.toml", target)
        manifest = load_manifest(key)
        scripts = {script for script, _source in module._manifest_command_scripts(manifest)}
        for row in manifest.get("scenario") or []:
            scripts.add(str(row.get("command") or "").split()[-1])
        for script in sorted(scripts):
            src = ROOT / script
            dst = base / script
            dst.parent.mkdir(parents=True, exist_ok=True)
            if src.is_file() and not dst.exists():
                shutil.copyfile(src, dst)


def run_scope_coverage(module, base: pathlib.Path, key: str, manifest_doc: dict, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / key / "scenario-runs.json", receipt)
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = base / "acceptance" / "programme" / f"{key}.toml"
    return module.check_scope_coverage(snapshot, key, {})


def scenario_b2m3() -> None:
    module = load_verify_project()
    with tempfile.TemporaryDirectory(prefix="b2m3-") as tmp:
        base = pathlib.Path(tmp)
        build_fixture(module, base, SAMPLE)
        for key in SAMPLE:
            manifest = load_manifest(key)
            receipt = scenario_receipt(module, key, manifest, base)
            passed, detail = run_scope_coverage(module, base, key, manifest, receipt)
            if not passed:
                fail(f"B2M.3 check_scope_coverage failed for {key} on the fixture: {detail}")
            items = BASELINE[key]
            if f"{len(items)} baseline item(s)" not in detail:
                fail(f"B2M.3 {key} coverage detail is not {len(items)} items: {detail}")
            ids = [str(row.get("id")) for row in manifest.get("scenario") or []]
            if f"{len(ids)} @verify scenario(s)" not in detail:
                fail(f"B2M.3 {key} coverage detail is not {len(ids)} scenarios: {detail}")
            kind, ref = items[0]
            dropped = dict(manifest)
            dropped["scope"] = [
                row for row in manifest.get("scope") or []
                if not (row.get("kind") == kind and row.get("id") == ref)
            ]
            failed, why = run_scope_coverage(module, base, key, dropped, receipt)
            if failed or (ref not in why and "maps to no @verify scenario" not in why):
                fail(f"B2M.3 dropping the {kind} {ref} scope row was not refused naming it: {why}")
            last = ids[-1]
            partial = scenario_receipt(module, key, manifest, base, drop=last)
            failed, why = run_scope_coverage(module, base, key, manifest, partial)
            if failed or last not in why:
                fail(f"B2M.3 dropping the {last} run was not refused naming it: {why}")
    ok(
        "B2M.3",
        "check_scope_coverage passes for the sample backfilled projects on a fixture snapshot "
        "carrying their installed approved scope baseline and fails naming the uncovered item "
        "or scenario when a scope row or a run is removed",
    )


# ── B2M.4 — the wiring runs this harness and the harness declares all scenarios ───────────


def scenario_b2m4() -> None:
    wiring = (ROOT / "scripts" / "ci" / "tests" / "ci_wiring.sh").read_text(encoding="utf-8")
    if "scripts/ci/tests/b2_manifest_backfill.sh" not in wiring:
        fail("B2M.4 ci_wiring.sh does not run scripts/ci/tests/b2_manifest_backfill.sh")
    own = (ROOT / "scripts" / "ci" / "tests" / "b2_manifest_backfill.sh").read_text(encoding="utf-8")
    for identifier in ("B2M.1", "B2M.2", "B2M.3", "B2M.4"):
        if f"@verify={identifier}" not in own:
            fail(f"B2M.4 this harness does not declare @verify={identifier}")
    ok("B2M.4", "ci_wiring.sh runs this harness and the harness declares B2M.1-B2M.4")


SCENARIOS = {
    "B2M.1": scenario_b2m1,
    "B2M.2": scenario_b2m2,
    "B2M.3": scenario_b2m3,
    "B2M.4": scenario_b2m4,
}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
