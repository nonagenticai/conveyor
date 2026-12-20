#!/usr/bin/env python3
"""The T7 Operations gate as an executable instrument.

`acceptance/programme/T7.toml` declares the gate:

    An injected pod failure is triaged, mitigated by an approved write, resolved and
    postmortemed; a destructive action without the tenant's configured approvals is refused;
    restart, scale, rollback and flag-flip are callable.

This script binds every clause of that gate to the named tests in the repository that prove
it, proves the ops action registry carries the named lifecycle actions, the four destructive
write verbs and the live-proof procedure, and can validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the registry declares the lifecycle actions and
               the four destructive verbs, the live-proof script carries its named steps and
               the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T7.json` records this
               check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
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
MANIFEST = ROOT / "acceptance" / "programme" / "T7.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T7.json"
CHECK_ID = "T7-ops-gate"
INCIDENTS = ROOT / "crates" / "actions" / "src" / "ops" / "incidents.rs"
WRITES = ROOT / "crates" / "actions" / "src" / "ops" / "writes.rs"
LIVE_PROOF = ROOT / "scripts" / "ops-live-proof.sh"

LIFECYCLE_ACTIONS = (
    "ops.incident",
    "ops.triage",
    "ops.mitigate",
    "ops.postmortem",
    "ops.resolve",
)
WRITE_VERBS = ("ops.restart", "ops.scale", "ops.rollback", "ops.flag_flip")
LIVE_STEPS = (
    "inject",
    "open",
    "triage",
    "request",
    "wait",
    "mitigate",
    "resolve",
    "assert",
    "cleanup",
)

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "an injected pod failure is triaged, mitigated by an approved write, resolved and "
        "postmortemed"
    ): (
        ("crates/actions/tests/ops.rs", "an_incident_is_triaged_with_no_write"),
        (
            "crates/actions/tests/ops.rs",
            "an_approved_mitigation_sets_mitigated_at_with_a_read_back",
        ),
        ("crates/actions/tests/ops.rs", "an_incident_resolves_with_a_linked_postmortem"),
        ("crates/api/tests/ops_incident.rs", "an_incident_resolves_with_a_linked_postmortem"),
    ),
    "a destructive action without the tenant's configured approvals is refused": (
        ("crates/actions/tests/ops_write.rs", "a_destructive_call_without_approval_is_refused"),
        (
            "crates/actions/tests/destructive_gate.rs",
            "every_destructive_action_refuses_without_an_approval",
        ),
        ("crates/actions/tests/ops_write.rs", "an_approval_for_another_target_is_refused"),
        ("crates/actions/tests/ops.rs", "the_tenant_policy_sets_the_quorum"),
    ),
    "restart, scale, rollback and flag-flip are callable": (
        ("crates/actions/tests/ops.rs", "the_four_write_verbs_are_callable_and_read_back"),
        ("crates/actions/tests/ops.rs", "an_undeclared_verb_is_refused"),
        ("crates/actions/tests/ops_host.rs", "the_restart_reads_back"),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t7-ops-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t7-ops-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def normalise(clause: str) -> str:
    return clause.strip().rstrip(".").strip().lower()


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' boundaries into normalised clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [normalise(part) for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def declared_actions(source: str) -> dict[str, bool]:
    """Every `#[crate::action(...)]` block: action name -> whether it is destructive."""
    actions: dict[str, bool] = {}
    for block in source.split("#[crate::action(")[1:]:
        head = block.split(")]", 1)[0]
        name = re.search(r'name\s*=\s*"([^"]+)"', head)
        if name:
            actions[name.group(1)] = 'effect = "destructive"' in head
    return actions


def registry_problems() -> list[str]:
    """The registry declares the lifecycle actions, the four destructive verbs and the proof."""
    problems: list[str] = []
    if not INCIDENTS.is_file():
        problems.append(str(INCIDENTS.relative_to(ROOT)) + " is missing")
    else:
        incident_actions = declared_actions(read_text(INCIDENTS))
        for action in LIFECYCLE_ACTIONS:
            if action not in incident_actions:
                problems.append(f"{action} is not declared in {INCIDENTS.relative_to(ROOT)}")
    if not WRITES.is_file():
        problems.append(str(WRITES.relative_to(ROOT)) + " is missing")
    else:
        write_actions = declared_actions(read_text(WRITES))
        for action in WRITE_VERBS:
            if action not in write_actions:
                problems.append(f"{action} is not declared in {WRITES.relative_to(ROOT)}")
            elif not write_actions[action]:
                problems.append(
                    f"{action} is not declared `effect = \"destructive\"` in "
                    f"{WRITES.relative_to(ROOT)}"
                )
    if not LIVE_PROOF.is_file():
        problems.append(str(LIVE_PROOF.relative_to(ROOT)) + " is missing")
    else:
        proof = read_text(LIVE_PROOF)
        for step in LIVE_STEPS:
            if not re.search(rf"(?m)^\s*{step}\)", proof):
                problems.append(f"ops-live-proof.sh has no `{step}` step")
        if "--self-test)" not in proof:
            problems.append("ops-live-proof.sh has no `--self-test` mode")
    return problems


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
        if normalise(clause) not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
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
    problems.extend(registry_problems())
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
    elif "check-t7-ops-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t7-ops-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t7-ops-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t7-ops-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound")
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t7-ops-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T7",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t7-ops-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [
        row
        for row in evidence.get("checks", [])
        if str(row.get("id")) == CHECK_ID
    ]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t7-ops-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t7-ops-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the fresh-evidence receipt")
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

_gate_original_check = check


def check(*args, **kwargs):
    problems = list(
        gate_evidence.project_receipt_problems(
            globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
        )
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    return _gate_original_check(*args, **kwargs)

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
