#!/usr/bin/env python3
"""The T17 tenant-asset-authoring gate as an executable instrument.

`acceptance/programme/T17.toml` declares the gate:

    A tenant supplies a short brief plus documents, and a reviewed catalogue of departments,
    jobs, procedures and policies is published; no asset can publish itself or widen a tool
    grant.

This script binds every clause of that gate to the named tests in the repository that prove it,
and can prove that a recorded run belongs to the current HEAD and the current test files.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, and the manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/T17-authoring-gate.json against HEAD and the current test
               files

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
MANIFEST = ROOT / "acceptance" / "programme" / "T17.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T17-authoring-gate.json"
CHECK_ID = "T17-authoring-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "A tenant supplies a short brief plus documents": (
        ("crates/actions/tests/authoring.rs", "a_chat_brief_drafts_the_org_and_job_catalogue"),
        ("crates/actions/tests/authoring.rs", "documents_yield_linked_procedure_and_policy_drafts"),
        ("crates/actions/tests/authoring.rs", "the_intake_queue_reads_the_tenants_intakes"),
        ("crates/actions/tests/authoring.rs", "the_intake_queue_is_tenant_scoped"),
    ),
    "a reviewed catalogue of departments, jobs, procedures and policies is published": (
        ("crates/actions/tests/authoring.rs", "a_reviewed_catalogue_publishes_with_its_decisions"),
        (
            "crates/actions/tests/authoring.rs",
            "a_draft_that_references_an_unpublished_asset_is_refused",
        ),
        (
            "crates/actions/tests/authoring.rs",
            "a_reviewed_organisation_asset_publishes_its_owning_row",
        ),
        (
            "crates/actions/tests/authoring.rs",
            "job_procedure_and_policy_publish_through_their_owning_actions",
        ),
        (
            "crates/actions/tests/authoring.rs",
            "a_brief_and_documents_draft_the_catalogue_through_the_authoring_procedure",
        ),
        (
            "crates/actions/tests/authoring.rs",
            "the_authoring_pipeline_is_a_seeded_procedure_that_generates_payloads",
        ),
        (
            "crates/actions/tests/asset_review.rs",
            "a_non_human_decision_cannot_complete_an_asset_gate",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "an_incomplete_output_cannot_be_published",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_dormancy_decision_needs_the_category_headings",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_complete_output_publishes_and_unpublish_never_blocks",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_publishable_but_unpublished_row_is_checked_on_transition",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_return_clears_the_request_and_records_the_note",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_published_draft_cannot_be_returned",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_non_admin_cannot_return_a_draft",
        ),
    ),
    "no asset can publish itself or widen a tool grant": (
        (
            "crates/actions/tests/asset_review.rs",
            "the_authoring_job_cannot_publish_its_own_asset",
        ),
        ("crates/actions/tests/asset_review.rs", "an_asset_never_widens_a_tool_grant"),
        (
            "crates/actions/tests/authoring.rs",
            "every_asset_kind_is_mapped_or_refused_and_no_publish_widens_authority",
        ),
        (
            "crates/actions/tests/authoring.rs",
            "the_authoring_pipeline_cannot_publish_self_review_or_skip_dependencies",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "an_output_composed_straight_to_public_is_refused",
        ),
        (
            "crates/actions/tests/authoring_standard.rs",
            "a_publishable_but_unpublished_row_is_not_history_published",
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


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t17-authoring-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t17-authoring-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [
        part.strip().rstrip(".")
        for part in re.split(r";\s*|,\s+and\s+", gate)
        if part.strip()
    ]


def defined_tests(source: str) -> set[str]:
    """Every top-level ``async fn`` name in a test file."""
    return set(re.findall(r"(?m)^async fn (\w+)\(", source))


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
        raise SystemExit(f"t17-authoring-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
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
    elif "check-t17-authoring-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t17-authoring-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t17-authoring-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t17-authoring-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"t17-authoring-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run at a "
            "declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t17-authoring-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
    if problems:
        for problem in problems:
            print(f"t17-authoring-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t17-authoring-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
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
