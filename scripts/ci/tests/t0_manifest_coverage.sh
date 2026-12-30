#!/usr/bin/env bash
# T0 (#4299, #4451) — the T0 acceptance manifest: one real test per scenario, no scope row that a
# scenario does not support, and every open gap named.
#
# scope_coverage counts any [[scope]] row as covered, so this harness refuses a row unless
# SUBJECT_ROWS lists it, and SUBJECT_ROWS lists an item only when scenarios test its whole subject.
# Today it is empty: T0-scope-coverage must fail on exactly the named gaps.
#
# @verify=T0M.1 — the T0 manifest declares exactly the 15 scenarios with their test, live work package and command, exactly the expected check ids, a pin description that claims only the tests its filters name, no scope row for an item that is tested only in part, and every such item, DI-4 and the dropped ids by name; every tampered copy is refused for its own reason
# @verify=T0M.2 — a Rust scenario command passes only when the CI evidence pin records that the test passed at the manifest's merge SHA; a test that is only defined, ignored, missing, changed after the pin, or pinned at another SHA is refused; the CTR-4 command runs its tests; an unknown id exits 2
# @verify=T0M.3 — verify-project.py:check_scope_coverage fails for T0 on exactly the open gaps on a fixture record that carries them, passes on a fixture copy that maps them, and then fails naming the item or the scenario when a scope row or a run is removed
#
# Offline: temp snapshots, pins and receipts only; no network, no database, no compile.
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
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib

sys.dont_write_bytecode = True
ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
SNAPSHOT_SHA = "a" * 40
SOURCE_SHA = "c" * 40
T0_ID = "01a1d039-0d32-7734-98da-fb7f1e2386c7"
MANIFEST = ROOT / "acceptance" / "programme" / "T0.toml"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
PROOF = "scripts/ci/tests/t0_model_contracts_proof.sh"
PIN = "docs/evidence/rework/T0/ci-evidence.json"
PIN_CHECK = "T0-ci-evidence-pin"

# The live work packages of T0 and, for each, its scenarios and their tests.
WORK_PACKAGES = {
    "01a2c138-0f51-7c38-88b0-54434917efd8": {
        "CTR-1": "crates/actions/tests/togaf_phase_g.rs::the_design_gate_requires_the_phase_g_review",
        "CTR-2": "crates/actions/tests/plan_spine.rs::a_wbs_create_after_a_baseline_requires_an_approved_change",
        "CTR-3": "crates/actions/tests/plan_spine.rs::a_project_baseline_change_cannot_self_approve",
        "CTR-4": "scripts/ci/tests/test_ctr4.py::Ctr4FixtureTests",
    },
    "01a2c138-21b4-72df-8aa2-52db1737cdc6": {
        "DI-1": "crates/actions/tests/card_done_gate.rs::a_run_on_a_work_package_with_an_unmet_invest_criterion_is_refused",
        "DI-2": "crates/actions/tests/pr-arch-07.rs::spec_and_readiness",
        "DI-3": "crates/actions/tests/card_done_gate.rs::a_work_package_with_one_uncovered_scenario_cannot_enter_done",
    },
    "01a2c138-34c9-75e7-b2d2-f13b77736a88": {
        "DL-1": "crates/actions/tests/decision_ladder.rs::a_generated_draft_cannot_transition_a_card",
        "DL-2": "crates/domain/tests/generated_draft_boundary.rs::a_generated_draft_has_no_conversion_to_a_card_move",
        "DL-3": "crates/actions/tests/ladder_human_gate.rs::a_human_decision_without_an_approved_human_gate_is_refused",
        "DL-4": "crates/actions/tests/ladder_laya.rs::an_outage_follows_the_fail_policy",
    },
    "01a2c138-48bd-71cf-b0bb-ded06f9962f7": {
        "SF-1": "crates/actions/tests/parity_http_mcp.rs::every_registered_action_returns_the_same_body_over_http_and_mcp",
        "SF-2": "crates/api/tests/web_hosts.rs::the_walk_host_keeps_health_and_api_and_refuses_mcp",
        "SF-3": "crates/api/tests/surface_inventory.rs::the_built_surfaces_match_the_approved_lists",
        "SF-4": "crates/api/tests/web_hosts.rs::the_game_host_refuses_operator_surfaces_and_answers_its_own_client",
    },
}
EXPECTED = {
    sid: {"wp": wp, "test": test} for wp, rows in WORK_PACKAGES.items() for sid, test in rows.items()
}
COMMANDS = {sid: f"bash {PROOF} {sid}" for sid in EXPECTED}
COMMANDS["CTR-4"] = "python3 -I scripts/ci/tests/test_ctr4.py"
CHECKS = {
    f"T0-{name}"
    for name in (
        "project", "baseline", "scope-packages", "charter", "contract", "review", "waivers",
        "pi-cadence", "wsjf", "demo-credits", "product", "artefact-standard", "rework",
        "scope-coverage", "ad-gate", "benefit-baseline", "ci-evidence-pin", "benefit-measurement",
    )
}
# The scope rows allowed today: {(kind, id): [scenario ids]}. To map an item, first add the
# scenarios that fail when it is not delivered, then list it here.
SUBJECT_ROWS: dict[tuple[str, str], list[str]] = {}
# The live T0 nodes beside the work packages: the deliverable and the nine phases.
LIVE_DELIVERABLE = "01a1ff47-4f70-70cd-add0-59feb9b25955"
LIVE_NODES = [LIVE_DELIVERABLE, *WORK_PACKAGES] + [
    "01a2b637-cc2f-768b-afca-5598205cf348", "01a2b637-cc48-7a86-813f-407e5ab6c0ff",
    "01a2b637-cc61-7b15-a2d5-da22aef2b2b1", "01a2b637-cc7b-7085-83af-643f20778ab6",
    "01a2b637-cc93-7d63-a44e-39f3db167069", "01a2b637-ccac-7c68-9bf8-1e453b7e7f8b",
    "01a2b637-ccc6-70c9-915a-548b34c332b2", "01a2b637-cce0-7c25-9b16-448f87943014",
    "01a2b637-cd04-794e-8bd8-8705a5005362",
]
MISSING_SCENARIO = "DI-4"
META_IDS = [
    "T0.1", "T0.2", "T0.3", "T0-CLAIM.1", "T0-CLAIM.2",
    "T0-GATE.1", "T0-GATE.2", "T0-GATE.3", "T0-LIVE.1",
    "T0-REC.1", "T0-REC.2", "T0-REC.3", "T0-REC.4",
]
SVC_IDS = [f"svc-{group}.{n}" for group in (10, 11, 12) for n in range(1, 5)]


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


def copy_file(relative: str, base: pathlib.Path) -> pathlib.Path:
    target = base / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / relative, target)
    return target


# ── T0M.1 — the manifest declares real tests and names every gap ───────────────────────────


def scope_items() -> list[tuple[str, str]]:
    """T0's requirements, benefits, deliverable and declared outputs in the plan, and its live nodes."""
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    project = next(row for row in plan["projects"] if row["key"] == "T0")
    return (
        [("requirement", str(ref)) for ref in project["requirements"]]
        + [("benefit", str(ref)) for ref in project["benefits"]]
        + [("output", str(ref)) for ref in project["wbs"]["deliverables"]]
        + [("output", str(ref)) for ref in project["declared_outputs"]]
        + [("output", node) for node in LIVE_NODES]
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


def scope_problem(manifest: dict, raw: str, items: list[tuple[str, str]]) -> str:
    seen = set()
    scope = manifest.get("scope") or []
    if not isinstance(scope, list):
        return "scope is not a list of [[scope]] rows"
    for row in scope:
        if set(row) != {"kind", "id", "scenarios"}:
            return f"scope row has fields {sorted(row)}"
        item = (row["kind"], row["id"])
        if item in seen:
            return f"maps {item[0]} {item[1]} more than once"
        seen.add(item)
        if item not in SUBJECT_ROWS:
            return f"maps {item[0]} {item[1]}, but no scenario tests its whole subject"
        if row["scenarios"] != SUBJECT_ROWS[item]:
            return f"maps {item[0]} {item[1]} to {row['scenarios']}; only {SUBJECT_ROWS[item]} test it"
    for item in sorted(set(SUBJECT_ROWS) - seen):
        return f"no [[scope]] row maps {item[0]} {item[1]}"
    gaps = named_gaps(raw)
    for item in items:
        if item in SUBJECT_ROWS:
            if item[1] in gaps:
                return f"both maps {item[1]} and names it as an open gap"
        elif item[1] not in gaps:
            return f"does not name its unmapped {item[0]} {item[1]} as an open gap"
    if MISSING_SCENARIO not in gaps:
        return f"does not name the missing scenario {MISSING_SCENARIO} as an open gap"
    return ""


def pin_problem(row: dict) -> str:
    """The pin check must claim exactly the scenarios whose tests its filters name."""
    if row.get("kind") != "command" or row.get("severity") != "P0":
        return f"{PIN_CHECK} is not a P0 command check"
    command = str(row.get("command") or "")
    tokens = shlex.split(command)
    filters = [tokens[i + 1] for i, token in enumerate(tokens[:-1]) if token == "--filter"]
    sha = tokens[tokens.index("--merge-sha") + 1] if "--merge-sha" in tokens[:-1] else ""
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        return f"{PIN_CHECK} names no 40-hex merge SHA"
    whole = (
        f"python3 -I scripts/verify-project.py --ci-evidence-pin T0 --check-id {PIN_CHECK} "
        + " ".join(f"--filter '{item}'" for item in filters)
        + f" --merge-sha {sha}"
    )
    if command != whole or not filters:
        return f"{PIN_CHECK} command is not the plain pin validation"
    by_test = {want["test"]: sid for sid, want in EXPECTED.items()}
    foreign = [item for item in filters if item not in by_test]
    if foreign:
        return f"{PIN_CHECK} filters a test of no scenario: {foreign[0]}"
    proven = {by_test[item] for item in filters}
    claimed: set[str] = set()
    denied: set[str] = set()
    for clause in str(row.get("description") or "").split(";"):
        named = set(re.findall(r"\b(?:CTR|DI|DL|SF)-\d+\b", clause))
        if "not proven" in clause:
            denied |= named
        else:
            claimed |= named
        if "the T0 behavioural scenarios ran green" in clause:
            claimed |= set(EXPECTED)
    if claimed != proven:
        return f"{PIN_CHECK} description claims {sorted(claimed)}; its filters prove {sorted(proven)}"
    if denied != set(EXPECTED) - proven:
        return f"{PIN_CHECK} description does not say which scenarios are not proven"
    return ""


def manifest_problem(raw: str, items: list[tuple[str, str]]) -> str:
    """The first reason to refuse the manifest; empty when it is acceptable."""
    try:
        manifest = tomllib.loads(raw)
    except tomllib.TOMLDecodeError as error:
        return f"is not valid TOML: {error}"
    project = manifest.get("project") or {}
    if project.get("evidence_class") != "behavioural":
        return f"evidence_class is {project.get('evidence_class')!r}, expected behavioural"
    rows = manifest.get("scenario") or []
    ids = [str(row.get("id") or "") for row in rows]
    if ids != list(EXPECTED):
        return f"scenario ids are {ids}, expected {list(EXPECTED)}"
    for row in rows:
        sid = row["id"]
        if set(row) != {"id", "surface", "wp", "test", "description", "command"}:
            return f"{sid} has fields {sorted(row)}"
        want = {**EXPECTED[sid], "command": COMMANDS[sid], "surface": "code"}
        for field, value in want.items():
            if row[field] != value:
                return f"{sid} {field} is {row[field]!r}, expected {value!r}"
        if not row["description"].strip():
            return f"{sid} has no description"
    checks = manifest.get("check") or []
    check_ids = [str(row.get("id")) for row in checks]
    if sorted(check_ids) != sorted(CHECKS):
        return f"check ids differ: {sorted(set(check_ids) ^ CHECKS) or 'a duplicate id'}"
    gates = [str(item) for item in project.get("gate_checks") or []]
    if sorted(gates) != sorted(CHECKS):
        return f"gate_checks differ: {sorted(set(gates) ^ CHECKS) or 'a duplicate id'}"
    by_id = {str(row["id"]): row for row in checks}
    for identifier, kind in (
        ("T0-scope-coverage", "scope_coverage"),
        ("T0-scope-packages", "scope_covers_open_packages"),
    ):
        row = by_id[identifier]
        if set(row) != {"id", "check", "severity", "description"}:
            return f"{identifier} has fields {sorted(row)}"
        if row["check"] != kind or row["severity"] != "P0":
            return f"{identifier} is not a P0 {kind} check"
    for identifier in META_IDS + ["svc-10.1", "svc-10.4", "svc-11.1", "svc-11.4", "svc-12.1", "svc-12.4"]:
        if identifier not in raw:
            return f"does not record the dropped id {identifier}"
    return pin_problem(by_id[PIN_CHECK]) or scope_problem(manifest, raw, items)


def scope_row(kind: str, ref: str, scenarios: list[str]) -> str:
    listed = ", ".join(f'"{sid}"' for sid in scenarios)
    return f'\n[[scope]]\nkind = "{kind}"\nid = "{ref}"\nscenarios = [{listed}]\n'


def tampered(raw: str, items: list[tuple[str, str]]) -> list[tuple[str, str, str]]:
    """Tampered copies of the manifest: (name, text, the reason that must refuse it)."""
    result = []
    for kind, ref in items:
        result.append((
            f"{ref} mapped to every scenario", raw + scope_row(kind, ref, list(EXPECTED)),
            f"maps {kind} {ref}, but no scenario tests its whole subject",
        ))
        result.append((
            f"{ref} gap dropped", re.sub(rf"^#   {re.escape(ref)}(?=\s)", "#   x", raw, flags=re.M),
            f"does not name its unmapped {kind} {ref} ",
        ))
    for sid, want in EXPECTED.items():
        start = raw.index(f'[[scenario]]\nid = "{sid}"\n')
        end = raw.index("\n\n", start)
        block = raw[start:end]
        for name, changed, reason in (
            ("no test", block.replace(f'test = "{want["test"]}"\n', ""), f"{sid} has fields"),
            ("another test", block.replace(want["test"], "crates/x/tests/x.rs::x"), f"{sid} test is"),
            ("another package", block.replace(want["wp"], T0_ID), f"{sid} wp is"),
            ("command true", block.replace(COMMANDS[sid], "true"), f"{sid} command is"),
            ("row dropped", "", "scenario ids are"),
        ):
            result.append((f"{sid}: {name}", raw[:start] + changed + raw[end:], reason))
    pin = next(row for row in tomllib.loads(raw)["check"] if row["id"] == PIN_CHECK)
    command, description = pin["command"], pin["description"]
    first = shlex.split(command)[shlex.split(command).index("--filter") + 1]
    sha = shlex.split(command)[-1]
    result += [
        ("pin: true", raw.replace(command, "true"), "names no 40-hex merge SHA"),
        ("pin: masked", raw.replace(command, f"{command} || true"), "is not the plain pin"),
        ("pin: no merge SHA", raw.replace(f" --merge-sha {sha}", ""), "names no 40-hex merge SHA"),
        ("pin: test of no scenario", raw.replace(f"--filter '{first}'", "--filter 'crates/x/tests/x.rs::x'"), "filters a test of no scenario"),
        ("pin: claims all", raw.replace(description, "the T0 behavioural scenarios ran green"), "description claims"),
        ("pin: claims one more", raw.replace(description, "the test of SF-3 ran green;" + description), "description claims"),
        ("pin: hides the rest", raw.replace(description, description.split(";")[0]), "does not say which"),
        ("DI-4 gap dropped", raw.replace("#   DI-4 ", "#   x "), "missing scenario DI-4"),
        ("dropped id not recorded", raw.replace("T0-REC.4", "x"), "dropped id T0-REC.4"),
        ("scope packages ungated", raw.replace('"T0-scope-packages", ', "", 1), "gate_checks differ"),
        ("scope packages weaker", raw.replace('check = "scope_covers_open_packages"', 'check = "project_baseline"'), "T0-scope-packages is not"),
        ("kind alias", raw + scope_row("requirements", "RQ-11", ["SF-3"]), "maps requirements RQ-11, but"),
        ("ref for id", raw + scope_row("requirement", "RQ-11", ["SF-3"]).replace("\nid =", "\nref ="), "scope row has fields"),
        ("evidence class", raw.replace('evidence_class = "behavioural"', 'evidence_class = "paperwork"'), "evidence_class is"),
    ]
    return result


def scenario_t0m1() -> None:
    raw = MANIFEST.read_text(encoding="utf-8")
    items = scope_items()
    problem = manifest_problem(raw, items)
    if problem:
        fail(f"T0M.1 the T0 manifest {problem}")
    if manifest_problem(raw + "\n# x\n", items):
        fail("T0M.1 a harmless comment is refused")
    copies = tampered(raw, items)
    for name, text, reason in copies:
        if text == raw:
            fail(f"T0M.1 control `{name}` changes nothing")
        found = manifest_problem(text, items)
        if reason not in found:
            fail(f"T0M.1 control `{name}` was not refused with `{reason}`: {found or 'accepted'}")
    ok(
        "T0M.1",
        f"the T0 manifest declares {len(EXPECTED)} scenarios with their test, work package and "
        f"command, maps no scope item, and names {len(items)} unmapped items and {MISSING_SCENARIO} "
        f"as open gaps; {len(copies)} tampered copies refused",
    )


# ── T0M.2 — a scenario command passes only on a recorded or executed pass ──────────────────


def scenario_t0m2() -> None:
    manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    pinned = json.loads((ROOT / PIN).read_text(encoding="utf-8")).get("tests_passed") or []
    passes = []
    for row in manifest["scenario"]:
        sid = row["id"]
        run = subprocess.run(row["command"].split(" "), cwd=ROOT, capture_output=True, text=True)
        if sid == "CTR-4":
            if run.returncode != 0:
                fail(f"T0M.2 {sid} command exited {run.returncode}: {run.stderr[-400:]}")
        elif run.returncode == 0:
            if f"ok: {sid} " not in run.stdout or row["test"] not in pinned:
                fail(f"T0M.2 {sid} passed, but the pin records no pass of {row['test']}: {run.stdout}")
        elif run.returncode != 1 or f"FAIL: {sid} not proven: " not in run.stdout:
            fail(f"T0M.2 {sid} exited {run.returncode} without saying it is not proven: {run.stdout}{run.stderr}")
        if run.returncode == 0:
            passes.append(sid)
    unknown = subprocess.run(["bash", PROOF, "svc-10.1"], cwd=ROOT, capture_output=True, text=True)
    if unknown.returncode != 2:
        fail(f"T0M.2 an undeclared id exited {unknown.returncode}, expected 2")

    sid = "SF-2"
    test = EXPECTED[sid]["test"]
    path, name = test.split("::")
    good = f"#[tokio::test]\nasync fn {name}() {{}}\n"
    row = next(item for item in manifest["check"] if item["id"] == PIN_CHECK)
    sha = shlex.split(row["command"])[-1]
    with tempfile.TemporaryDirectory(prefix="t0m2-") as tmp:
        base = pathlib.Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=base, capture_output=True, check=True)
        for relative in (PROOF, "acceptance/programme/T0.toml"):
            copy_file(relative, base)
        for folder in (ROOT / "scripts", ROOT / "scripts" / "ci"):
            for script in folder.glob("*.py"):
                copy_file(script.relative_to(ROOT).as_posix(), base)
        source = base / path
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text(good, encoding="utf-8")
        output = f"PASS {test}\n"
        pin = {
            "schema": "gate-evidence/v1", "project": "T0", "check_id": PIN_CHECK, "exit": 0,
            "commit": sha, "head_sha": sha, "run_id": "1", "ran_at": "2026-12-30T00:00:00Z",
            "filters": [test], "tests_passed": [test],
            "test_files": {path: sha256_file(source)},
            "source_files": {"scripts/verify-project.py": sha256_file(base / "scripts/verify-project.py")},
            "stdout": output, "stderr": "",
            "output_digest": "sha256:" + hashlib.sha256(output.encode()).hexdigest(),
        }

        def attempt(document, text=good):
            source.write_text(text, encoding="utf-8")
            (base / PIN).unlink(missing_ok=True)
            if document is not None:
                write_json(base / PIN, document)
            return subprocess.run(["bash", PROOF, sid], cwd=base, capture_output=True, text=True)

        accepted = attempt(pin)
        if accepted.returncode != 0 or f"ok: {sid} " not in accepted.stdout:
            fail(f"T0M.2 a recorded pass was refused: {accepted.stdout}{accepted.stderr}")
        other = "crates/api/tests/web_hosts.rs::another_test"
        for label, document, text, reason in (
            ("a test that is only defined, with no pin", None, good, "no CI evidence pin is recorded"),
            ("a pin that lists another test", {**pin, "filters": [other], "tests_passed": [other]}, good, "does not list"),
            ("a pin that did not record a pass", {**pin, "tests_passed": [other]}, good, "did not pass every named test"),
            ("a pin at another merge SHA", {**pin, "commit": "b" * 40, "head_sha": "b" * 40}, good, "is not the merge SHA"),
            ("a test changed after the pin", pin, good + "// changed\n", "a test file has changed"),
            ("an ignored test", pin, "#[ignore]\n" + good, "is #[ignore]d"),
            ("a missing test", pin, "fn another_test() {}\n", "does not define"),
        ):
            run = attempt(document, text)
            if run.returncode != 1 or f"FAIL: {sid} " not in run.stdout or reason not in run.stdout:
                fail(f"T0M.2 {label} was not refused with `{reason}`: {run.returncode} {run.stdout}{run.stderr}")
    ok(
        "T0M.2",
        f"{len(passes)} of {len(EXPECTED)} scenario commands pass at HEAD ({', '.join(passes)}); the "
        "others say they are not proven; a defined, ignored, missing or changed test and a pin for "
        "another test or SHA are refused",
    )


# ── T0M.3 — scope coverage fails on exactly the open gaps and passes once they are mapped ──


def load_verify_project():
    spec = importlib.util.spec_from_file_location(
        "verify_project_t0m", ROOT / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build_fixture(base: pathlib.Path) -> list[tuple[str, str]]:
    """A record whose approved scope baseline carries T0's requirements, B5 and live nodes."""
    items = [item for item in scope_items() if item[0] != "output" or item[1] in LIVE_NODES]
    (base / ".git").mkdir()
    data = base / "docs" / "design" / "data"
    write_json(data / "programme.json", {"projects": [{
        "key": "T0", "id": T0_ID, "programme_id": "prog-1", "status": "active", "meta": {"tranche": 0},
    }]})
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "msp.json", {"project_baselines": [{
        "id": "baseline-t0", "project_id": T0_ID, "kind": "scope",
        "approved_by": "approver-1", "taken_by": "taker-1",
        "snapshot": {
            "frozen": True, "project_id": T0_ID,
            "register": [
                {"id": f"id-{ref}", "code": ref, "kind": kind, "title": ref}
                for kind, ref in items if kind != "output"
            ],
            "wbs": [{"id": ref, "title": ref} for kind, ref in items if kind == "output"],
        },
    }]})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(data / "manifest.json", {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-30T00:00:00Z"})
    docs = base / "docs" / "design" / "docs"
    docs.mkdir(parents=True)
    (docs / "outputs.js").write_text('window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8")
    return items


def scenario_t0m3() -> None:
    module = load_verify_project()
    raw = MANIFEST.read_text(encoding="utf-8")

    with tempfile.TemporaryDirectory(prefix="t0m3-") as tmp:
        base = pathlib.Path(tmp)
        items = build_fixture(base)

        def coverage(text: str, drop: str = "") -> tuple[bool, str]:
            """check_scope_coverage on `text`, with a passing run for every scenario but `drop`."""
            path = base / "acceptance" / "programme" / "T0.toml"
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
            manifest = tomllib.loads(text)
            files = {"acceptance/programme/T0.toml": sha256_file(path)}
            for script, _source in module._manifest_command_scripts(manifest):  # noqa: SLF001
                files[script] = sha256_file(copy_file(script, base))
            write_json(base / "docs" / "evidence" / "rework" / "T0" / "scenario-runs.json", {
                "schema": "scenario-runs/v1", "project": "T0",
                "snapshot": {"git_sha": SNAPSHOT_SHA}, "source_sha": SOURCE_SHA,
                "scenario_files": files,
                "runs": [
                    {"id": f"run-{row['id']}", "command": row["command"], "status": "passed",
                     "exit": 0, "scenario_keys": [row["id"]]}
                    for row in manifest["scenario"] if row["id"] != drop
                ],
            })
            snapshot = module.Snapshot(base / "docs" / "design" / "data")
            snapshot.acceptance_manifest = manifest
            snapshot.acceptance_manifest_path = path
            return module.check_scope_coverage(snapshot, "T0", {})

        passed, why = coverage(raw)
        reported = re.findall(r"baseline (requirement|benefit|output) (\S+?): \S* ?maps to no", why)
        if passed or sorted(reported) != sorted(items) or why.count(";") != len(items) - 1:
            fail(f"T0M.3 scope coverage did not fail on exactly the open gaps: {why}")

        mapped = raw + "".join(scope_row(kind, ref, ["CTR-1"]) for kind, ref in items)
        passed, why = coverage(mapped)
        if not passed or f"{len(items)} baseline item(s) map to {len(EXPECTED)} @verify" not in why:
            fail(f"T0M.3 scope coverage failed on a copy that maps every item: {why}")
        for kind, ref in items:
            passed, why = coverage(mapped.replace(scope_row(kind, ref, ["CTR-1"]), "", 1))
            if passed or f"baseline {kind} {ref}: " not in why:
                fail(f"T0M.3 dropping the {ref} row was not refused naming it: {why}")
        passed, why = coverage(mapped, drop="SF-4")
        if passed or "SF-4" not in why:
            fail(f"T0M.3 dropping the SF-4 run was not refused naming it: {why}")
    ok(
        "T0M.3",
        f"check_scope_coverage fails for T0 on exactly its {len(items)} open gaps, passes on a "
        "fixture copy that maps them, and fails naming the item or SF-4 when a row or a run is removed",
    )


SCENARIOS = {"T0M.1": scenario_t0m1, "T0M.2": scenario_t0m2, "T0M.3": scenario_t0m3}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
