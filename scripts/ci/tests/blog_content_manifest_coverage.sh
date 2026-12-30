#!/usr/bin/env bash
# conveyor — the BLOG-PROGRAMME and CONTENT projects' acceptance manifest backfill (T0 delivery #4339).
#
# BLOG-PROGRAMME and CONTENT had manifests without the behavioural contract: BLOG-PROGRAMME
# carried only the BLOG-PROGRAMME-capability-gate command check; CONTENT carried 13 check rows of
# which CONTENT.4–9, 11 and 13 were file-existence (paperwork) checks; neither declared
# evidence_class behavioural, <KEY>-scope-coverage, [[scenario]] rows or a [[scope]] map.
# This fixture proves the backfilled manifests: each declares evidence_class behavioural, its
# scope-coverage check and its behavioural @verify scenarios bound to the offline proof harness;
# each scenario command runs at HEAD and prints its ok line. A scope item is mapped only to the
# scenarios that test its own subject (SUBJECT_ROWS). Every other requirement, deliverable and
# declared output of the plan is a named open gap, so verify-project.py:check_scope_coverage must
# fail for both projects on exactly those gaps; it passes only on a fixture copy that maps them.
#
# @verify=BCMC.1 — each BLOG-PROGRAMME/CONTENT manifest declares evidence_class behavioural, <KEY>-scope-coverage and its behavioural scenarios bound to the proof harness, maps a scope item only to the scenarios that test its subject, names every other requirement, deliverable and declared output of the plan as an open gap and refuses a row for one, records that no prior id was dropped, and CONTENT binds CONTENT.4–13 to the committed offline harnesses (CONTENT.10 to content_wp4.sh contentwp4.10) and CONTENT.1–11 and .13 to the CI evidence pin with the exact check id, test filters and merge SHA of the proof harness
# @verify=BCMC.2 — every BLOG-PROGRAMME/CONTENT manifest scenario command runs at HEAD, exits 0 and prints ok: <scenario-id>; the proof harness refuses an unknown filter and a named Rust test that is ignored or missing
# @verify=BCMC.3 — verify-project.py:check_scope_coverage fails for BLOG-PROGRAMME and CONTENT on exactly their unmapped requirements and deliverable on a fixture snapshot whose approved frozen scope baseline carries them, passes on a fixture copy that maps those items, and then fails naming the uncovered requirement or scenario when a scope row or a run is removed
#
# Offline: temp snapshots and receipts only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/blog_content_manifest_coverage.sh [BCMC.1|BCMC.2|BCMC.3]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|BCMC.1|BCMC.2|BCMC.3) ;;
  *) echo "blog_content_manifest_coverage: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40
PROOF = "scripts/ci/tests/blog_content_projects_acceptance_proof.sh"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
KEYS = ["BLOG-PROGRAMME", "CONTENT"]
EXPECTED = {
    "BLOG-PROGRAMME": [
        "BLOG-PROGRAMME.1", "BLOG-PROGRAMME.2", "BLOG-PROGRAMME.3",
        "svc-32.1", "svc-32.2", "svc-32.3", "svc-32.4",
    ],
    "CONTENT": [f"CONTENT.{n}" for n in range(1, 14)],
}
# The scope rows allowed today: an item is listed only when a scenario tests its own subject.
# Everything else in the plan is an open gap that the manifest must name. To map another item,
# first add the scenario that fails when the item is not delivered, then list the item here.
SUBJECT_ROWS = {
    "BLOG-PROGRAMME": {},
    "CONTENT": {
        # video/render deferred, and its live baseline node
        ("requirement", "CON-01"): ["CONTENT.10"],
        ("output", "01a2c1aa-c6a5-7058-acdd-09ce46c0fc08"): ["CONTENT.10"],
    },
}
CONTENT_PIN_MERGE_SHA = "ccadabac0b9fcf760b311d175358786bdd0d6c0a"
RUST_ROW_ID = "CONTENT.1"
RUST_ROW_FILE = "crates/actions/tests/content_spec.rs"
RUST_ROW_FN = "spec_v2_and_legacy_v1"
CONTENT_HARNESS_CHECKS = {
    "CONTENT.4": "content_wp2.sh",
    "CONTENT.5": "content_wp2.sh",
    "CONTENT.6": "content_wp3.sh",
    "CONTENT.7": "content_wp4.sh",
    "CONTENT.8": "content_wp4.sh",
    "CONTENT.9": "content_wp4.sh",
    "CONTENT.10": "content_wp4.sh contentwp4.10",
    "CONTENT.11": "content_wp2.sh",
    "CONTENT.12": "check-content-plan.py",
    "CONTENT.13": "content_wp5.sh",
}
# The tests each CONTENT row must find in the CI evidence pin, as <file stem>::<fn>.
CONTENT_PIN_TESTS = {
    "CONTENT.1": ["content_spec::spec_v2_and_legacy_v1"],
    "CONTENT.2": ["content_evidence::ledger_trace_and_supersedes"],
    "CONTENT.3": [
        "content_benchmarks::benchmark_record_paired_and_comparability",
        "content_benchmarks::leaderboard_snapshot_official_rank_false",
    ],
    "CONTENT.4": [
        "media_content_render::mermaid_and_html_render_extensions",
        "content_figures::chart_from_ledger_records_plan",
        "content_figures::provenance_freshness_svg_safety",
    ],
    "CONTENT.5": [
        "content_checks::copy_evidence_seo_link",
        "content_checks::clean_content_passes_with_checklist_version",
    ],
    "CONTENT.6": [
        "content_qa::qa_page_runner_viewport_matrix",
        "content_qa::qa_report_and_gate",
        "content_qa::qa_plan_sha_gate",
    ],
    "CONTENT.7": [
        "content_build_verify::sandbox_profile_only",
        "content_build_verify::report_and_changed_outputs",
        "content_delivery::commit_adopts_plan_bounded_retry",
        "content_delivery::build_verify_one_pr_no_merge",
        "content_delivery::status_approval_merge_cleanup",
    ],
    "CONTENT.8": [
        "content_website_adapter::manifest_body_assets_handoff",
        "content_website_adapter::w1_publish_seam_stays_unchanged",
        "content_website_adapter::contract_fixture_pinned_commit",
    ],
    "CONTENT.9": [
        "content_newsletter::issue_preview_and_qa",
        "content_newsletter::approval_gated_send_no_transport",
    ],
    "CONTENT.10": ["content_video_inputs::pack_handoff_without_render"],
    "CONTENT.11": ["content_multimedia_assets::shared_asset_plan_and_checks"],
    "CONTENT.13": [
        "content_e2e::deterministic_vertical_slice",
        "content_e2e::orchestration_slice_proof",
    ],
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
        "verify_project_bcmc", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def plan_scope_items(plan: dict, key: str) -> list[tuple[str, str]]:
    """The plan's requirements, deliverable and declared outputs of one project."""
    proj = plan_project(plan, key)
    return (
        [("requirement", str(req)) for req in proj["requirements"]]
        + [("output", str(plan_deliverable(plan, key)["id"]))]
        + [("output", str(output)) for output in proj["declared_outputs"]]
    )


def named_gaps(raw: str) -> set[str]:
    """The id that starts each list line of the manifest's `# OPEN GAP:` comment paragraphs."""
    names: set[str] = set()
    inside = False
    for line in raw.splitlines():
        if not line.startswith("# ") or line.startswith("# ──"):
            inside = False
            continue
        if line.startswith("# OPEN GAP:"):
            inside = True
        listed = re.match(r"#   (\S+)", line)
        if inside and listed:
            names.add(listed.group(1))
    return names


def content_pin_problem(identifier: str, command: str) -> str:
    """Why a CONTENT row's CI-evidence-pin call is not the expected one; empty when it is."""
    calls = [
        line for line in command.splitlines()
        if "--ci-evidence-pin" in line and not line.lstrip().startswith("#")
    ]
    if len(calls) != 1:
        return f"makes {len(calls)} CI-evidence-pin calls, expected 1"
    head, separator, handler = calls[0].partition("||")
    if separator and handler.strip() != "{":
        return f"handles a pin failure with {handler.strip()!r}"
    if separator and "\n    exit 1\n" not in command:
        return "does not exit 1 when the pin call fails"
    argv = shlex.split(head)
    if argv[:3] != ["python3", "-I", "scripts/verify-project.py"] or len(argv) % 2 != 1:
        return f"pin call is {head.strip()!r}"
    options: dict[str, list[str]] = {}
    for flag, value in zip(argv[3::2], argv[4::2]):
        options.setdefault(flag, []).append(value)
    expected = {
        "--ci-evidence-pin": ["CONTENT"],
        "--check-id": [identifier],
        "--filter": sorted(
            "crates/actions/tests/{}.rs::{}".format(*test.split("::"))
            for test in CONTENT_PIN_TESTS[identifier]
        ),
        "--merge-sha": [CONTENT_PIN_MERGE_SHA],
    }
    options["--filter"] = sorted(options.get("--filter") or [])
    for flag in sorted(set(expected) | set(options)):
        if options.get(flag) != expected.get(flag):
            return f"pin call has {flag} {options.get(flag)}, expected {expected.get(flag)}"
    return ""


def proof_pins() -> tuple[str, dict[str, list[str]]]:
    """The proof harness's pin merge SHA and the tests each of its `pin` rows names."""
    raw = (ROOT / PROOF).read_text(encoding="utf-8")
    sha = re.search(r'^CONTENT_PIN_MERGE_SHA="([^"]*)"$', raw, re.M)
    rows = {}
    for identifier, spec in re.findall(r'^  "([^"|]+)\|pin\|([^"|]*)\|', raw, re.M):
        rows[identifier] = spec.split(";", 1)[1].split(",")
    return (sha.group(1) if sha else ""), rows


# ── BCMC.1 — each manifest declares only executable scenarios and maps its scope ──────────


def scenario_bcmc1() -> None:
    plan = load_plan()
    for key in KEYS:
        path = manifest_path(key)
        if not path.is_file():
            fail(f"BCMC.1 no manifest at acceptance/programme/{key}.toml")
        manifest = load_manifest(key)
        project = manifest.get("project") or {}
        if project.get("key") != key:
            fail(f"BCMC.1 {key} manifest key is {project.get('key')!r}")
        if project.get("evidence_class") != "behavioural":
            fail(f"BCMC.1 {key} evidence_class is {project.get('evidence_class')!r}, expected behavioural")
        check_id = f"{key}-scope-coverage"
        if check_id not in (project.get("gate_checks") or []):
            fail(f"BCMC.1 {key} gate_checks carries no {check_id}")
        checks = {str(row.get("id")): row for row in manifest.get("check") or []}
        scope_check = checks.get(check_id) or {}
        if scope_check.get("check") != "scope_coverage":
            fail(f"BCMC.1 {key} {check_id} check is {scope_check.get('check')!r}, expected scope_coverage")
        for gate_check in project.get("gate_checks") or []:
            if str(gate_check) not in checks:
                fail(f"BCMC.1 {key} gate_checks names {gate_check!r} with no [[check]] row")

        rows = manifest.get("scenario") or []
        ids = [str(row.get("id") or "") for row in rows]
        if sorted(ids) != sorted(EXPECTED[key]):
            fail(f"BCMC.1 {key} scenario ids are {sorted(ids)}, expected {sorted(EXPECTED[key])}")
        for row in rows:
            sid = str(row.get("id"))
            command = str(row.get("command") or "")
            if command != f"bash {PROOF} {sid}":
                fail(f"BCMC.1 {key} {sid} command {command!r} does not run the proof harness for {sid}")

        raw = path.read_text(encoding="utf-8")
        if "Prior ids: none dropped" not in raw:
            fail(f"BCMC.1 {key} does not record that no prior id was dropped")

        declared = set(ids)
        mapping: dict[tuple[str, str], list[str]] = {}
        for row in manifest.get("scope") or []:
            kind = str(row.get("kind") or "")
            ref = str(row.get("id") or "")
            scenarios = [str(item) for item in (row.get("scenarios") or [])]
            if not scenarios:
                fail(f"BCMC.1 {key} scope row {(kind, ref)} maps to no scenario")
            unknown = sorted(set(scenarios) - declared)
            if unknown:
                fail(f"BCMC.1 {key} scope row {(kind, ref)} names undeclared scenario(s) {unknown}")
            mapping[(kind, ref)] = scenarios
        allowed = SUBJECT_ROWS[key]
        for item, scenarios in sorted(mapping.items()):
            if item not in allowed:
                fail(f"BCMC.1 {key} maps {item[0]} {item[1]}, but no scenario tests its subject")
            if scenarios != allowed[item]:
                fail(
                    f"BCMC.1 {key} maps {item[0]} {item[1]} to {scenarios}; only "
                    f"{allowed[item]} test its subject"
                )
        for item in allowed:
            if item not in mapping:
                fail(f"BCMC.1 {key} no [[scope]] row maps {item[0]} {item[1]}")
        gaps = named_gaps(raw)
        for item in plan_scope_items(plan, key):
            if item not in allowed and item[1] not in gaps:
                fail(f"BCMC.1 {key} does not name its unmapped {item[0]} {item[1]} as an open gap")

        if key == "BLOG-PROGRAMME":
            if "BLOG-PROGRAMME-capability-gate" not in checks:
                fail("BCMC.1 BLOG-PROGRAMME lost the BLOG-PROGRAMME-capability-gate check row")
            if "BLOG-PROGRAMME-capability-gate" not in (project.get("gate_checks") or []):
                fail("BCMC.1 BLOG-PROGRAMME gate_checks lost BLOG-PROGRAMME-capability-gate")
        if key == "CONTENT":
            for identifier, needle in CONTENT_HARNESS_CHECKS.items():
                row = checks.get(identifier) or {}
                command = str(row.get("command") or "")
                if needle not in command:
                    fail(
                        f"BCMC.1 CONTENT {identifier} check command does not bind {needle}: {command!r}"
                    )
                if "pathlib" in command or "acceptance target present" in command:
                    fail(f"BCMC.1 CONTENT {identifier} is still a file-existence paperwork check")
            harness_sha, harness_pins = proof_pins()
            if harness_sha != CONTENT_PIN_MERGE_SHA:
                fail(f"BCMC.1 the proof harness pins merge SHA {harness_sha!r}, expected {CONTENT_PIN_MERGE_SHA}")
            if sorted(harness_pins) != sorted(CONTENT_PIN_TESTS):
                fail(f"BCMC.1 the proof harness has pin rows {sorted(harness_pins)}")
            for identifier, tests in CONTENT_PIN_TESTS.items():
                problem = content_pin_problem(
                    identifier, str((checks.get(identifier) or {}).get("command") or "")
                )
                if problem:
                    fail(f"BCMC.1 CONTENT {identifier} {problem}")
                wanted = sorted("crates/actions/tests/{}.rs::{}".format(*t.split("::")) for t in tests)
                if sorted(harness_pins[identifier]) != wanted:
                    fail(f"BCMC.1 the proof harness pins {harness_pins[identifier]} for {identifier}, expected {wanted}")
    ok(
        "BCMC.1",
        "the BLOG-PROGRAMME and CONTENT manifests declare evidence_class behavioural, "
        "<KEY>-scope-coverage and their behavioural scenarios bound to the proof harness, map "
        "only the scope items whose subject a scenario tests, name every other requirement, "
        "deliverable and declared output as an open gap, record that no prior id was dropped, "
        "and CONTENT binds CONTENT.4–13 to the offline harnesses and every Rust-backed row to "
        "its CI evidence pin with the exact check id, test filters and merge SHA",
    )


# ── BCMC.2 — every declared scenario command runs at HEAD and binds its proof ─────────────


def scenario_bcmc2() -> None:
    for key in KEYS:
        manifest = load_manifest(key)
        rows = manifest.get("scenario") or []
        if not rows:
            fail(f"BCMC.2 {key} manifest declares no [[scenario]] row")
        for row in rows:
            sid = str(row.get("id"))
            argv = str(row.get("command") or "").split(" ")
            if argv[:1] != ["bash"] or len(argv) != 3:
                fail(f"BCMC.2 {key} {sid} command {row.get('command')!r} is not a bash harness command")
            completed = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
            if completed.returncode != 0:
                fail(f"BCMC.2 {key} {sid} command exited {completed.returncode}: {completed.stdout}{completed.stderr}")
            if f"ok: {sid}" not in completed.stdout:
                fail(f"BCMC.2 {key} {sid} command printed no `ok: {sid}` line: {completed.stdout!r}")

    unknown = subprocess.run(
        ["bash", PROOF, "NOPE.1"], cwd=ROOT, capture_output=True, text=True,
    )
    if unknown.returncode != 2:
        fail(f"BCMC.2 an unknown filter exited {unknown.returncode}, expected 2")

    with tempfile.TemporaryDirectory(prefix="bcmc2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, capture_output=True)
        for relative in (PROOF, "scripts/ci/gate_evidence.py"):
            target = base / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        test_file = base / RUST_ROW_FILE
        test_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_text(
            f"#[ignore]\nasync fn {RUST_ROW_FN}() {{}}\n", encoding="utf-8"
        )
        ignored = subprocess.run(
            ["bash", PROOF, RUST_ROW_ID], cwd=base, capture_output=True, text=True,
        )
        if ignored.returncode == 0 or "is #[ignore]d" not in ignored.stdout:
            fail(f"BCMC.2 an ignored named test was not refused: {ignored.stdout}{ignored.stderr}")
        test_file.write_text("async fn some_other_test() {}\n", encoding="utf-8")
        missing = subprocess.run(
            ["bash", PROOF, RUST_ROW_ID], cwd=base, capture_output=True, text=True,
        )
        if missing.returncode == 0 or "does not define" not in missing.stdout:
            fail(f"BCMC.2 a missing named test was not refused: {missing.stdout}{missing.stderr}")
    ok(
        "BCMC.2",
        "every BLOG-PROGRAMME/CONTENT manifest scenario command exits 0 and prints its ok line "
        "at HEAD; the proof harness refuses an unknown filter and a named test that is ignored "
        "or missing",
    )


# ── BCMC.3 — scope coverage fails on exactly the open gaps and passes once they are mapped ──


def required_scripts(module, key: str, manifest: dict) -> list[str]:
    scripts = [f"acceptance/programme/{key}.toml", PROOF]
    for script, _source in module._manifest_command_scripts(manifest):  # noqa: SLF001
        if script not in scripts:
            scripts.append(script)
    return scripts


def scenario_runs_receipt(key: str, manifest: dict, base: pathlib.Path, module, *, drop=None) -> dict:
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
    scenario_files = {}
    for relative in required_scripts(module, key, manifest):
        target = base / relative
        if not target.is_file():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        scenario_files[relative] = sha256_file(target)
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
    return data


def run_scope_coverage(module, base: pathlib.Path, key: str, manifest_doc: dict, receipt: dict):
    write_json(base / "docs" / "evidence" / "rework" / key / "scenario-runs.json", receipt)
    snapshot = module.Snapshot(base / "docs" / "design" / "data")
    snapshot.acceptance_manifest = manifest_doc
    snapshot.acceptance_manifest_path = base / "acceptance" / "programme" / f"{key}.toml"
    return module.check_scope_coverage(snapshot, key, {})


def scenario_bcmc3() -> None:
    module = load_verify_project()
    plan = load_plan()
    with tempfile.TemporaryDirectory(prefix="bcmc3-") as tmp:
        base = pathlib.Path(tmp)
        build_fixture(base)
        for key in KEYS:
            manifest = load_manifest(key)
            receipt = scenario_runs_receipt(key, manifest, base, module)
            passed, detail = run_scope_coverage(module, base, key, manifest, receipt)
            proj = plan_project(plan, key)
            deliverable = plan_deliverable(plan, key)
            baseline = [
                (("requirement", req), f"requirement {req}: {req}") for req in proj["requirements"]
            ]
            baseline.append(
                (("output", deliverable["id"]), f"output {key}-deliverable: {deliverable['title']}")
            )
            gaps = [(item, label) for item, label in baseline if item not in SUBJECT_ROWS[key]]
            expected = "; ".join(
                f"baseline {label} maps to no @verify scenario (no matching [[scope]] row with scenarios)"
                for _item, label in gaps
            )
            if passed or detail != expected:
                fail(f"BCMC.3 {key} coverage must fail on exactly its open gaps: {detail}")

            # The fixture copy maps the open gaps, so a pass here shows that nothing else fails.
            mapped = dict(manifest)
            mapped["scope"] = list(manifest.get("scope") or []) + [
                {"kind": kind, "id": ref, "scenarios": [EXPECTED[key][0]]}
                for (kind, ref), _label in gaps
            ]
            passed, detail = run_scope_coverage(module, base, key, mapped, receipt)
            if not passed:
                fail(f"BCMC.3 {key} coverage failed on the fully mapped fixture copy: {detail}")
            if f"{len(baseline)} baseline item(s)" not in detail:
                fail(f"BCMC.3 {key} coverage detail is not {len(baseline)} items: {detail}")
            if f"{len(EXPECTED[key])} @verify scenario(s)" not in detail:
                fail(f"BCMC.3 {key} coverage detail is not {len(EXPECTED[key])} scenarios: {detail}")

            first_req = proj["requirements"][0]
            dropped = dict(mapped)
            dropped["scope"] = [
                row for row in mapped["scope"]
                if not (row.get("kind") == "requirement" and row.get("id") == first_req)
            ]
            failed, why = run_scope_coverage(module, base, key, dropped, receipt)
            if failed or f"requirement {first_req}" not in why:
                fail(f"BCMC.3 dropping the {first_req} scope row was not refused naming it: {why}")

            last_scenario = EXPECTED[key][-1]
            partial = scenario_runs_receipt(key, manifest, base, module, drop=last_scenario)
            failed, why = run_scope_coverage(module, base, key, mapped, partial)
            if failed or last_scenario not in why:
                fail(f"BCMC.3 dropping the {last_scenario} run was not refused naming it: {why}")
    ok(
        "BCMC.3",
        "check_scope_coverage fails for BLOG-PROGRAMME and CONTENT on exactly their unmapped "
        "requirements and deliverable, passes on a fixture copy that maps them, and then fails "
        "naming the requirement or scenario when a scope row or a run is removed",
    )


SCENARIOS = {"BCMC.1": scenario_bcmc1, "BCMC.2": scenario_bcmc2, "BCMC.3": scenario_bcmc3}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
