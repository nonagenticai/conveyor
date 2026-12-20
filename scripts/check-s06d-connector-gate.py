#!/usr/bin/env python3
"""The S06d interaction connector standard gate as an executable instrument.

`acceptance/programme/S06d.toml` declares the gate:

    The connector standard — one registry entry per kind, one inbound route, one command
    grammar, one multicast dispatcher and a tenant-admin grant matrix — is accepted on the
    §5 Gate result at `99ed39f` plus the five-failure fix: clippy/fmt clean, lock OK, and
    every affected binary re-run green.

This script binds every capability clause of that gate to the named tests in the repository
that prove it, and binds the recorded §5 gate result to the plan's gate section and the named
affected binaries. Mode:

  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named test file, the §5 gate record names real binaries, and the
               manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/S06d-connector-gate.json against HEAD and the current test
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
MANIFEST = ROOT / "acceptance" / "programme" / "S06d.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S06d-connector-gate.json"
CHECK_ID = "S06d-connector-gate"
PLAN = ROOT / "docs" / "plans" / "slices" / "S06d-connector-standard.md"

#: the manifest gate's capability clauses and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "one registry entry per kind": (
        (
            "crates/api/tests/channel_policy.rs",
            "kinds_are_a_catalogue_with_schemas_and_the_bind_refuses_a_missing_secret",
        ),
        (
            "crates/actions/src/channel/mod.rs",
            "every_default_is_inside_the_floor_and_known_to_the_registry",
        ),
        (
            "crates/actions/src/channel/mod.rs",
            "the_kind_spelling_rule_is_the_database_check",
        ),
    ),
    "one inbound route": (
        (
            "crates/actions/src/control/channels.rs",
            "the_inbound_path_names_the_binding",
        ),
        (
            "crates/api/tests/channel_inbound.rs",
            "a_mapped_senders_reply_is_that_principals_decision_with_its_transport",
        ),
        (
            "crates/api/tests/channel_inbound.rs",
            "an_unmapped_sender_is_refused_and_writes_no_decision",
        ),
        (
            "crates/api/tests/channel_inbound.rs",
            "a_revoked_grant_refuses_the_command_and_a_granted_create_runs",
        ),
        (
            "crates/api/tests/channel_inbound.rs",
            "the_callback_refuses_a_bad_secret_and_acks_a_foreign_chat",
        ),
        (
            "crates/api/tests/channel_inbound.rs",
            "a_webhook_gateway_uses_the_shared_grammar_and_the_same_identity_model",
        ),
    ),
    "one command grammar": (
        (
            "crates/actions/src/channel/command.rs",
            "the_lifecycle_verbs_map_to_the_registered_actions",
        ),
        (
            "crates/actions/src/channel/command.rs",
            "approve_and_reject_keep_the_legacy_text_shape",
        ),
        (
            "crates/actions/src/channel/command.rs",
            "a_structured_escape_hatch_requires_an_object",
        ),
        (
            "crates/actions/src/channel/command.rs",
            "anything_else_is_a_no_op_and_help_is_a_verb",
        ),
        (
            "crates/actions/src/channel/command.rs",
            "help_never_advertises_a_revoked_command",
        ),
    ),
    "one multicast dispatcher": (
        (
            "apps/server/tests/interaction_dispatch.rs",
            "one_approval_is_multicast_then_the_losers_are_closed",
        ),
        (
            "crates/store/tests/channel.rs",
            "a_replayed_fan_out_hits_the_unique_key_and_the_attempt_budget_lands_failed",
        ),
    ),
    "a tenant-admin grant matrix": (
        (
            "crates/api/tests/channel_policy.rs",
            "the_matrix_grants_a_lifecycle_action_but_never_an_eval_signoff",
        ),
        (
            "crates/api/tests/channel_policy.rs",
            "a_member_cannot_read_the_matrix_and_another_tenant_sees_its_own",
        ),
        (
            "crates/actions/src/channel/mod.rs",
            "an_override_beats_the_default_and_an_unknown_kind_has_none",
        ),
    ),
}

#: the recorded §5 gate result clause of the manifest gate.
RECORD_CLAUSE = (
    "accepted on the §5 Gate result at `99ed39f` plus the five-failure fix: clippy/fmt clean, "
    "lock OK, and every affected binary re-run green"
)

#: the five-failure fix's named affected binaries and the source/test file each resolves to.
AFFECTED_BINARIES: dict[str, str] = {
    "conveyor-api --lib": "crates/api/src/lib.rs",
    "externals_declared": "crates/api/tests/externals_declared.rs",
    "kata_role": "crates/api/tests/kata_role.rs",
    "channel_inbound": "crates/api/tests/channel_inbound.rs",
    "channel_policy": "crates/api/tests/channel_policy.rs",
    "conveyor-server --test prune": "apps/server/tests/prune.rs",
    "interaction_dispatch": "apps/server/tests/interaction_dispatch.rs",
    "conveyor-store --lib": "crates/store/src/lib.rs",
}

#: markers the plan's §5 Gate section must carry for the recorded gate result.
RECORD_MARKERS: tuple[str, ...] = (
    "99ed39f",
    "five-failure fix",
    "clippy/fmt clean",
    "lock OK",
    "affected binary",
)

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}"
    for clause in CLAUSES.values()
    for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))

#: a Rust test function: the test attribute, optional further attributes, then the fn signature.
TEST_FN = re.compile(
    r"#\[(?:tokio::)?test(?:\([^\]]*\))?\]"
    r"(?:\s*#\[[^\]]*\])*"
    r"\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\("
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s06d-connector-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"s06d-connector-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_gate() -> str:
    return str(manifest().get("project", {}).get("gate") or "").strip()


def manifest_clauses() -> list[str]:
    """The manifest gate, clause by clause: the capability list and the gate-record clause."""
    gate = manifest_gate()
    clauses: list[str] = []
    between = re.search(r"—\s*(.*?)\s*—", gate)
    if between:
        parts = re.split(r",\s*|\s+and\s+(?=a |one )", between.group(1))
        clauses = [part.strip() for part in parts if part.strip()]
    segments = [segment.strip() for segment in gate.split("—")]
    if len(segments) >= 3:
        tail = segments[2]
        if tail.startswith("is "):
            tail = tail[3:]
        tail = tail.rstrip(".")
        if tail:
            clauses.append(tail)
    return clauses


def defined_tests(source: str) -> set[str]:
    """Every Rust test function name in a source file (``#[test]`` / ``#[tokio::test]``)."""
    return set(TEST_FN.findall(source))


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
        raise SystemExit(
            f"s06d-connector-gate: git rev-parse HEAD failed: {completed.stderr.strip()}"
        )
    return completed.stdout.strip()


def record_problems() -> list[str]:
    """The §5 gate record: the plan names the result and its affected binaries exist."""
    problems: list[str] = []
    if not PLAN.is_file():
        return [f"{PLAN.relative_to(ROOT)} is missing"]
    text = read_text(PLAN)
    match = re.search(r"(?m)^## 5\. Gate\s*$(.*?)(?=^## |\Z)", text, flags=re.S)
    if not match:
        problems.append(f"{PLAN.relative_to(ROOT)} carries no '## 5. Gate' section")
        return problems
    section = match.group(1)
    for marker in RECORD_MARKERS:
        if marker not in section:
            problems.append(f"the plan's §5 Gate section does not record {marker!r}")
    for binary, path in AFFECTED_BINARIES.items():
        if binary not in section:
            problems.append(f"the plan's §5 Gate section does not name {binary!r}")
        file_path = ROOT / path
        if not file_path.is_file():
            problems.append(f"{binary} resolves to a missing file {path}")
        elif path.endswith(".rs") and "/src/" not in f"/{path}/" and not defined_tests(
            read_text(file_path)
        ):
            problems.append(f"{binary} test file {path} defines no test")
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    required = list(CLAUSES) + [RECORD_CLAUSE]
    for clause in declared:
        if clause not in required:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in required:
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
                problems.append(f"{name} is not a test defined in {path}")
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
    problems.extend(record_problems())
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
    elif "check-s06d-connector-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s06d-connector-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s06d-connector-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s06d-connector-gate: {len(CLAUSES)} clauses, {len(TESTS)} tests, the §5 gate record "
        f"and {len(AFFECTED_BINARIES)} affected binaries are mapped and bound"
    )
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"s06d-connector-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run "
            "at a declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s06d-connector-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"s06d-connector-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s06d-connector-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named "
        "tests"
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
