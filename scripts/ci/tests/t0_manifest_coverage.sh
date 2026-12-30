#!/usr/bin/env bash
# T0 (#4299, #4451) — the T0 acceptance manifest: one real test per scenario, no scope row that a
# scenario does not support, and every open gap named.
#
# scope_coverage counts any [[scope]] row as covered, so this harness refuses a row unless
# SUBJECT_ROWS lists it, and SUBJECT_ROWS lists an item only when scenarios test its whole subject.
# Today it is empty: T0-scope-coverage must fail on exactly the named gaps.
#
# @verify=T0M.1 — the T0 manifest declares exactly the 19 scenarios with their Rust test, live work package and command, exactly the expected check ids, a pin description that claims only the tests its filters name, no scope row for an item that is tested only in part, and every such item, DI-4 and the dropped ids by name under a fixed heading; the plan and the manifest carry exactly the 37 items this harness lists; the SF-1 description states no count and says that some actions have no declared status; every description and every open gap text is the pinned one in fixtures/t0_manifest_texts.json; every tampered copy is refused for its own reason
# @verify=T0M.2 — a Rust scenario command exits 0 only when the CI evidence pin or a named-test receipt is a consistent record of a pass of exactly this test, on the test file git holds at the commit in the file, and its ok line says that the run itself is not checked; a test that is only defined, ignored, missing or changed since, an inconsistent pin and a receipt that is malformed or records anything but one pass are refused; an unknown id exits 2
# @verify=T0M.3 — verify-project.py:check_scope_coverage fails for T0 on exactly the open gaps on a fixture record that carries them, passes on a fixture copy that maps them, and then fails naming the item or the scenario when a scope row or a run is removed
# @verify=T0M.4 — these inconsistent evidence files are refused for every Rust scenario: a pin that lists every test and its current digest over output without their PASS lines, a pin or receipt with a wrong or missing commit or a changed test file, and a receipt of ignored, absent, self-skipped or failed tests or of another repository; a consistent pin and a consistent receipt on the same files are accepted, also when written by hand as here, so acceptance does not show that a run exists
#
# The texts in fixtures/t0_manifest_texts.json detect drift, not truth.
# Offline: temp snapshots, pins and receipts only; no network, no database, no compile.
# Usage: bash scripts/ci/tests/t0_manifest_coverage.sh [T0M.1|T0M.2|T0M.3|T0M.4]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|T0M.1|T0M.2|T0M.3|T0M.4) ;;
  *) echo "t0_manifest_coverage: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import difflib
import hashlib
import importlib.util
import json
import os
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
RECEIPT = "docs/evidence/rework/T0/wp-test-evidence.json"
PIN_CHECK = "T0-ci-evidence-pin"
# The reviewed wording of every description and open gap. A new claim needs an edit there as well.
TEXTS = ROOT / "scripts" / "ci" / "tests" / "fixtures" / "t0_manifest_texts.json"

# The live work packages of T0 and, for each, its scenarios and their tests.
WORK_PACKAGES = {
    "01a2c138-0f51-7c38-88b0-54434917efd8": {
        "CTR-1": "crates/actions/tests/togaf_phase_g.rs::the_design_gate_requires_the_phase_g_review",
        "CTR-2": "crates/actions/tests/plan_spine.rs::a_wbs_create_after_a_baseline_requires_an_approved_change",
        "CTR-3": "crates/actions/tests/plan_spine.rs::a_project_baseline_change_cannot_self_approve",
        "CTR-4": "crates/actions/tests/work_package_pr.rs::open_pr_refuses_sequencing_tranche_and_baseline",
        "CTR-5": "crates/api/tests/pm_baseline_change.rs::a_new_baseline_without_a_change_request_is_refused",
        "CTR-6": "crates/api/tests/pm_baseline_change.rs::approved_change_request_advances_the_baseline",
        "CTR-7": "crates/actions/tests/plan_spine.rs::a_baseline_does_not_move_when_rows_change",
        "CTR-8": "crates/actions/tests/write_path.rs::contract_cannot_self_approve",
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
REQUIREMENTS = ["RQ-01", "RQ-05", "RQ-11"]
BENEFITS = ["B5"]
PLAN_DELIVERABLE = "96ab38c1-a694-5b39-9f48-b6b406c1b4ab"
DOCUMENTS = [
    f"T0:{name}"
    for name in (
        "project-brief", "evidence", "inception-analysis", "architecture-analysis",
        "architecture-design", "architecture-artifact", "statement-of-architecture-work",
        "delivery-contract", "compliance-review", "project-wbs", "project-baseline",
        "project-registers", "change-control", "user-stories", "acceptance-criteria",
        "definition-of-ready", "definition-of-done", "closure-review",
    )
]
# Every scope item of T0. The plan must carry exactly these, so an item cannot vanish from the
# plan and the manifest together.
ITEMS = (
    [("requirement", ref) for ref in REQUIREMENTS]
    + [("benefit", ref) for ref in BENEFITS]
    + [("output", ref) for ref in [PLAN_DELIVERABLE, *DOCUMENTS, *LIVE_NODES]]
)
# The `# OPEN GAP:` paragraphs of the manifest: each fixed heading and the ids under it.
GAPS = {
    "one scenario of the delivery-item work package has no test yet, so that package stays open:":
        [MISSING_SCENARIO],
    "these requirements are not mapped, because their scenarios test only a part:": REQUIREMENTS,
    "this benefit is not mapped:": BENEFITS,
    "the deliverable is not mapped. It needs all of its work packages proved:":
        [PLAN_DELIVERABLE, LIVE_DELIVERABLE],
    "these live work packages are not mapped, because their scenarios test only a part:":
        list(WORK_PACKAGES),
    "no scenario covers these live phases:": LIVE_NODES[1 + len(WORK_PACKAGES):],
    "these declared outputs are documents, and no scenario tests a document's content:": DOCUMENTS,
}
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


def plan_items(plan: dict) -> list[tuple[str, str]]:
    """T0's requirements, benefits, deliverable and declared outputs in the plan, and its live nodes."""
    project = next(row for row in plan["projects"] if row["key"] == "T0")
    return (
        [("requirement", str(ref)) for ref in project["requirements"]]
        + [("benefit", str(ref)) for ref in project["benefits"]]
        + [("output", str(ref)) for ref in project["wbs"]["deliverables"]]
        + [("output", str(ref)) for ref in project["declared_outputs"]]
        + [("output", node) for node in LIVE_NODES]
    )


def items_problem(items: list[tuple[str, str]]) -> str:
    """The plan's items must be exactly ITEMS, in either direction."""
    for kind, ref in sorted(set(ITEMS) - set(items)):
        return f"the plan does not carry the {kind} {ref} of T0"
    for kind, ref in sorted(set(items) - set(ITEMS)):
        return f"the plan carries the {kind} {ref} of T0, which this harness does not list"
    return "" if len(items) == len(ITEMS) else "the plan lists an item of T0 twice"


def gap_paragraphs(raw: str) -> list[tuple[str, dict[str, str]]]:
    """(heading, {id: its text}) of each `# OPEN GAP:` comment paragraph; a repeated id is kept as `id (again)`."""
    paragraphs: list[tuple[str, dict[str, str]]] = []
    inside = False
    for line in raw.splitlines():
        if not line.startswith("# ") or line.startswith("# ──"):
            inside = False
            continue
        if line.startswith("# OPEN GAP:"):
            inside = True
            paragraphs.append((line.removeprefix("# OPEN GAP:").strip(), {}))
            continue
        if not inside:
            continue
        heading, entries = paragraphs[-1]
        listed = re.match(r"#   (\S+)(.*)", line)
        if listed:
            name = listed.group(1)
            entries[f"{name} (again)" if name in entries else name] = listed.group(2)
        elif entries:
            entries[list(entries)[-1]] += " " + line.removeprefix("#").strip()
        else:
            paragraphs[-1] = (f"{heading} {line.removeprefix('#').strip()}", entries)
    return paragraphs


def scope_problem(manifest: dict, raw: str) -> str:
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
    paragraphs = gap_paragraphs(raw)
    headings = [heading for heading, _entries in paragraphs]
    if headings != list(GAPS):
        differ = [text for text in headings if text not in GAPS] or [text for text in GAPS if text not in headings]
        return f"the open gap headings differ: {differ or 'their order'}"
    for heading, entries in paragraphs:
        for ref in GAPS[heading]:
            if ref not in entries:
                return f"does not name {ref} as an open gap under `{heading}`"
        for ref in entries:
            if ref not in GAPS[heading]:
                return f"names {ref} as an open gap under `{heading}`, where this harness does not list it"
        for ref in REQUIREMENTS:
            if ref in entries and "Not tested: " not in entries[ref]:
                return f"does not say what is not tested of {ref}"
    return ""


def manifest_texts(manifest: dict, raw: str) -> dict[str, str]:
    """Every text of the manifest that says what is or is not proven, by a readable name."""
    texts = {"project gate": str((manifest.get("project") or {}).get("gate"))}
    for kind in ("check", "scenario"):
        for row in manifest.get(kind) or []:
            texts[f"{row['id']} description"] = str(row.get("description"))
    for _heading, entries in gap_paragraphs(raw):
        for ref, text in entries.items():
            texts[f"{ref} gap"] = " ".join(text.split())
    return texts


def text_difference(pinned: str, found: str) -> str:
    """The changed words, `[-pinned-]{+found+}`, each with a few words around it."""
    old, new = pinned.split(), found.split()
    parts = []
    for group in difflib.SequenceMatcher(None, old, new, autojunk=False).get_grouped_opcodes(4):
        words: list[str] = []
        for tag, i1, i2, j1, j2 in group:
            if tag == "equal":
                words += old[i1:i2]
                continue
            removed, added = " ".join(old[i1:i2]), " ".join(new[j1:j2])
            words.append((f"[-{removed}-]" if removed else "") + (f"{{+{added}+}}" if added else ""))
        parts.append(" ".join(words))
    return " ... ".join(parts) or "only the white space differs"


def text_problem(manifest: dict, raw: str) -> str:
    pinned = json.loads(TEXTS.read_text(encoding="utf-8"))
    if "drift, not truth" not in pinned.pop("_about", ""):
        return f"{TEXTS.name} does not say that it detects drift, not truth"
    found = manifest_texts(manifest, raw)
    if set(found) != set(pinned):
        return f"the texts differ from those {TEXTS.name} pins: {sorted(set(found) ^ set(pinned))}"
    for name, text in found.items():
        if text != pinned[name]:
            return f"the {name} differs from {TEXTS.name}: {text_difference(pinned[name], text)}"
    return ""


# The parity test (SF-1) gives each registered action a sample. Only a sample with a declared
# status shows whether the action succeeded or was refused, so the description must say that others
# have none. It may state no count: the test asserts none, and each new action would make it wrong.
PARITY = EXPECTED["SF-1"]["test"].split("::")[0]
SAMPLE = re.compile(
    r'\b(?:plain|on_prepared|prepared_fields?|read_of)\(\s*"(?P<call>[^"]+)"'
    r'|\bSample \{\s*name: "(?P<row>[^"]+)"'
    r"|(?P<wrap>\bexpecting\()(?P<own>\s*sample\b)?"
    r"|\bexpect_status(?:: | = )Some\((?P<status>\d+)\)"
)
TOKEN = re.compile(r'r(#+)".*?"\1|"(?:\\.|[^"\\])*"|//[^\n]*|[(){}\[\]]', re.S)


def parity_statuses(source: str) -> dict[str, set[int]]:
    """The declared statuses of every sampled action; an empty set when it declares none."""
    body = ""
    for name in ["samples", *re.findall(r"\nfn (\w+_samples)\(", source)]:
        start = source.index(f"\nfn {name}(")
        body += source[start:source.index("\n}\n", start)].split("{", 1)[1] + "\n"
    body = TOKEN.sub(lambda match: "" if match[0].startswith("//") else match[0], body)
    found: list[tuple[str, set[int]]] = []
    wrapped = (0, 0)
    for match in SAMPLE.finditer(body):
        if name := match["call"] or match["row"]:
            found.append((name, {wrapped[1]} if match.start() < wrapped[0] else set()))
        elif match["wrap"]:
            depth = 0
            for token in TOKEN.finditer(body, match.end("wrap") - 1):
                depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(token[0], 0)
                if depth == 0:
                    break
            status = int(re.search(r"(\d{3}),?\s*$", body[match.start():token.start()])[1])
            if match["own"]:
                found[-1][1].add(status)
            else:
                wrapped = (token.start(), status)
        else:
            found[-1][1].add(int(match["status"]))
    result: dict[str, set[int]] = {}
    for name, statuses in found:
        result.setdefault(name, set()).update(statuses)
    return result


def parity_problem(description: str) -> str:
    statuses = parity_statuses((ROOT / PARITY).read_text(encoding="utf-8"))
    listed = json.loads((ROOT / "docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"]
    if set(statuses) != set(listed):
        return f"the parity samples and the action list differ: {sorted(set(statuses) ^ set(listed))[:5]}"
    if statuses["projects.execute"]:
        return "projects.execute declares a status, which the test does not check"
    if count := re.search(r"\d+", description):
        return f"SF-1 description states the count {count[0]}, which the parity test does not assert"
    if not all(statuses.values()) and "Where it declares none" not in description:
        return "SF-1 description does not say that some actions have no declared status"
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


def manifest_problem(raw: str) -> str:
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
    sf1 = next(row["description"] for row in rows if row["id"] == "SF-1")
    return (
        pin_problem(by_id[PIN_CHECK]) or scope_problem(manifest, raw) or parity_problem(sf1)
        or text_problem(manifest, raw)
    )


def scope_row(kind: str, ref: str, scenarios: list[str]) -> str:
    listed = ", ".join(f'"{sid}"' for sid in scenarios)
    return f'\n[[scope]]\nkind = "{kind}"\nid = "{ref}"\nscenarios = [{listed}]\n'


def tampered(raw: str) -> list[tuple[str, str, str]]:
    """Tampered copies of the manifest: (name, text, the reason that must refuse it)."""
    result = []
    for kind, ref in ITEMS:
        result.append((
            f"{ref} mapped to every scenario", raw + scope_row(kind, ref, list(EXPECTED)),
            f"maps {kind} {ref}, but no scenario tests its whole subject",
        ))
        result.append((
            f"{ref} gap dropped", re.sub(rf"^#   {re.escape(ref)}(?=\s)", "#   x", raw, flags=re.M),
            f"does not name {ref} as an open gap",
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
        ("DI-4 gap dropped", raw.replace("#   DI-4 ", "#   x "), "does not name DI-4 as an open gap"),
        ("an unknown gap", raw.replace("#   B5 ", "#   B6 one more\n#   B5 "), "names B6 as an open gap"),
        ("a gap named twice", raw.replace("#   B5 ", "#   B5 one more\n#   B5 "), "names B5 (again) as"),
        ("RQ-11 with no open part", raw.replace("Not tested: a new\n", "Also a new\n"), "is not tested of RQ-11"),
        ("SF-1 without its limit", raw.replace("Where it declares none", "Always"), "SF-1 description does not say"),
        ("SF-1 with a count", raw.replace("Every registered action is", "All 1548 registered actions are"), "SF-1 description states the count 1548"),
        ("dropped id not recorded", raw.replace("T0-REC.4", "x"), "dropped id T0-REC.4"),
        ("scope packages ungated", raw.replace('"T0-scope-packages", ', "", 1), "gate_checks differ"),
        ("scope packages weaker", raw.replace('check = "scope_covers_open_packages"', 'check = "project_baseline"'), "T0-scope-packages is not"),
        ("kind alias", raw + scope_row("requirements", "RQ-11", ["SF-3"]), "maps requirements RQ-11, but"),
        ("ref for id", raw + scope_row("requirement", "RQ-11", ["SF-3"]).replace("\nid =", "\nref ="), "scope row has fields"),
        ("evidence class", raw.replace('evidence_class = "behavioural"', 'evidence_class = "paperwork"'), "evidence_class is"),
    ]
    manifest = tomllib.loads(raw)
    for row in [*manifest["check"], *manifest["scenario"]]:
        wording = f'description = "{row["description"]}"'
        result.append((
            f"{row['id']} says more", raw.replace(wording, wording[:-1] + ' Nothing is left open."'),
            f"the {row['id']} description differs from {TEXTS.name}: ",
        ))
    for ref in (ref for refs in GAPS.values() for ref in refs):
        result.append((
            f"{ref} gap says more", re.sub(rf"^(#   {re.escape(ref)}(?=\s).*)$", r"\1 (closed)", raw, flags=re.M),
            f"the {ref} gap differs from {TEXTS.name}: ",
        ))
    di1 = next(row["description"] for row in manifest["scenario"] if row["id"] == "DI-1")
    result += [
        ("DI-1 claims the whole standard", raw.replace(di1, "The whole delivery-item standard is proven"),
         "the DI-1 description differs from"),
        ("RQ-01 has nothing left to test",
         re.sub(r"Not tested: DI-4, the three\n#     .*\n", "Not tested: nothing\n", raw), "the RQ-01 gap differs from"),
        ("another gate", raw.replace('gate = "a job is created', 'gate = "no job is created'), "[-a-]{+no+} job is created in"),
    ]
    for heading, refs in GAPS.items():
        # The heading may be wrapped over two comment lines.
        found = re.search(r"# OPEN GAP: " + re.escape(heading).replace(r"\ ", r"(?: |\n# )"), raw)
        result += [
            (f"heading of {refs[0]} turned round",
             raw.replace(found.group(0), "# OPEN GAP: none remain; these are fully proven:"), "gap headings differ"),
            (f"heading of {refs[0]} not a gap",
             raw.replace(found.group(0), found.group(0).replace("OPEN GAP", "Closed")), "gap headings differ"),
        ]
    return result


def scenario_t0m1() -> None:
    raw = MANIFEST.read_text(encoding="utf-8")
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    problem = items_problem(plan_items(plan)) or manifest_problem(raw)
    if problem:
        fail(f"T0M.1 the T0 manifest: {problem}")
    if sorted([*SUBJECT_ROWS, *((kind, ref) for kind, ref in ITEMS if any(ref in refs for refs in GAPS.values()))]) != sorted(ITEMS):
        fail("T0M.1 SUBJECT_ROWS and GAPS do not divide ITEMS")
    if manifest_problem(raw + "\n# x\n"):
        fail("T0M.1 a harmless comment is refused")
    copies = tampered(raw)
    for name, text, reason in copies:
        if text == raw:
            fail(f"T0M.1 control `{name}` changes nothing")
        found = manifest_problem(text)
        if reason not in found:
            fail(f"T0M.1 control `{name}` was not refused with `{reason}`: {found or 'accepted'}")
    # An item that leaves the plan, or enters it, is refused whatever the manifest says.
    plans = 0
    for field in ("requirements", "benefits", "declared_outputs", "deliverables"):
        for change in ("dropped", "added", "twice"):
            changed = json.loads(json.dumps(plan))
            project = next(row for row in changed["projects"] if row["key"] == "T0")
            refs = (project["wbs"] if field == "deliverables" else project)[field]
            if change == "dropped":
                reason = f" {refs.pop()} of T0"
            elif change == "added":
                refs.append("X-1")
                reason = " X-1 of T0, which this harness does not list"
            else:
                refs.append(refs[0])
                reason = "lists an item of T0 twice"
            found = items_problem(plan_items(changed))
            if reason not in found:
                fail(f"T0M.1 {field} {change} in the plan was not refused: {found or 'accepted'}")
            plans += 1
    ok(
        "T0M.1",
        f"the T0 manifest declares {len(EXPECTED)} scenarios with their test, work package and "
        f"command, maps no scope item, and names the {len(ITEMS)} listed items and {MISSING_SCENARIO} "
        f"as open gaps; {len(copies)} tampered manifests and {plans} tampered plans refused",
    )


# ── T0M.2 — a scenario command passes only on a recorded or executed pass ──────────────────


def fixture_commit(base: pathlib.Path) -> str:
    """Commit everything under `base` in its own repository; the commit's sha."""
    env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")} | {
        "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_AUTHOR_NAME": "fixture", "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
        "GIT_COMMITTER_NAME": "fixture", "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
    }
    for argv in (["init", "-q"], ["add", "."], ["commit", "-q", "-m", "the run"], ["rev-parse", "HEAD"]):
        done = subprocess.run(["git", *argv], cwd=base, env=env, capture_output=True, text=True)
        if done.returncode != 0:
            fail(f"T0M.2 the fixture repository: git {argv[0]} exited {done.returncode}: {done.stderr}")
    return done.stdout.strip()


def scenario_t0m2() -> None:
    manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    recorded = json.loads((ROOT / PIN).read_text(encoding="utf-8")).get("tests_passed") or []
    recorded = [item.split("::")[-1] for item in recorded]
    if (ROOT / RECEIPT).is_file():
        rows = json.loads((ROOT / RECEIPT).read_text(encoding="utf-8")).get("tests") or []
        recorded += [
            str(row.get("test")).split("::")[-1] for row in rows if isinstance(row, dict) and row.get("result") == "ok"
        ]
    passes = []
    for row in manifest["scenario"]:
        sid = row["id"]
        run = subprocess.run(row["command"].split(" "), cwd=ROOT, capture_output=True, text=True)
        if run.returncode == 0:
            if f"ok: {sid} " not in run.stdout or row["test"].split("::")[-1] not in recorded:
                fail(f"T0M.2 {sid} exited 0, but no pass of {row['test']} is recorded: {run.stdout}")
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
    crate = pathlib.PurePath(path).parents[1].as_posix()
    good = f"#[tokio::test]\nasync fn {name}() {{}}\n"
    tested, tested_text = f"{crate}/src/lib.rs", "// the code under test\n"
    check = next(item for item in manifest["check"] if item["id"] == PIN_CHECK)
    refused = 0
    with tempfile.TemporaryDirectory(prefix="t0m2-") as tmp:
        base = pathlib.Path(tmp)
        for relative in (PROOF, "acceptance/programme/T0.toml", f"{crate}/Cargo.toml", f"{crate}/tests/all.rs"):
            copy_file(relative, base)
        for folder in (ROOT / "scripts", ROOT / "scripts" / "ci"):
            for script in folder.glob("*.py"):
                copy_file(script.relative_to(ROOT).as_posix(), base)
        (base / path).write_text(good, encoding="utf-8")
        (base / crate / "src").mkdir()
        (base / tested).write_text(tested_text, encoding="utf-8")
        sha = fixture_commit(base)
        toml = base / "acceptance/programme/T0.toml"
        toml.write_text(
            toml.read_text(encoding="utf-8").replace(shlex.split(check["command"])[-1], sha), encoding="utf-8"
        )
        full = f"web_hosts::{name}"
        passed_line = f"checks-shard (1)\tnextest run\tPASS [   1.000s] ( 7/9) conveyor-api::integration {full}\n"

        def digest(text: str) -> str:
            return "sha256:" + hashlib.sha256(text.encode()).hexdigest()

        def pin(**changes) -> dict:
            document = {
                "schema": "gate-evidence/v1", "project": "T0", "check_id": PIN_CHECK, "exit": 0,
                "conclusion": "success", "commit": sha, "head_sha": sha, "run_id": "1",
                "ran_at": "2026-12-30T00:00:00Z", "filters": [test], "tests_passed": [test],
                "test_files": {path: digest(good)}, "source_files": {tested: digest(tested_text)},
                "stdout": passed_line, "stderr": "",
            } | changes
            return document | {"output_digest": digest(document["stdout"])}

        def receipt(row: dict | None = None, **changes) -> dict:
            named = {
                "package": "conveyor-api", "target": "integration", "test": full, "result": "ok",
                "cargo_exit": 0, "summary_agrees": True,
            } | (row or {})
            return {
                "schema": "wp-test-evidence/v1", "repository": "nonagenticai/conveyor",
                "ref": "refs/heads/fixture", "commit": sha, "run_id": "1", "run_attempt": "1",
                "passed": True, "tests": [named],
            } | changes

        def attempt(files: dict, text: str = good, code: str = tested_text):
            (base / path).write_text(text, encoding="utf-8")
            (base / tested).write_text(code, encoding="utf-8")
            for relative in (PIN, RECEIPT):
                (base / relative).unlink(missing_ok=True)
            for relative, document in files.items():
                write_json(base / relative, document)
            return subprocess.run(["bash", PROOF, sid], cwd=base, capture_output=True, text=True)

        for label, files, code, said in (
            ("a recorded pass in the pin", {PIN: pin()}, tested_text, "evidence file ci-evidence.json is consistent; the run itself is checked by the reviewer and by conveyor; 0 code files differ"),
            ("a recorded pass in the receipt", {RECEIPT: receipt()}, tested_text, "evidence file wp-test-evidence.json is consistent; the run itself is checked by the reviewer and by conveyor; 0 code files differ"),
            ("a receipt before a code change", {RECEIPT: receipt()}, "// changed\n", "; 1 code files differ"),
        ):
            run = attempt(files, code=code)
            if run.returncode != 0 or f"ok: {sid} " not in run.stdout or said not in run.stdout:
                fail(f"T0M.2 {label} was not accepted with `{said}`: {run.stdout}{run.stderr}")
        other = f"{path}::another_test"
        changed = good + "// changed\n"
        elsewhere = passed_line.replace("web_hosts::", "some_other_module::")
        for label, files, text, reason in (
            ("a test that is only defined", {}, good, "no CI evidence pin is recorded"),
            ("a pin that lists another test", {PIN: pin(filters=[other], tests_passed=[other])}, good, "does not list"),
            ("a pin that did not record a pass", {PIN: pin(tests_passed=[other])}, good, "did not pass every named test"),
            ("a pin at another merge SHA", {PIN: pin(commit="b" * 40, head_sha="b" * 40)}, good, "is not the merge SHA"),
            ("a pin with no run conclusion", {PIN: pin(conclusion=None)}, good, "records the run conclusion None"),
            ("a pin of a failed run", {PIN: pin(conclusion="failure")}, good, "records the run conclusion 'failure'"),
            ("a pin with no PASS line", {PIN: pin(stdout=f"PASS {test}\n")}, good, "has no PASS line of"),
            ("a pin of a namesake in another module", {PIN: pin(stdout=elsewhere)}, good, "has no PASS line of"),
            ("a test changed after the pin", {PIN: pin()}, changed, "a test file has changed"),
            ("a pin edited to the changed test", {PIN: pin(test_files={path: digest(changed)})}, changed, f"digest of {path} is not that"),
            ("a pin edited to other source", {PIN: pin(source_files={PROOF: "sha256:" + "0" * 64})}, good, "source file has changed"),
            ("a pin of a file that was never committed", {PIN: pin(source_files={PIN + ".x": digest("{}\n"), tested: digest(tested_text)}), PIN + ".x": {}}, good, "is not that of the file at"),
            ("a receipt of a failed test", {RECEIPT: receipt({"result": "FAILED"})}, good, "as 'FAILED', not ok"),
            ("a receipt of an ignored test", {RECEIPT: receipt({"result": "ignored"})}, good, "as 'ignored', not ok"),
            ("a receipt of an absent test", {RECEIPT: receipt({"result": "absent"})}, good, "as 'absent', not ok"),
            ("a receipt of a test that skipped", {RECEIPT: receipt({"result": "self-skipped"})}, good, "as 'self-skipped', not ok"),
            ("a receipt of a failed cargo run", {RECEIPT: receipt({"cargo_exit": 101})}, good, "the cargo run of"),
            ("a receipt whose summary differs", {RECEIPT: receipt({"summary_agrees": False})}, good, "the cargo run of"),
            ("a receipt of a namesake", {RECEIPT: receipt({"test": f"some_other_module::{name}"})}, good, "0 times, not once"),
            ("a receipt of another crate", {RECEIPT: receipt({"package": "conveyor-actions"})}, good, "0 times, not once"),
            ("a receipt that names the test twice", {RECEIPT: receipt(tests=receipt()["tests"] * 2)}, good, "2 times, not once"),
            ("a receipt of another repository", {RECEIPT: receipt(repository="x/conveyor")}, good, "is for repository"),
            ("a receipt of another schema", {RECEIPT: receipt(schema="wp-test-evidence/v2")}, good, "the receipt schema is"),
            ("a receipt with no schema", {RECEIPT: receipt(schema=None)}, good, "the receipt schema is None"),
            ("a receipt that is a list", {RECEIPT: [receipt()]}, good, "the receipt schema is None"),
            ("a receipt with no ref", {RECEIPT: receipt(ref=None)}, good, "ref None is not a branch or a tag"),
            ("a receipt of a pull request ref", {RECEIPT: receipt(ref="refs/pull/1/merge")}, good, "is not a branch or a tag"),
            ("a receipt of a bare branch name", {RECEIPT: receipt(ref="main")}, good, "is not a branch or a tag"),
            ("a receipt of an unnamed branch", {RECEIPT: receipt(ref="refs/heads/")}, good, "is not a branch or a tag"),
            ("a receipt that did not pass", {RECEIPT: receipt(passed=False)}, good, "records passed as False"),
            ("a receipt that does not say it passed", {RECEIPT: receipt(passed=None)}, good, "records passed as None"),
            ("a receipt that passed with 1", {RECEIPT: receipt(passed=1)}, good, "records passed as 1"),
            ("a receipt whose cargo exit is false", {RECEIPT: receipt({"cargo_exit": False})}, good, "the cargo run of"),
            ("a receipt with no cargo exit", {RECEIPT: receipt({"cargo_exit": None})}, good, "the cargo run of"),
            ("a receipt whose cargo exit is text", {RECEIPT: receipt({"cargo_exit": "0"})}, good, "the cargo run of"),
            ("a receipt with a null row", {RECEIPT: receipt(tests=[None])}, good, "tests are not a list of objects"),
            ("a receipt with a null row beside a good one", {RECEIPT: receipt(tests=[*receipt()["tests"], None])}, good, "tests are not a list of objects"),
            ("a receipt with no list of tests", {RECEIPT: receipt(tests={"a": 1})}, good, "tests are not a list of objects"),
            ("a receipt with no tests", {RECEIPT: receipt(tests=[])}, good, "0 times, not once"),
            ("a receipt with no run", {RECEIPT: receipt(run_id=None)}, good, "records no run_id"),
            ("a receipt at an unknown commit", {RECEIPT: receipt(commit="b" * 40)}, good, "is not in this repository"),
            ("a test changed after the receipt", {RECEIPT: receipt()}, changed, "is not the file that ran at"),
            ("an ignored test", {PIN: pin(), RECEIPT: receipt()}, "#[ignore]\n" + good, "is #[ignore]d"),
            ("a missing test", {PIN: pin(), RECEIPT: receipt()}, "fn another_test() {}\n", "does not define"),
        ):
            run = attempt(files, text)
            if run.returncode != 1 or f"FAIL: {sid} " not in run.stdout or reason not in run.stdout or run.stderr:
                fail(f"T0M.2 {label} was not refused with `{reason}`: {run.returncode} {run.stdout}{run.stderr}")
            refused += 1
    ok(
        "T0M.2",
        f"{len(passes)} of {len(EXPECTED)} scenario commands exit 0 at HEAD ({', '.join(passes) or 'none'}); the "
        f"others say they are not proven; on a fixture a consistent pin or receipt is "
        f"accepted and {refused} other states of the evidence or the test are refused",
    )


# ── T0M.3 — scope coverage fails on exactly the open gaps and passes once they are mapped ──


def load(name: str, relative: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build_fixture(base: pathlib.Path) -> list[tuple[str, str]]:
    """A record whose approved scope baseline carries T0's requirements, B5 and live nodes."""
    items = [item for item in ITEMS if item[0] != "output" or item[1] in LIVE_NODES]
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
    module = load("verify_project_t0m", "scripts/verify-project.py")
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


def scenario_t0m4() -> None:
    """The inconsistent files that were once accepted, on a copy of the real test files in their own repository."""
    tests = {sid: row["test"] for sid, row in EXPECTED.items() if ".rs::" in row["test"]}
    paths = sorted({test.split("::")[0] for test in tests.values()})
    crates = sorted({"/".join(path.split("/")[:2]) for path in paths})
    check = next(
        row for row in tomllib.loads(MANIFEST.read_text(encoding="utf-8"))["check"] if row["id"] == PIN_CHECK
    )
    proof = load("t0m4_evidence", "scripts/ci/ci_evidence_pin.py")

    def digest(raw: bytes) -> str:
        return "sha256:" + hashlib.sha256(raw).hexdigest()

    with tempfile.TemporaryDirectory(prefix="t0m4-") as tmp:
        base = pathlib.Path(tmp)
        for relative in [PROOF, *(f"{crate}/{name}" for crate in crates for name in ("Cargo.toml", "tests/all.rs"))]:
            copy_file(relative, base)
        for folder in (ROOT / "scripts", ROOT / "scripts" / "ci"):
            for script in folder.glob("*.py"):
                copy_file(script.relative_to(ROOT).as_posix(), base)
        source = f"{crates[0]}/Cargo.toml"
        texts = {path: (ROOT / path).read_bytes() for path in paths}
        for path in paths:
            (base / path).write_bytes(b"// before\n" + texts[path])
        earlier = fixture_commit(base)
        for path in paths:
            (base / path).write_bytes(texts[path])
        sha = fixture_commit(base)
        tree = proof.Tree(base, sha)
        named = {sid: proof.rust_test(test, tree) for sid, test in tests.items()}
        if None in named.values():
            fail(f"T0M.4 no test target holds {[sid for sid, found in named.items() if found is None]}")
        lines = "".join(
            f"PASS [   1.0s] (1/9) {package}{'' if target == 'lib' else '::' + target} {name}\n"
            for package, target, name in named.values()
        )
        output = "PASS [   1.0s] (1/9) conveyor-actions::integration other::another_test\n"

        def pin(**changes) -> dict:
            document = {
                "schema": "gate-evidence/v1", "project": "T0", "check_id": PIN_CHECK, "exit": 0,
                "conclusion": "success", "commit": sha, "head_sha": sha, "run_id": "1",
                "ran_at": "2026-12-30T00:00:00Z", "filters": sorted(tests.values()),
                "tests_passed": sorted(tests.values()),
                "test_files": {path: digest((base / path).read_bytes()) for path in paths},
                "source_files": {source: digest((base / source).read_bytes())},
                "stdout": lines, "stderr": "",
            } | changes
            return document | {"output_digest": digest(document["stdout"].encode())}

        def receipt(result: str = "ok", **changes) -> dict:
            return {
                "schema": "wp-test-evidence/v1", "repository": "nonagenticai/conveyor",
                "ref": "refs/heads/fixture", "commit": sha, "run_id": "1", "run_attempt": "1", "passed": True,
                "tests": [
                    {"package": package, "target": target, "test": name, "result": result,
                     "cargo_exit": 0, "summary_agrees": True}
                    for package, target, name in named.values()
                ],
            } | changes

        def verdicts(relative: str, document, merge_sha: str = sha) -> dict[str, str]:
            """The line that the proof harness prints for each Rust scenario."""
            for other in (PIN, RECEIPT):
                (base / other).unlink(missing_ok=True)
            write_json(base / relative, document())
            write = (base / "acceptance/programme/T0.toml")
            write.parent.mkdir(parents=True, exist_ok=True)
            write.write_text(
                MANIFEST.read_text(encoding="utf-8").replace(shlex.split(check["command"])[-1], merge_sha),
                encoding="utf-8",
            )
            done = subprocess.run(["bash", PROOF], cwd=base, capture_output=True, text=True)
            said = {line.split(" ")[1]: line for line in done.stdout.splitlines() if " " in line}
            if set(tests) - set(said):
                fail(f"T0M.4 the proof harness gave no verdict on {sorted(set(tests) - set(said))}: {done.stderr}")
            return {sid: said[sid] for sid in tests}

        def attack(label: str, relative: str, document, reason: str, merge_sha: str = sha) -> None:
            for sid, line in verdicts(relative, document, merge_sha).items():
                if not line.startswith("FAIL: ") or reason not in line:
                    fail(f"T0M.4 {label} was not refused for {sid} with `{reason}`: {line}")

        for label, relative, document in (("pin", PIN, pin), ("receipt", RECEIPT, receipt)):
            for sid, line in verdicts(relative, document).items():
                if not line.startswith("ok: "):
                    fail(f"T0M.4 the honest {label} was refused for {sid}: {line}")
        cases = [
            ("a pin that lists every test over other output", PIN,
             lambda: pin(stdout=output, conclusion=None), "has no PASS line of"),
            ("the same pin with a run conclusion", PIN, lambda: pin(stdout=output), "has no PASS line of"),
            ("a pin with no commit", PIN, lambda: pin(commit=None, head_sha=None), "records no 40-hex head sha"),
            ("a pin at an unknown commit", PIN,
             lambda: pin(commit="b" * 40, head_sha="b" * 40), "is not in this repository", "b" * 40),
            ("a pin at an earlier commit", PIN,
             lambda: pin(commit=earlier, head_sha=earlier), "is not the file that ran at", earlier),
            ("a receipt with no commit", RECEIPT, lambda: receipt(commit=None), "records no 40-hex commit"),
            ("a receipt at an unknown commit", RECEIPT,
             lambda: receipt(commit="b" * 40), "is not in this repository"),
            ("a receipt at an earlier commit", RECEIPT,
             lambda: receipt(commit=earlier), "is not the file that ran at"),
            ("a receipt of another repository", RECEIPT, lambda: receipt(repository="x/conveyor"), "is for repository"),
            *(
                (f"a receipt that records {result}", RECEIPT,
                 lambda result=result: receipt(result), f"as '{result}', not ok")
                for result in ("ignored", "absent", "self-skipped", "FAILED")
            ),
        ]
        for case in cases:
            attack(*case)
        for path in paths:
            (base / path).write_bytes(texts[path] + b"// changed\n")
        cases += [
            ("a pin edited to the changed test files", PIN, pin, "is not the file that ran at"),
            ("a receipt before the test files changed", RECEIPT, receipt, "is not the file that ran at"),
        ]
        for case in cases[-2:]:
            attack(*case)
        for sid, test in tests.items():
            path, name = test.split("::")
            text = (base / path).read_text(encoding="utf-8")
            marked = re.sub(rf"(?m)^((?:pub )?(?:async )?fn {re.escape(name)}\()", r"#[ignore]\n\1", text)
            if marked == text:
                fail(f"T0M.4 cannot mark {sid} as ignored")
            (base / path).write_text(marked, encoding="utf-8")
        for relative, document in ((PIN, pin), (RECEIPT, receipt)):
            attack("evidence for an ignored test", relative, document, "is #[ignore]d")
    ok(
        "T0M.4",
        f"{len(cases) + 2} inconsistent pins and receipts are each refused for all {len(tests)} Rust "
        "scenarios; a consistent pin and receipt on the same files are accepted, which shows no run",
    )


SCENARIOS = {"T0M.1": scenario_t0m1, "T0M.2": scenario_t0m2, "T0M.3": scenario_t0m3,
             "T0M.4": scenario_t0m4}

for identifier, run in SCENARIOS.items():
    if ONLY and ONLY != identifier:
        continue
    run()
PY
