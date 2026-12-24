#!/usr/bin/env python3
"""The T19F decision-forum gate as an executable binding (#2900).

`acceptance/programme/T19F.toml` declares the gate:

    A policy change is authored through the tenant's authoring route and published as a new
    immutable meeting_type version while an in-flight meeting keeps its pinned version; a
    board subject decision is taken in a board sitting with one approval_decision row per
    qualifying seat carrying via='meeting'; a cadence row names its meeting type and
    materialises exactly one meeting; the direct architecture.board_decide path is unchanged;
    and the project's closure review defers closure to the tranche-6 review.

This script binds every clause of that gate to the executable evidence in the repository: the
named real-Postgres tests in `crates/api/tests/meetings_authoring.rs`,
`crates/api/tests/meetings_binding.rs` and `crates/api/tests/meetings_policy.rs` for the four
capability clauses, and the checked-in closure review for the closure-deferral clause. It never
runs cargo: the compile/test verdict is the repository's CI. The live-record half of the same
gate is `scripts/t19f-live-gate-check.py --check` (bound as `T19F-live-gate` in the manifest).

Modes:
  --self-test  assert every manifest gate clause maps to existing named tests/evidence, no
               duplicate mapping, and the manifest binds this check and the live gate

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path
import importlib.util
import json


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
MANIFEST = ROOT / "acceptance" / "programme" / "T19F.toml"
CHECK_ID = "T19F-forum-gate"
LIVE_CHECK_ID = "T19F-live-gate"

#: the manifest gate, clause by clause, and the evidence that proves each one.
#: `*.rs` entries name a test defined as a `#[test]` / `#[tokio::test]` function in that file;
#: `*.md` entries name a statement that must occur in that checked-in document.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "A policy change is authored through the tenant's authoring route and published as a "
        "new immutable meeting_type version while an in-flight meeting keeps its pinned version"
    ): (
        ("crates/api/tests/meetings_authoring.rs", "policy_publish_versions_meeting_type"),
        ("crates/api/tests/meetings_authoring.rs", "policy_publish_requires_review"),
        ("crates/api/tests/meetings_authoring.rs", "a_reused_asset_key_is_refused"),
        ("crates/api/tests/meetings_authoring.rs", "type_list_and_get_read_versions"),
    ),
    (
        "a board subject decision is taken in a board sitting with one approval_decision row per "
        "qualifying seat carrying via='meeting'"
    ): (
        ("crates/api/tests/meetings_binding.rs", "board_sitting_uses_close_item"),
        ("crates/api/tests/meetings_binding.rs", "a_body_without_a_type_refuses_a_sitting"),
        ("crates/api/tests/meetings_binding.rs", "a_quorum_miss_defers_inquorate"),
    ),
    "a cadence row names its meeting type and materialises exactly one meeting": (
        ("crates/api/tests/meetings_binding.rs", "cadence_materialise_is_idempotent"),
        ("crates/api/tests/meetings_binding.rs", "a_cadence_without_a_type_is_refused"),
        ("crates/api/tests/meetings_binding.rs", "the_cadence_item_resolves"),
        ("crates/api/tests/meetings_policy.rs", "a_second_live_meeting_in_a_slot_is_refused"),
    ),
    "the direct architecture.board_decide path is unchanged": (
        ("crates/api/tests/meetings_binding.rs", "the_direct_board_decide_path_still_works"),
    ),
    "and the project's closure review defers closure to the tranche-6 review.": (
        ("docs/plans/T19F/closure-review.md", "Project closure is deferred to the tranche-6 review"),
    ),
}


def canonical(text: str) -> str:
    return " ".join(text.split()).strip()


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t19f-forum-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t19f-forum-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = canonical(str(manifest().get("project", {}).get("gate") or ""))
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every function carrying a `#[test]` / `#[tokio::test]` attribute in a Rust test file."""
    names: set[str] = set()
    armed = False
    for line in source.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("//"):
            continue
        if stripped.startswith("#["):
            if re.search(r"^#\[\s*(?:[A-Za-z_][\w:]*::)?test\b", stripped):
                armed = True
            continue
        match = re.match(r"^(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", stripped)
        if match:
            if armed:
                names.add(match.group(1))
            armed = False
    return names


def mapping_problems() -> list[str]:
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    mapped = {canonical(clause): refs for clause, refs in CLAUSES.items()}
    for clause in declared:
        if clause not in mapped:
            problems.append(f"manifest gate clause {clause!r} maps to no evidence")
    for clause in mapped:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    sources: dict[str, object] = {}
    seen: dict[str, str] = {}
    for clause in declared:
        refs = mapped.get(clause, ())
        if not refs:
            continue
        for path, name in refs:
            ref = f"{path}::{name}"
            if ref in seen:
                problems.append(f"{ref} is mapped to both {seen[ref]!r} and {clause!r}")
            seen[ref] = clause
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = None
                else:
                    text = read_text(file_path)
                    if path.endswith(".rs"):
                        sources[path] = defined_tests(text)
                    else:
                        sources[path] = canonical(text)
            source = sources[path]
            if source is None:
                continue
            if path.endswith(".rs"):
                if name not in source:
                    problems.append(f"{name} is not a test defined in {path}")
            elif canonical(name) not in source:
                problems.append(f"{name!r} is not stated in {path}")
    return problems


def binding_problems() -> list[str]:
    problems: list[str] = []
    data = manifest()
    gate_checks = (data.get("project") or {}).get("gate_checks")
    if not isinstance(gate_checks, list):
        gate_checks = []
    for check_id, needle in (
        (CHECK_ID, "check-t19f-forum-gate.py --self-test"),
        (LIVE_CHECK_ID, "t19f-live-gate-check.py --check"),
    ):
        if check_id not in gate_checks:
            problems.append(f"{check_id} is not in the manifest gate_checks")
        rows = [c for c in data.get("check", []) if str(c.get("id")) == check_id]
        if len(rows) != 1:
            problems.append(f"the manifest carries {len(rows)} check row(s) with id {check_id}")
        elif str(rows[0].get("kind")) != "command":
            problems.append(f"{check_id} is not a command check")
        elif needle not in str(rows[0].get("command") or ""):
            problems.append(f"{check_id} does not run {needle}")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t19f-forum-gate: {problem}", file=sys.stderr)
        return 1
    refs = sum(len(v) for v in CLAUSES.values())
    print(
        f"t19f-forum-gate: {len(CLAUSES)} clauses and {refs} evidence references are mapped "
        f"and bound"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true", help="check the gate binding")
    args = parser.parse_args(argv)
    if not args.self_test:
        parser.error("--self-test is required")
    return self_test()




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

def _gate_generic_check():
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    problems = []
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
    try:
        problems.extend(gate_evidence.project_receipt_problems(root, globals()))
    except Exception as error:
        problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    print(f"{_gate_prefix()}: the receipt records content-bound evidence for the mapped gate")
    return 0

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if True and "--check" in args:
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
