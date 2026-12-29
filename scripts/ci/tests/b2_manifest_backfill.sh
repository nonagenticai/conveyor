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


def installed_snapshot() -> tuple[dict, list[dict]]:
    data = ROOT / "docs" / "design" / "data"
    if not (data / "programme.json").is_file() or not (data / "msp.json").is_file():
        fail("the design-pack snapshot is absent: docs/design/data/{programme,msp}.json missing")
    programme = json.loads((data / "programme.json").read_text(encoding="utf-8"))
    msp = json.loads((data / "msp.json").read_text(encoding="utf-8"))
    return {p["key"]: p for p in programme.get("projects", [])}, msp.get("project_baselines") or []


def baseline_items(project: dict, baselines: list[dict]) -> list[tuple[str, str]]:
    """(kind, ref) for every approved frozen scope-baseline item check_scope_coverage reads."""
    bl = [
        b
        for b in baselines
        if b.get("project_id") == project["id"]
        and b.get("approved_by")
        and isinstance(b.get("snapshot"), dict)
        and b["snapshot"].get("frozen")
    ]
    scope = [b for b in bl if str(b.get("kind") or "") == "scope"]
    if scope:
        bl = scope
    items: list[tuple[str, str]] = []
    seen: set[tuple[str, str]] = set()

    def add(kind: str, ref: str) -> None:
        if (kind, ref) not in seen:
            seen.add((kind, ref))
            items.append((kind, ref))

    for b in bl:
        snap = b.get("snapshot") or {}
        for entry in snap.get("register") or []:
            raw = str(entry.get("kind") or "").strip().lower()
            mapped = {
                "benefit": "benefit", "benefits": "benefit",
                "requirement": "requirement", "requirements": "requirement",
                "output": "output", "outputs": "output",
            }.get(raw)
            if not mapped:
                continue
            ident = str(entry.get("id") or "").strip() or str(entry.get("code") or "").strip()
            if ident:
                add(mapped, ident)
        for node in snap.get("wbs") or []:
            ident = str(node.get("id") or "").strip() or str(node.get("code") or "").strip()
            if ident:
                add("output", ident)
    for raw in (project.get("meta") or {}).get("requirements") or []:
        ident = raw if isinstance(raw, str) else str(raw.get("id") or raw.get("code") or "").strip()
        if ident:
            add("requirement", ident)
    return items


def expected_command(key: str, sid: str) -> str:
    slug, overrides = PROJECTS[key]
    if sid in overrides:
        return f"python3 {overrides[sid]}"
    return f"python3 scripts/ci/tests/test_audit_{slug}.py"


# ── B2M.1 — the 25 manifests declare the behavioural scenarios and the scope map ──────────


def scenario_b2m1() -> None:
    plan = load_plan()
    projects, baselines = installed_snapshot()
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
        proj = projects.get(key)
        if proj is None:
            fail(f"B2M.1 {key} is absent from the installed programme snapshot")
        for kind, ref in baseline_items(proj, baselines):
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
    projects, baselines = installed_snapshot()
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    rows = []
    wanted_ids = set()
    for key in keys:
        proj = projects[key]
        wanted_ids.add(proj["id"])
        rows.append(proj)
    my_baselines = [b for b in baselines if b.get("project_id") in wanted_ids]
    write_json(data / "programme.json", {"projects": rows})
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "msp.json", {"project_baselines": my_baselines})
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
    _ = plan


def run_scope_coverage(module, base: pathlib.Path, key: str, manifest_doc: dict, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / key / "scenario-runs.json", receipt)
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = base / "acceptance" / "programme" / f"{key}.toml"
    return module.check_scope_coverage(snapshot, key, {})


def scenario_b2m3() -> None:
    module = load_verify_project()
    projects, baselines = installed_snapshot()
    with tempfile.TemporaryDirectory(prefix="b2m3-") as tmp:
        base = pathlib.Path(tmp)
        build_fixture(module, base, SAMPLE)
        for key in SAMPLE:
            manifest = load_manifest(key)
            receipt = scenario_receipt(module, key, manifest, base)
            passed, detail = run_scope_coverage(module, base, key, manifest, receipt)
            if not passed:
                fail(f"B2M.3 check_scope_coverage failed for {key} on the fixture: {detail}")
            items = baseline_items(projects[key], baselines)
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
