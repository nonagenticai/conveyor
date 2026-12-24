#!/usr/bin/env python3
"""The T14 estate-toolkits gate as an executable instrument.

`acceptance/programme/T14.toml` declares the gate:

    each published toolkit has a probe and one live call; `scientific_processor` is scaled up
    for its probe and one live call, then scaled back; a zero-use report exists; a backend
    outage unbinds new runs and in-flight runs finish

This script binds every clause of that gate to the named tests in the repository that prove it
and to the checked-in live receipts under `docs/evidence/t14/live/` (including the
deployed-engine scientific probe/call record `2026-12-11/scientific_processor.json`, the
structured scale receipts and the catalogue/drafts records). It can also prove that a recorded
test run belongs to the current HEAD and the current test files. Reconciled with the #3136
evidence on 2026-12-23 (issue #3479).

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, the live receipts the gate relies on are present and
               non-empty, and the manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/T14-toolkit-gate.json against HEAD and the current test files

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
import importlib.util


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T14.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T14-toolkit-gate.json"
LIVE = ROOT / "docs" / "evidence" / "t14" / "live"
TOOLKITS = ROOT / "seed" / "toolkits"
CATALOGUE = ROOT / "docs" / "evidence" / "t14" / "toolkit-catalogue.json"
DRAFTS = ROOT / "docs" / "evidence" / "t14" / "estate-toolkit-drafts.json"
OUTAGE_PROBE = "32-probe-outage-2.json"
CHECK_ID = "T14-toolkit-gate"

#: Every service and planned draft SPEC_V2 §12 T14 / §11.2 names, each with exactly one
#: catalogue entry (a seed manifest status or an explicit recorded disposition).
REQUIRED_CATALOGUE_SUBJECTS: tuple[str, ...] = (
    "coding_fleet",
    "strata_rag",
    "strata_ingest",
    "billing_and_licence_reads",
    "webscraper",
    "media_discovery",
    "scientific_processor",
    "lean4_prover",
    "video_compiler",
    "w2v_orchestrator",
    "ops_read_tools",
    "evidence_review",
    "discovery",
    "ahtapol_research_output",
    "ahtapol_decision_modelling",
    "ahtapol_guideline_registry",
    "ahtapol_terminology_broker",
    "ahtapol_r_stats_sidecar",
)
ALLOWED_CATALOGUE_STATUSES = frozenset({"published", "draft", "disposition"})
ALLOWED_DISPOSITIONS = frozenset(
    {
        "absorbed",
        "out_of_scope",
        "internal_action",
        "pending_action_registration",
        "pending_draft_entry",
        "pending_slice",
    }
)
ALLOWED_DRAFT_DECISIONS = frozenset({"promoted", "draft_by_design"})
ERROR_REFUSAL_STATUSES = frozenset(
    {"error", "failed", "failure", "refused", "denied", "rejected"}
)
EXPECTED_EXTERNAL_TOOL: dict[str, str] = {
    "coding": "coding.jobs_create",
    "discovery": "discovery.search",
    "image_gen": "image_gen.generate",
    "media_discovery": "media_discovery.search",
    "retrieval": "retrieval.query",
    "scientific": "scientific.meta_analysis",
    "speech": "speech.synthesize",
    "transcription": "transcription.transcribe",
    "webscraper": "webscraper.url_fetch",
    "unlimited_svg": "unlimited_svg.generate",
    "lean4": "lean4.check",
    "github": "github.issues_get",
    "jeveration": "jeveration.text_to_image",
}

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "each published toolkit has a probe and one live call": (
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "every_published_toolkit_carries_a_live_probe_and_one_live_call",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "every_internal_published_toolkit_carries_a_serve_route_receipt",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_lean4_toolkit_carries_its_2026_12_07_receipts",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_discovery_toolkit_is_published_with_its_dated_receipts",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_unlimited_svg_toolkit_carries_its_2026_12_13_receipts",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_recorded_ops_receipt_is_the_serve_routes_own_answer",
        ),
        (
            "crates/actions/tests/estate_toolkits.rs",
            "the_scientific_toolkit_publishes_published_and_calls",
        ),
        (
            "crates/actions/tests/estate_toolkits.rs",
            "a_probe_green_toolkit_is_callable",
        ),
    ),
    (
        "`scientific_processor` is scaled up for its probe and one live call, then scaled back"
    ): (
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_scale_zero_use_and_outage_receipts_exist",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_scale_receipt_checker_refuses_a_hollow_one_line_receipt",
        ),
    ),
    "a zero-use report exists": (
        (
            "crates/actions/tests/estate_toolkits.rs",
            "the_zero_use_report_flags_only_uncalled_tools",
        ),
    ),
    "a backend outage unbinds new runs and in-flight runs finish": (
        (
            "crates/actions/tests/estate_toolkits.rs",
            "a_failed_probe_unbinds_and_the_call_is_409",
        ),
        (
            "crates/actions/tests/estate_toolkits.rs",
            "an_in_flight_run_finishes_after_the_unbind",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}"
    for clause in CLAUSES.values()
    for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))

#: the scientific scale receipts and the direction each proves (OPSP1.1).
SCALE_RECEIPTS: tuple[tuple[str, str], ...] = (
    ("23-scale-zero.log", "scale-down"),
    ("24-scale-up.log", "scale-up"),
    ("29-scale-restore.log", "scale-restore"),
    ("34-scale-restore-2.log", "scale-restore"),
)

#: the scientific scale/outage drill receipts the manifest test asserts exist.
REQUIRED_RECEIPTS: tuple[str, ...] = tuple(name for name, _ in SCALE_RECEIPTS) + (
    "32-probe-outage-2.json",
    "33-call-outage-2.json",
)


def parse_scale_receipt(text: str, direction: str) -> tuple[dict[str, str], list[str]]:
    """Parse one structured scale receipt and validate its content (OPSP1.1).

    Required fields: `deployment`, `replicas_before`, `replicas_after`, `command`. A hollow
    one-line `deployment.apps/scientific-processor scaled` log is refused and the problems
    name the missing replica counts and command. A scale-down moves to zero; a scale-up or
    scale-restore moves back above zero.
    """
    fields: dict[str, str] = {}
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if ":" in line:
            key, value = line.split(":", 1)
            fields[key.strip().lower()] = value.strip()
    problems: list[str] = []
    deployment = fields.get("deployment", "")
    if not deployment:
        problems.append("missing deployment (the deployment name)")
    elif "scientific-processor" not in deployment:
        problems.append(f"deployment {deployment!r} does not name scientific-processor")
    before = fields.get("replicas_before")
    after = fields.get("replicas_after")
    before_count = int(before) if before and before.isdigit() else None
    after_count = int(after) if after and after.isdigit() else None
    if before_count is None:
        problems.append("missing replicas_before (replica count before)")
    if after_count is None:
        problems.append("missing replicas_after (replica count after)")
    command = fields.get("command", "")
    if not command:
        problems.append("missing command (the exact command executed)")
    else:
        if "scale" not in command or "scientific-processor" not in command:
            problems.append(
                f"command {command!r} does not name the scientific-processor scale operation"
            )
        if after_count is not None and not (
            f"--replicas={after_count}" in command
            or f"--replicas {after_count}" in command
        ):
            problems.append(
                f"command {command!r} does not carry the recorded replicas_after {after_count}"
            )
    if before_count is not None and after_count is not None:
        if direction == "scale-down":
            if not (before_count > 0 and after_count == 0):
                problems.append(
                    f"scale-down must move replicas to zero (before {before_count}, after {after_count})"
                )
        elif direction in ("scale-up", "scale-restore"):
            if not (before_count == 0 and after_count > 0):
                problems.append(
                    f"{direction} must move replicas back above zero (before {before_count}, after {after_count})"
                )
        else:
            problems.append(f"unknown scale direction {direction!r}")
    return fields, problems


def scale_receipt_self_test() -> list[str]:
    """Fixture: a hollow one-line receipt is refused naming the counts and command (OPSP1.2)."""
    problems: list[str] = []
    _, hollow = parse_scale_receipt("deployment.apps/scientific-processor scaled\n", "scale-down")
    joined = "; ".join(hollow)
    for needle in ("missing replicas_before", "missing replicas_after", "missing command"):
        if needle not in joined:
            problems.append(f"scale-receipt fixture: the hollow refusal does not name {needle!r}")
    _, empty = parse_scale_receipt("", "scale-down")
    if not any("missing replicas_before" in item for item in empty):
        problems.append("scale-receipt fixture: an empty receipt is not refused")
    good = (
        "deployment: deployment.apps/scientific-processor\n"
        "replicas_before: 1\n"
        "replicas_after: 0\n"
        "command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=0\n"
    )
    _, good_problems = parse_scale_receipt(good, "scale-down")
    if good_problems:
        problems.append(f"scale-receipt fixture: a valid scale-down receipt was refused: {good_problems}")
    _, wrong = parse_scale_receipt(good, "scale-up")
    if not wrong:
        problems.append("scale-receipt fixture: a scale-down receipt was accepted as a scale-up")
    restore = (
        "deployment: deployment.apps/scientific-processor\n"
        "replicas_before: 0\n"
        "replicas_after: 1\n"
        "command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=1\n"
    )
    _, restore_problems = parse_scale_receipt(restore, "scale-restore")
    if restore_problems:
        problems.append(f"scale-receipt fixture: a valid restore receipt was refused: {restore_problems}")
    return problems


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def read_json(path: Path) -> object:
    return json.loads(read_text(path))


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t14-toolkit-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t14-toolkit-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every function directly preceded by a `#[test]` / `#[tokio::test…]` attribute."""
    return set(
        re.findall(
            r"#\[(?:tokio::test|test)(?:\([^)]*\))?\]\s*(?:#\[[^\]]*\]\s*)*"
            r"(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(",
            source,
        )
    )


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def current_head() -> str:
    completed = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        raise SystemExit(f"t14-toolkit-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
    return completed.stdout.strip()


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    seen: dict[str, str] = {}
    sources: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = set()
                else:
                    sources[path] = defined_tests(read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-t14-toolkit-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t14-toolkit-gate.py --self-test")
    return problems


def dated_dirs() -> list[Path]:
    """Every dated gate run carrying a probe or a recorded call, newest first."""
    if not LIVE.is_dir():
        return []
    dirs = []
    for path in LIVE.iterdir():
        if not path.is_dir():
            continue
        has_probe = (path / "01-probe.json").is_file()
        has_call = any(
            entry.name.startswith("14-call-")
            and entry.name.endswith(".json")
            and entry.is_file()
            for entry in path.iterdir()
        )
        if has_probe or has_call:
            dirs.append(path)
    return sorted(dirs, reverse=True)


def all_manifests() -> dict[str, dict]:
    manifests: dict[str, dict] = {}
    for path in sorted(TOOLKITS.glob("*.json")):
        data = read_json(path)
        if isinstance(data, dict) and isinstance(data.get("key"), str):
            manifests[data["key"]] = data
    return manifests


def published_toolkits() -> list[dict]:
    return [data for data in all_manifests().values() if data.get("status") == "published"]


def _nonempty_str(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _is_int(value: object) -> bool:
    return isinstance(value, int) and not isinstance(value, bool)


def _is_number(value: object) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def _all_dated_dirs() -> list[Path]:
    if not LIVE.is_dir():
        return []
    return sorted((path for path in LIVE.iterdir() if path.is_dir()), reverse=True)


def catalogue_problems() -> list[str]:
    """P1: every SPEC_V2 §12 T14 service/draft has exactly one recorded status or disposition."""
    problems: list[str] = []
    try:
        doc = read_json(CATALOGUE)
    except FileNotFoundError:
        return [f"catalogue record {CATALOGUE.name} is missing"]
    except json.JSONDecodeError as error:
        return [f"catalogue record {CATALOGUE.name} is not JSON: {error}"]
    if not isinstance(doc, dict):
        return [f"catalogue record {CATALOGUE.name} is not a JSON object"]
    if doc.get("schema") != "t14-toolkit-catalogue/v1":
        problems.append(f"catalogue schema is {doc.get('schema')!r}, not 't14-toolkit-catalogue/v1'")
    if not _nonempty_str(doc.get("recorded_at")):
        problems.append("catalogue carries no recorded_at date")
    entries = doc.get("entries")
    if not isinstance(entries, list) or not entries:
        return problems + ["catalogue carries no entries"]
    manifests = all_manifests()
    subjects: dict[str, dict] = {}
    toolkits: dict[str, str] = {}
    for index, entry in enumerate(entries):
        if not isinstance(entry, dict):
            problems.append(f"catalogue entry {index} is not an object")
            continue
        subject = entry.get("subject")
        if not _nonempty_str(subject):
            problems.append(f"catalogue entry {index} names no subject")
            continue
        if subject in subjects:
            problems.append(f"catalogue subject {subject!r} is recorded more than once")
        subjects[subject] = entry
        status = entry.get("status")
        if status not in ALLOWED_CATALOGUE_STATUSES:
            problems.append(
                f"catalogue subject {subject!r} carries status {status!r}, not published/draft/disposition"
            )
        if not _nonempty_str(entry.get("governing_decision")):
            problems.append(f"catalogue subject {subject!r} names no governing_decision")
        if not _nonempty_str(entry.get("carried_by")):
            problems.append(f"catalogue subject {subject!r} names no carried_by")
        toolkit = entry.get("toolkit")
        if status == "disposition":
            if toolkit not in (None, ""):
                problems.append(
                    f"catalogue subject {subject!r} is a disposition but names toolkit {toolkit!r}"
                )
            disposition = entry.get("disposition")
            if disposition not in ALLOWED_DISPOSITIONS:
                problems.append(
                    f"catalogue disposition {subject!r} carries {disposition!r}, not one of {sorted(ALLOWED_DISPOSITIONS)}"
                )
        else:
            if not _nonempty_str(toolkit):
                problems.append(f"catalogue subject {subject!r} with status {status!r} names no toolkit")
                continue
            manifest = manifests.get(toolkit)
            if manifest is None:
                problems.append(
                    f"catalogue subject {subject!r} names toolkit {toolkit!r}, which has no seed/toolkits manifest"
                )
                continue
            if toolkit in toolkits:
                problems.append(
                    f"manifest toolkit {toolkit!r} is recorded by both {toolkits[toolkit]!r} and {subject!r}"
                )
            toolkits[toolkit] = str(subject)
            if manifest.get("status") != status:
                problems.append(
                    f"catalogue subject {subject!r} records toolkit {toolkit!r} as {status!r} "
                    f"but seed/toolkits/{toolkit}.json declares {manifest.get('status')!r}"
                )
    for subject in REQUIRED_CATALOGUE_SUBJECTS:
        if subject not in subjects:
            problems.append(f"catalogue is missing SPEC_V2 §12 T14 subject {subject!r}")
    for toolkit in sorted(manifests):
        if toolkit not in toolkits:
            problems.append(f"seed/toolkits manifest {toolkit!r} has no catalogue entry")
    for subject in ("evidence_review", "ahtapol_research_output", "ahtapol_decision_modelling",
                    "ahtapol_guideline_registry", "ahtapol_terminology_broker",
                    "ahtapol_r_stats_sidecar"):
        entry = subjects.get(subject)
        if entry is not None:
            if entry.get("status") != "disposition" or not str(entry.get("disposition", "")).startswith("pending_"):
                problems.append(
                    f"catalogue subject {subject!r} must record a pending draft/action-registration disposition"
                )
    for subject, wanted in (("video_compiler", "absorbed"), ("w2v_orchestrator", "out_of_scope")):
        entry = subjects.get(subject)
        if entry is not None and (entry.get("status") != "disposition" or entry.get("disposition") != wanted):
            problems.append(f"catalogue subject {subject!r} must record the {wanted!r} disposition")
    discovery = subjects.get("discovery")
    if discovery is not None:
        manifest = manifests.get("discovery")
        if manifest is not None and discovery.get("status") != manifest.get("status"):
            problems.append(
                f"catalogue discovery status {discovery.get('status')!r} disagrees with "
                f"seed/toolkits/discovery.json {manifest.get('status')!r}"
            )
        if "D56" not in str(discovery.get("governing_decision", "")):
            problems.append("catalogue discovery entry does not record the D56/D60 entering-state decision")
    return problems


def draft_problems() -> list[str]:
    """P1: the draft record matches the actual seed/toolkits draft set."""
    problems: list[str] = []
    try:
        doc = read_json(DRAFTS)
    except FileNotFoundError:
        return [f"draft record {DRAFTS.name} is missing"]
    except json.JSONDecodeError as error:
        return [f"draft record {DRAFTS.name} is not JSON: {error}"]
    if not isinstance(doc, dict):
        return [f"draft record {DRAFTS.name} is not a JSON object"]
    rows = doc.get("drafts")
    if not isinstance(rows, list):
        return [f"draft record {DRAFTS.name} carries no drafts array"]
    manifests = all_manifests()
    actual_drafts = {key for key, m in manifests.items() if m.get("status") == "draft"}
    classified: set[str] = set()
    for index, row in enumerate(rows):
        if not isinstance(row, dict):
            problems.append(f"draft row {index} is not an object")
            continue
        toolkit = row.get("toolkit")
        if not _nonempty_str(toolkit):
            problems.append(f"draft row {index} names no toolkit")
            continue
        if toolkit in classified:
            problems.append(f"draft record names toolkit {toolkit!r} more than once")
        classified.add(toolkit)
        manifest = manifests.get(toolkit)
        if manifest is None:
            problems.append(
                f"draft record classifies {toolkit!r}, which has no current seed/toolkits manifest (removed or unknown)"
            )
            continue
        decision = row.get("decision")
        if decision not in ALLOWED_DRAFT_DECISIONS:
            problems.append(
                f"draft toolkit {toolkit!r} carries unclassified decision {decision!r}"
            )
            continue
        if decision == "draft_by_design" and manifest.get("status") == "published":
            problems.append(
                f"published toolkit {toolkit!r} is classified draft_by_design in the draft record"
            )
        if manifest.get("status") != "draft":
            problems.append(
                f"draft record names {toolkit!r}, which is {manifest.get('status')!r} in seed/toolkits, not a current draft"
            )
        if decision == "draft_by_design" and not _nonempty_str(row.get("reason")):
            problems.append(f"draft toolkit {toolkit!r} is kept a draft without a stated reason")
        if decision == "promoted" and not row.get("promoted_version"):
            problems.append(f"draft toolkit {toolkit!r} is promoted without promoted_version")
    for toolkit in sorted(actual_drafts - classified):
        problems.append(f"seed/toolkits draft toolkit {toolkit!r} is unclassified in the draft record")
    return problems


def _refusal_reason(document: object) -> str | None:
    if not isinstance(document, dict):
        return None
    error = document.get("error")
    if error not in (None, False, ""):
        return f"error field {error!r}"
    status = document.get("status")
    if isinstance(status, str) and status.lower() in ERROR_REFUSAL_STATUSES:
        return f"status {status!r}"
    kind = document.get("type")
    if isinstance(kind, str) and ("refus" in kind.lower() or "error" in kind.lower()):
        return f"type {kind!r}"
    return None


def _external_success_problems(answer: dict, key: str, add) -> None:
    """Required destination-answer fields per external toolkit (SPEC_V2 §11.2)."""
    if key == "coding":
        for field in ("id", "kind", "status"):
            if not _nonempty_str(answer.get(field)):
                add(f"destination answer has no {field}")
    elif key == "discovery":
        if not isinstance(answer.get("results"), list):
            add("destination answer has no results list")
        if not _is_int(answer.get("total")) or answer.get("total", -1) < 0:
            add("destination answer has no non-negative total")
        for field in ("sources_queried", "sources_failed"):
            if not isinstance(answer.get(field), list):
                add(f"destination answer has no {field} list")
    elif key == "image_gen":
        data = answer.get("data")
        if not isinstance(data, list) or not data:
            add("destination answer has no generated image data")
        else:
            first = data[0] if isinstance(data[0], dict) else {}
            if not _nonempty_str(first.get("b64_json")):
                add("generated image data has no b64_json")
            for field in ("width", "height"):
                if not _is_int(first.get(field)) or first.get(field, 0) <= 0:
                    add(f"generated image data has no positive {field}")
        document = answer.get("document")
        if not isinstance(document, dict) or not _nonempty_str(document.get("content_type")):
            add("destination answer has no stored document content_type")
        if not _nonempty_str(answer.get("output_format")):
            add("destination answer has no output_format")
    elif key == "media_discovery":
        if not _is_int(answer.get("total")) or answer.get("total", -1) < 0:
            add("destination answer has no non-negative total")
        for field in ("results", "sources_failed", "sources_queried", "sources_skipped", "sources_unknown"):
            if not isinstance(answer.get(field), list):
                add(f"destination answer has no {field} list")
        if not _is_number(answer.get("search_time_ms")) or answer.get("search_time_ms", -1) < 0:
            add("destination answer has no search_time_ms")
    elif key == "retrieval":
        if not isinstance(answer.get("results"), list):
            add("destination answer has no results list")
        routing = answer.get("routing")
        if not isinstance(routing, dict) or not _nonempty_str(routing.get("mode_used")):
            add("destination answer has no routing.mode_used")
        if not isinstance(answer.get("timings_ms"), dict) or not answer.get("timings_ms"):
            add("destination answer has no timings_ms")
    elif key == "scientific":
        for field in ("pooled_effect", "ci_lower", "ci_upper"):
            if not _is_number(answer.get(field)):
                add(f"destination answer has no numeric {field}")
        if not _nonempty_str(answer.get("method")):
            add("destination answer has no method")
        weights = answer.get("study_weights")
        if not isinstance(weights, list) or not weights:
            add("destination answer has no study_weights")
    elif key == "speech":
        if not _nonempty_str(answer.get("audio_base64")):
            add("destination answer has no audio_base64")
        if not _is_number(answer.get("duration_sec")) or answer.get("duration_sec", 0) <= 0:
            add("destination answer has no positive duration_sec")
        if not _nonempty_str(answer.get("format")):
            add("destination answer has no audio format")
        document = answer.get("document")
        if not isinstance(document, dict) or not _nonempty_str(document.get("content_type")):
            add("destination answer has no stored audio document content_type")
    elif key == "transcription":
        if not _nonempty_str(answer.get("text")):
            add("destination answer has no transcript text")
        document = answer.get("document")
        if not isinstance(document, dict) or not _nonempty_str(document.get("content_type")):
            add("destination answer has no transcript document content_type")
        usage = answer.get("usage")
        if not isinstance(usage, dict) or not usage:
            add("destination answer has no usage")
    elif key == "webscraper":
        if answer.get("status") != "completed":
            add(f"destination answer status is {answer.get('status')!r}, not 'completed'")
        if answer.get("error") is not None:
            add("destination answer carries an error")
        if not any(_nonempty_str(answer.get(field)) for field in ("html_content", "text_content", "markdown_content")):
            add("destination answer has no page content")
        if not _nonempty_str(answer.get("url")):
            add("destination answer has no url")
        metadata = answer.get("metadata")
        if not isinstance(metadata, dict) or metadata.get("status_code") != 200:
            add("destination answer has no metadata.status_code 200")
    elif key == "unlimited_svg":
        svg = answer.get("svg")
        if not isinstance(svg, str) or not svg.startswith("<svg"):
            add("destination answer is not an SVG document")
        if not _is_int(answer.get("bytes")) or answer.get("bytes", 0) <= 0:
            add("destination answer has no positive bytes")
        if not _is_number(answer.get("seconds")) or answer.get("seconds", 0) <= 0:
            add("destination answer has no positive seconds")
        document = answer.get("document")
        if not isinstance(document, dict) or document.get("content_type") != "image/svg+xml":
            add("destination answer has no image/svg+xml document")
    elif key == "lean4":
        if answer.get("valid") is not True:
            add("destination answer does not carry valid: true")
        if not _nonempty_str(answer.get("stdout")):
            add("destination answer has no stdout")
        if not isinstance(answer.get("diagnostics"), list):
            add("destination answer has no diagnostics list")
    elif key == "github":
        if not _is_int(answer.get("number")) or answer.get("number", 0) <= 0:
            add("destination answer has no GitHub issue number")
        if not _nonempty_str(answer.get("title")):
            add("destination answer has no GitHub issue title")
        if not _nonempty_str(answer.get("state")):
            add("destination answer has no GitHub issue state")
    elif key == "jeveration":
        if not _nonempty_str(answer.get("image_b64")):
            add("destination answer has no base64 rendered image")
        for field in ("width", "height"):
            if not _is_int(answer.get(field)) or answer.get(field, 0) <= 0:
                add(f"destination answer has no positive {field}")
        document = answer.get("document")
        if not isinstance(document, dict):
            add("destination answer has no stored image document")
        else:
            if document.get("content_type") != "image/png":
                add("destination answer has no stored image/png document")
            if not _nonempty_str(document.get("id")):
                add("destination answer has no stored document id")
        seed = answer.get("seed")
        if not _is_int(seed) or seed < 0:
            add("destination answer has no non-negative seed")


def _external_request_problems(manifest: dict, answer: dict, req: dict, payload: dict, add) -> None:
    key = str(manifest.get("key"))
    declared_tools = {
        str(tool.get("key")) for tool in manifest.get("tools") or [] if isinstance(tool, dict)
    }
    declared_names = {f"{key}.{tool}" for tool in declared_tools}
    expected = EXPECTED_EXTERNAL_TOOL.get(key)
    if expected is None or expected not in declared_names:
        add(f"gate mapping declares no valid expected tool for toolkit {key!r}")
        return
    if "tool" in req:
        tool = req.get("tool")
        if not _nonempty_str(tool):
            add("recorded request names an empty tool")
        elif tool not in declared_names:
            add(f"recorded request names tool {tool!r}, which is not a tool of toolkit {key!r}")
        elif tool != expected:
            add(f"recorded request names tool {tool!r}, not the recorded {expected!r}")
        if not _nonempty_str(req.get("run_id")):
            add("recorded request names no run_id")
    if key == "coding":
        if not _nonempty_str(payload.get("kind")):
            add("recorded request has no jobs kind")
        elif payload.get("kind") != answer.get("kind"):
            add(f"recorded request kind {payload.get('kind')!r} does not match answer kind {answer.get('kind')!r}")
        if not isinstance(payload.get("input"), dict) or not payload.get("input"):
            add("recorded request carries no coding job input")
    elif key == "discovery":
        if not _nonempty_str(payload.get("query")):
            add("recorded request carries no discovery query")
    elif key == "image_gen":
        if not _nonempty_str(payload.get("prompt")):
            add("recorded request carries no image prompt")
    elif key == "media_discovery":
        if not _nonempty_str(payload.get("query")):
            add("recorded request carries no media search query")
    elif key == "retrieval":
        if not _nonempty_str(payload.get("query")):
            add("recorded request carries no retrieval query")
    elif key == "scientific":
        studies = payload.get("studies")
        if not isinstance(studies, list) or not studies:
            add("recorded request carries no meta-analysis studies")
    elif key == "speech":
        if not _nonempty_str(payload.get("text")):
            add("recorded request carries no speech text")
    elif key == "transcription":
        if not _nonempty_str(payload.get("document")):
            add("recorded request names no source document")
    elif key == "webscraper":
        url = payload.get("url")
        if not _nonempty_str(url):
            add("recorded request carries no scrape url")
        else:
            wanted = url.rstrip("/")
            candidates = {
                str(answer.get("url") or "").rstrip("/"),
                str(answer.get("final_url") or "").rstrip("/"),
            }
            if wanted not in candidates:
                add(f"recorded request url {url!r} does not match the answer url {answer.get('url')!r}")
    elif key == "unlimited_svg":
        if not _nonempty_str(payload.get("document")):
            add("recorded request names no source document")
    elif key == "lean4":
        if not _nonempty_str(payload.get("source")):
            add("recorded request carries no Lean source")
    elif key == "jeveration":
        if not _nonempty_str(payload.get("prompt")):
            add("recorded request carries no image prompt")
        if "seed" in payload:
            seed = payload.get("seed")
            if not _is_int(seed) or seed < 0:
                add("recorded request seed is not a non-negative integer")
            elif _is_int(answer.get("seed")) and answer.get("seed") != seed:
                add(f"recorded request seed {seed} does not match answer seed {answer.get('seed')}")
    elif key == "github":
        op = payload.get("op")
        if not _nonempty_str(op) or op not in declared_tools:
            add(f"recorded request op {op!r} is not a declared tool of toolkit {key!r}")
        elif f"{key}.{op}" != expected:
            add(f"recorded request op {op!r} is not the recorded tool {expected!r}")
        if not _nonempty_str(payload.get("repo")):
            add("recorded request names no repository")
        issue = payload.get("issue_number")
        if not _is_int(issue) or issue <= 0:
            add("recorded request names no issue_number")
        elif _is_int(answer.get("number")) and answer.get("number") != issue:
            add(f"recorded request issue_number {issue} does not match answer number {answer.get('number')}")


def external_receipt_problems(
    manifest: dict,
    receipt: object,
    request: object,
    envelope: object = None,
) -> list[str]:
    """P3: an external live-call receipt must be a destination answer + matching request."""
    key = str(manifest.get("key"))
    problems: list[str] = []

    def add(message: str) -> None:
        problems.append(f"published external toolkit {key!r}: {message}")

    if not isinstance(receipt, dict) or not receipt:
        add("live-call receipt is not a non-empty JSON object")
        return problems
    answer = receipt
    if (
        isinstance(receipt.get("output"), dict)
        and ("request_id" in receipt or "duration_ms" in receipt)
    ):
        reason = _refusal_reason(receipt)
        if reason:
            add(f"live-call receipt is an error/refusal envelope ({reason})")
        if not _nonempty_str(receipt.get("request_id")):
            add("envelope carries no engine request_id")
        if not _is_number(receipt.get("duration_ms")):
            add("envelope carries no engine duration_ms")
        answer = receipt["output"]
    else:
        reason = _refusal_reason(receipt)
        if reason:
            add(f"live-call receipt is an error/refusal document ({reason})")
    if not isinstance(answer, dict) or not answer:
        add("destination answer is not a non-empty JSON object")
        return problems
    if envelope is not None:
        if not isinstance(envelope, dict):
            add("companion envelope is not a JSON object")
        else:
            if not (
                _nonempty_str(envelope.get("request_id"))
                or _nonempty_str(envelope.get("tool_call_id"))
            ):
                add("companion envelope names no request_id or tool_call_id")
            if not _is_number(envelope.get("duration_ms")):
                add("companion envelope carries no duration_ms")
    if request is None:
        add("matching recorded request input (-input.json) is missing")
        return problems
    if not isinstance(request, dict) or not request:
        add("recorded request input is not a non-empty JSON object")
        return problems
    req = request.get("input") if isinstance(request.get("input"), dict) else request
    payload = req.get("input") if isinstance(req.get("input"), dict) else req
    if not isinstance(payload, dict) or not payload:
        add("recorded request carries no input payload")
        return problems
    _external_success_problems(answer, key, add)
    _external_request_problems(manifest, answer, req, payload, add)
    return problems


def external_call_problems(manifest: dict, day: Path) -> list[str]:
    key = str(manifest.get("key"))
    problems: list[str] = []
    receipt_path = day / f"14-call-{key}.json"
    if not receipt_path.is_file() or receipt_path.stat().st_size == 0:
        return [
            f"published external toolkit {key!r} has no non-empty live-call receipt "
            f"{receipt_path.name} in {day.name}"
        ]
    try:
        receipt = read_json(receipt_path)
    except json.JSONDecodeError as error:
        return [f"published external toolkit {key!r}: live-call receipt is not JSON: {error}"]
    request = None
    request_path = day / f"14-call-{key}-input.json"
    if request_path.is_file() and request_path.stat().st_size > 0:
        try:
            request = read_json(request_path)
        except json.JSONDecodeError as error:
            problems.append(
                f"published external toolkit {key!r}: recorded request input is not JSON: {error}"
            )
    envelope = None
    envelope_path = day / f"14-call-{key}-envelope.json"
    if envelope_path.is_file() and envelope_path.stat().st_size > 0:
        try:
            envelope = read_json(envelope_path)
        except json.JSONDecodeError as error:
            problems.append(
                f"published external toolkit {key!r}: companion envelope is not JSON: {error}"
            )
    problems.extend(external_receipt_problems(manifest, receipt, request, envelope))
    return problems


def zero_use_problems(manifests: dict[str, dict], report: object) -> list[str]:
    """P2: every published toolkit/tool version is present with the ToolUsage fields."""
    problems: list[str] = []
    if not isinstance(report, dict):
        return ["the zero-use report is not a JSON object"]
    window_days = report.get("window_days")
    since = report.get("since")
    if not _is_int(window_days) or not (1 <= window_days <= 365):
        problems.append("the zero-use report names no valid window_days (1..365)")
    if not _nonempty_str(since):
        problems.append("the zero-use report names no window start (since)")
    rows = report.get("rows")
    if not isinstance(rows, list) or not rows:
        return problems + ["the zero-use report carries no rows"]
    covered: set[tuple[str, str]] = set()
    seen: set[tuple[object, object, object]] = set()
    for index, row in enumerate(rows):
        if not isinstance(row, dict):
            problems.append(f"zero-use row {index} is not an object")
            continue
        toolkit = row.get("toolkit")
        tool = row.get("tool")
        label = f"{toolkit!r} tool {tool!r}"
        for field in ("toolkit", "tool", "owner"):
            if not _nonempty_str(row.get(field)):
                problems.append(f"zero-use row {label} is missing required field {field!r}")
        version = row.get("toolkit_version")
        if not _is_int(version) or version < 1:
            problems.append(f"zero-use row {label} is missing a positive toolkit_version")
        calls = row.get("calls")
        if not _is_int(calls) or calls < 0:
            problems.append(f"zero-use row {label} has no non-negative integer calls")
        zero_use = row.get("zero_use")
        if not isinstance(zero_use, bool):
            problems.append(f"zero-use row {label} is missing boolean zero_use")
        elif _is_int(calls) and zero_use != (calls == 0):
            problems.append(
                f"zero-use row {label} has zero_use={zero_use} inconsistent with calls={calls}"
            )
        if _is_int(calls) and calls > 0 and not _nonempty_str(row.get("last_call_at")):
            problems.append(
                f"zero-use row {label} has calls={calls} without last_call_at"
            )
        if isinstance(toolkit, str) and isinstance(tool, str):
            covered.add((toolkit, tool))
            row_key = (toolkit, tool, version)
            if row_key in seen:
                problems.append(f"zero-use report repeats row {row_key}")
            seen.add(row_key)
    for key, manifest in sorted(manifests.items()):
        if manifest.get("status") != "published":
            continue
        for tool in manifest.get("tools") or []:
            if not isinstance(tool, dict) or not _nonempty_str(tool.get("key")):
                continue
            if (key, str(tool["key"])) not in covered:
                problems.append(
                    f"zero-use report is missing published toolkit {key!r} tool {tool['key']!r}"
                )
    zero_list = report.get("zero_use")
    if isinstance(zero_list, list):
        expected = {
            (r.get("toolkit"), r.get("tool"), r.get("toolkit_version"))
            for r in rows
            if isinstance(r, dict) and r.get("zero_use") is True
        }
        actual = {
            (r.get("toolkit"), r.get("tool"), r.get("toolkit_version"))
            for r in zero_list
            if isinstance(r, dict)
        }
        if actual != expected:
            problems.append(
                "the zero-use report's zero_use set does not match the rows flagged zero_use"
            )
    return problems


def outage_call_problems(manifests: dict[str, dict], receipt: object, probe: object) -> list[str]:
    """P4: the structured 409 tools.call refusal tied to the outage probe."""
    problems: list[str] = []

    def add(message: str) -> None:
        problems.append(f"clause-4 outage call receipt: {message}")

    if not isinstance(receipt, dict) or not receipt:
        return ["clause-4 outage call receipt is missing, empty or not a structured JSON object"]
    if receipt.get("schema") != "t14-outage-call/v1":
        add(f"schema is {receipt.get('schema')!r}, not 't14-outage-call/v1'")
    toolkit = receipt.get("toolkit")
    tool = receipt.get("tool")
    run_id = receipt.get("run_id")
    status = receipt.get("status")
    if not _nonempty_str(toolkit):
        add("records no toolkit")
    if not _nonempty_str(tool):
        add("records no tool")
    if not _nonempty_str(run_id):
        add("records no run_id")
    if status != 409 or isinstance(status, bool):
        add(f"status is {status!r}, not the 409 refusal")
    if not _nonempty_str(receipt.get("refusal_class")):
        add("records no refusal_class")
    if not _nonempty_str(receipt.get("reason")):
        add("records no refusal reason")
    if _nonempty_str(toolkit) and _nonempty_str(tool):
        manifest = manifests.get(str(toolkit))
        if manifest is None:
            add(f"toolkit {toolkit!r} is not a seed/toolkits manifest")
        else:
            names = {
                f"{toolkit}.{entry.get('key')}"
                for entry in manifest.get("tools") or []
                if isinstance(entry, dict)
            }
            actions = {
                str(entry.get("action"))
                for entry in manifest.get("tools") or []
                if isinstance(entry, dict)
            }
            if tool not in names and tool not in actions:
                add(f"tool {tool!r} is not a declared tool of toolkit {toolkit!r}")
    probe_ref = receipt.get("probe_receipt")
    if not _nonempty_str(probe_ref):
        add("records no probe_receipt reference")
    elif not (ROOT / str(probe_ref)).is_file():
        add(f"probe_receipt {probe_ref!r} does not resolve")
    unreachable = None
    if isinstance(probe, dict):
        for row in probe.get("toolkits") or []:
            if (
                isinstance(row, dict)
                and row.get("probe") == "unreachable"
                and _is_int(row.get("bindings_disabled"))
                and row.get("bindings_disabled", 0) >= 1
            ):
                unreachable = row
                if _nonempty_str(toolkit) and row.get("key") == toolkit:
                    break
    if unreachable is None:
        add("the outage probe receipt records no unreachable toolkit whose bindings were disabled")
    else:
        if _nonempty_str(toolkit) and unreachable.get("key") != toolkit:
            add(
                f"probe unreachable toolkit is {unreachable.get('key')!r}, not {toolkit!r}"
            )
        if _nonempty_str(receipt.get("probe_toolkit")) and receipt.get("probe_toolkit") != unreachable.get("key"):
            add(
                f"probe_toolkit is {receipt.get('probe_toolkit')!r}, not the probe's {unreachable.get('key')!r}"
            )
        if _is_int(receipt.get("probe_bindings_disabled")) and receipt.get("probe_bindings_disabled") != unreachable.get("bindings_disabled"):
            add(
                f"probe_bindings_disabled is {receipt.get('probe_bindings_disabled')!r}, "
                f"not the probe's {unreachable.get('bindings_disabled')!r}"
            )
    return problems


def _newest_dated_file(name: str) -> Path | None:
    for day in _all_dated_dirs():
        path = day / name
        if path.is_file():
            return path
    return None


def receipt_problems() -> list[str]:
    """The live receipts the declared gate relies on: catalogue, probe, call, scale, zero-use, outage."""
    problems: list[str] = catalogue_problems() + draft_problems()
    days = dated_dirs()
    if not days:
        try:
            label = LIVE.relative_to(ROOT)
        except ValueError:
            label = LIVE
        return problems + [f"no dated gate run under {label}"]

    manifests = all_manifests()
    # Clause 1: each published toolkit has a live probe and one live call. An internal toolkit
    # has no HTTP destination; its "live" is the serve route's tools.call answer.
    toolkits = published_toolkits()
    if not toolkits:
        problems.append("seed/toolkits declares no published toolkit")
    for toolkit in toolkits:
        key = str(toolkit.get("key"))
        if toolkit.get("destination") == "internal":
            proved = False
            for day in days:
                receipt_path = day / f"14-call-{key}.json"
                input_path = day / f"14-call-{key}-input.json"
                if not receipt_path.is_file() or receipt_path.stat().st_size == 0:
                    continue
                if not input_path.is_file():
                    continue
                try:
                    receipt = read_json(receipt_path)
                    request = read_json(input_path)
                except json.JSONDecodeError:
                    continue
                if not isinstance(receipt, dict) or not isinstance(request, dict):
                    continue
                # #3286: a tool's action name and its canonical broker name
                # (<toolkit>.<tool key>) are both valid `tools.call` names; `ops` happens to
                # spell both the same, `media_production` does not.
                tool_names = {
                    str(tool.get("action"))
                    for tool in toolkit.get("tools") or []
                    if isinstance(tool, dict)
                } | {
                    f"{key}.{tool.get('key')}"
                    for tool in toolkit.get("tools") or []
                    if isinstance(tool, dict)
                    and isinstance(tool.get("key"), str)
                    and bool(tool.get("key"))
                }
                envelope = (
                    receipt.get("route") == "serve"
                    and receipt.get("action") == "tools.call"
                    and isinstance(receipt.get("request_id"), str)
                    and bool(receipt.get("request_id"))
                    and isinstance(receipt.get("duration_ms"), int)
                    and isinstance(receipt.get("output"), dict)
                    and bool(receipt.get("output"))
                )
                asked = (
                    str(request.get("input", {}).get("tool")) in tool_names
                    and isinstance(request.get("input", {}).get("run_id"), str)
                    and bool(request.get("input", {}).get("run_id"))
                )
                if envelope and asked:
                    proved = True
                    break
            if not proved:
                problems.append(
                    f"published internal toolkit {key!r} has no serve-route receipt "
                    f"(14-call-{key}.json and -input.json)"
                )
            continue

        live = False
        for day in days:
            probe_path = day / "01-probe.json"
            if not probe_path.is_file():
                continue
            try:
                probe = read_json(probe_path)
            except json.JSONDecodeError:
                continue
            rows = probe.get("toolkits") if isinstance(probe, dict) else None
            if isinstance(rows, list) and any(
                isinstance(row, dict)
                and row.get("key") == key
                and row.get("probe") == "live"
                for row in rows
            ):
                live = True
                break
        if not live:
            problems.append(f"published toolkit {key!r} has no live probe in a dated gate run")

        called = False
        candidate_problems: list[str] = []
        for day in days:
            day_problems = external_call_problems(toolkit, day)
            if not day_problems:
                called = True
                break
            if not candidate_problems or all(
                "no non-empty live-call receipt" in problem for problem in candidate_problems
            ):
                candidate_problems = day_problems
        if not called:
            detail = "; ".join(candidate_problems[:4]) or "no dated live-call receipt"
            problems.append(
                f"published toolkit {key!r} has no content-verified live-call receipt: {detail}"
            )

    # Clause 2: scientific_processor scaled up for its probe and call, then scaled back.
    # Each scale receipt records the deployment, replicas before and after and the exact
    # command; a hollow one-line "scaled" log is refused naming the missing counts and command.
    for name, direction in SCALE_RECEIPTS:
        path = LIVE / name
        if not path.is_file():
            problems.append(f"missing receipt docs/evidence/t14/live/{name}")
            continue
        try:
            content = read_text(path)
        except OSError as error:
            problems.append(f"receipt docs/evidence/t14/live/{name} is unreadable: {error}")
            continue
        _, receipt_problems = parse_scale_receipt(content, direction)
        for problem in receipt_problems:
            problems.append(f"receipt docs/evidence/t14/live/{name}: {problem}")
    for name in ("32-probe-outage-2.json", "33-call-outage-2.json"):
        path = LIVE / name
        if not path.is_file():
            problems.append(f"missing receipt docs/evidence/t14/live/{name}")
        elif path.stat().st_size == 0:
            problems.append(f"receipt docs/evidence/t14/live/{name} is empty")
    scientific_call = LIVE / "2026-11-26" / "14-call-scientific.json"
    try:
        call = read_json(scientific_call)
    except (FileNotFoundError, json.JSONDecodeError):
        call = None
    if not isinstance(call, dict) or call.get("pooled_effect") is None:
        problems.append("the scientific live-call receipt carries no pooled effect answer")
    # #3136 reconciliation (2026-12-23): the deployed-engine repetition of the scientific
    # publish, probe, live call and scale cycle, not only the 2026-11-26 branch-binary run.
    deployed_scientific = LIVE / "2026-12-11" / "scientific_processor.json"
    try:
        deployed_record = read_json(deployed_scientific)
    except (FileNotFoundError, json.JSONDecodeError):
        deployed_record = None
    if not isinstance(deployed_record, dict):
        problems.append(
            "the deployed-engine scientific receipt "
            "docs/evidence/t14/live/2026-12-11/scientific_processor.json is missing or not JSON"
        )
    else:
        probe_rows = (
            deployed_record.get("probe", {}).get("toolkits")
            if isinstance(deployed_record.get("probe"), dict)
            else None
        )
        if not isinstance(probe_rows, list) or not any(
            isinstance(row, dict)
            and row.get("key") == "scientific"
            and row.get("probe") == "live"
            for row in probe_rows
        ):
            problems.append(
                "the 2026-12-11 deployed scientific receipt records no live scientific probe"
            )
        deployed_call = deployed_record.get("call")
        if not isinstance(deployed_call, dict) or deployed_call.get("pooled_effect") is None:
            problems.append(
                "the 2026-12-11 deployed scientific receipt records no live call answer "
                "(pooled_effect)"
            )
        publish_rows = (
            deployed_record.get("publish", {}).get("toolkits")
            if isinstance(deployed_record.get("publish"), dict)
            else None
        )
        if not isinstance(publish_rows, list) or not any(
            isinstance(row, dict)
            and row.get("key") == "scientific"
            and row.get("status") == "published"
            for row in publish_rows
        ):
            problems.append(
                "the 2026-12-11 deployed scientific receipt records no published scientific toolkit"
            )

    # Clause 3: the newest checked-in zero-use report covers every published toolkit/tool version.
    usage_path = _newest_dated_file("02b-zero-use-after.json")
    if usage_path is None:
        problems.append(
            "no checked-in zero-use report (02b-zero-use-after.json) in a dated gate run"
        )
    else:
        try:
            usage = read_json(usage_path)
        except json.JSONDecodeError as error:
            problems.append(f"the zero-use report {usage_path.name} is not JSON: {error}")
            usage = None
        if usage is not None:
            problems.extend(zero_use_problems(manifests, usage))

    # Clause 4: a backend outage unbinds new runs (in-flight finish is the Rust test); the
    # structured 409 tools.call refusal is tied to the outage probe's toolkit.
    outage_probe = LIVE / OUTAGE_PROBE
    try:
        probe = read_json(outage_probe)
    except (FileNotFoundError, json.JSONDecodeError):
        probe = None
        problems.append(f"missing or invalid outage probe receipt docs/evidence/t14/live/{OUTAGE_PROBE}")
    outage_path = _newest_dated_file("33-call-outage-2.json")
    if outage_path is None:
        problems.append(
            "clause-4 outage call receipt (33-call-outage-2.json) is missing from every dated gate run"
        )
    else:
        text = read_text(outage_path)
        if not text.strip():
            problems.append(f"clause-4 outage call receipt {outage_path.name} is empty")
        else:
            try:
                receipt = json.loads(text)
            except json.JSONDecodeError as error:
                problems.append(
                    f"clause-4 outage call receipt {outage_path.name} is not structured JSON "
                    f"(plain-text refusal refused): {error}"
                )
                receipt = None
            if receipt is not None:
                problems.extend(outage_call_problems(manifests, receipt, probe))
    return problems


def self_test() -> int:
    problems = (
        mapping_problems()
        + binding_problems()
        + scale_receipt_self_test()
        + receipt_problems()
    )
    if problems:
        for problem in problems:
            print(f"t14-toolkit-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t14-toolkit-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"t14-toolkit-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run at a "
            "declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t14-toolkit-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    if evidence.get("commit") != current_head():
        problems.append(
            f"the evidence is bound to {evidence.get('commit')!r}, not HEAD {current_head()}"
        )
    if evidence.get("filters") != list(TESTS):
        problems.append("the evidence's filters are not the gate's named tests")
    if evidence.get("exit") != 0:
        problems.append(f"the recorded run exited {evidence.get('exit')!r}, not 0")
    if evidence.get("tests_passed") != list(TESTS):
        problems.append("the recorded run did not pass every named test")
    recorded_files = evidence.get("test_files")
    if not isinstance(recorded_files, dict):
        problems.append("the evidence carries no test file digests")
    else:
        expected = {
            path: f"sha256:{digest((ROOT / path).read_bytes())}" for path in TEST_FILES
        }
        if recorded_files != expected:
            problems.append("a test file has changed since the recorded run")
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    problems.extend(mapping_problems())
    problems.extend(receipt_problems())
    if problems:
        for problem in problems:
            print(f"t14-toolkit-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t14-toolkit-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

def check(*args, **kwargs):
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    receipt_override = args[0] if args else kwargs.get("receipt_path")
    problems = list(
        gate_evidence.project_receipt_problems(root, globals(), receipt_path=receipt_override)
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if "binding_problems" in globals():
        try:
            problems.extend(binding_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    tests = globals().get("TESTS") or gate_evidence.mapped_refs(globals())
    print(
        f"{_gate_prefix()}: the receipt records content-bound evidence over all "
        f"{len(tests)} tests"
    )
    return 0

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    raise SystemExit(main())
