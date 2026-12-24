#!/usr/bin/env python3
"""The S08 Governance, modelling, render and export gate as an executable instrument.

`acceptance/programme/S08.toml` declares the gate:

    S08's gate is golden SVG/PNG/PDF/XMI fixtures, and Part A's round-trip is the governance
    floor.

This script binds every clause of that gate to the named tests in the repository that prove
it, verifies the checked-in golden fixture bytes (three models x SVG/PNG/PDF) against their
SHA-256 manifest, checks the checked-in ArchiMate XMI fixtures parse, and proves the manifest
binds this check.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, the golden
               bytes and XMI fixtures match the checked-in record, and the manifest binds this
               check (no cargo)

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tomllib
import xml.etree.ElementTree as ElementTree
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
MANIFEST = ROOT / "acceptance" / "programme" / "S08.toml"
CHECK_ID = "S08-render-export-gate"
GOLDEN_DIR = ROOT / "crates" / "render" / "tests" / "golden"
GOLDEN_MANIFEST = GOLDEN_DIR / "manifest.json"
XMI_TESTS = ROOT / "crates" / "render" / "tests" / "xmi_roundtrip.rs"
XMI_FIXTURES: tuple[str, ...] = (
    "docs/evidence/standards-authoring/archimate/s08-a-psa.conveyor.xmi",
    "docs/evidence/standards-authoring/archimate/s08-a-psa.archi.xmi",
    "docs/evidence/standards-authoring/archimate/s08-b-hld.conveyor.xmi",
    "docs/evidence/standards-authoring/archimate/s08-b-hld.archi.xmi",
)
GOLDEN_MODELS = ("a", "b", "c")
GOLDEN_FORMATS = ("svg", "png", "pdf")
ARCHIMATE_NS = "http://www.opengroup.org/xsd/archimate/3.0/"

#: the manifest gate, partitioned clause by clause, and the (test file, test name) that
#: prove each one. The clause keys concatenate with single spaces to the manifest gate.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "S08's gate is golden SVG/PNG/PDF/XMI fixtures,": (
        ("crates/render/tests/golden.rs", "every_fixture_matches_its_golden_bytes"),
        ("crates/render/tests/golden.rs", "rendering_twice_produces_the_same_bytes"),
        ("crates/render/tests/golden.rs", "each_format_is_actually_that_format"),
        (
            "crates/render/tests/golden.rs",
            "the_insertion_order_of_the_graph_does_not_move_a_byte",
        ),
        ("crates/render/tests/xmi_roundtrip.rs", "export_is_deterministic"),
        (
            "crates/render/tests/xmi_roundtrip.rs",
            "the_dialect_follows_the_model_language",
        ),
        (
            "crates/render/tests/xmi_roundtrip.rs",
            "archimate_round_trip_is_canonically_equal",
        ),
        (
            "crates/render/tests/xmi_roundtrip.rs",
            "uml_round_trip_is_canonically_equal",
        ),
        (
            "crates/render/tests/xmi_roundtrip.rs",
            "a_re_export_after_the_store_is_canonically_equal",
        ),
        (
            "crates/render/tests/xmi_roundtrip.rs",
            "the_archi_5_12_round_trip_preserves_the_s08_models",
        ),
        (
            "crates/api/tests/model_render.rs",
            "the_byte_route_returns_exactly_the_bytes_the_action_returns",
        ),
        (
            "crates/api/tests/model_render.rs",
            "the_xmi_route_returns_the_document_the_action_returned",
        ),
    ),
    "and Part A's round-trip is the governance floor.": (
        (
            "crates/api/tests/portfolio_roundtrip.rs",
            "every_family_round_trips_and_announces_one_event_per_mutation",
        ),
        (
            "crates/api/tests/portfolio_roundtrip.rs",
            "s08_owns_no_principles_or_decisions_action",
        ),
        (
            "crates/store/tests/s08_portfolio.rs",
            "every_family_round_trips_and_the_update_bumps_the_version",
        ),
        (
            "crates/store/tests/s08_portfolio.rs",
            "a_second_tenant_reads_no_portfolio_rows",
        ),
        (
            "crates/store/tests/s08_models.rs",
            "the_seven_model_tables_force_rls_with_one_policy_each",
        ),
        (
            "crates/store/tests/s08_models.rs",
            "publish_freezes_one_revision_and_supersedes_the_previous",
        ),
        (
            "crates/store/tests/s08_models.rs",
            "deleting_a_model_removes_its_whole_graph_and_revisions",
        ),
        (
            "crates/api/tests/model_profile.rs",
            "a_model_round_trips_publishes_and_compares",
        ),
        (
            "crates/api/tests/model_profile.rs",
            "an_out_of_profile_element_kind_is_refused_at_the_door",
        ),
    ),
}

#: the file-qualified test filters the gate names, in first-seen order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause
    )
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def normalize(text: str) -> str:
    return " ".join(text.split())


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s08-render-export-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"s08-render-export-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_gate() -> str:
    return normalize(str(manifest().get("project", {}).get("gate") or ""))


def defined_tests(source: str) -> set[str]:
    """Every top-level ``fn`` / ``async fn`` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def fixture_problems() -> list[str]:
    """The golden SVG/PNG/PDF bytes and the XMI fixtures match the checked-in record."""
    problems: list[str] = []
    if not GOLDEN_MANIFEST.is_file():
        problems.append(f"{GOLDEN_MANIFEST.relative_to(ROOT)} is missing")
    else:
        try:
            manifest_rows = json.loads(read_text(GOLDEN_MANIFEST))
        except json.JSONDecodeError as error:
            problems.append(f"the golden manifest is not JSON: {error}")
            manifest_rows = None
        if isinstance(manifest_rows, dict):
            expected = [
                f"{model}/diagram.{fmt}"
                for model in GOLDEN_MODELS
                for fmt in GOLDEN_FORMATS
            ]
            if sorted(manifest_rows) != sorted(expected):
                problems.append(
                    "the golden manifest names "
                    f"{sorted(manifest_rows)}, not the three fixtures x three formats"
                )
            for name in expected:
                entry = manifest_rows.get(name)
                if not isinstance(entry, dict):
                    problems.append(f"{name} has no golden manifest entry")
                    continue
                path = GOLDEN_DIR / name
                if not path.is_file():
                    problems.append(f"{path.relative_to(ROOT)} is missing")
                    continue
                blob = path.read_bytes()
                if entry.get("byte_len") != len(blob):
                    problems.append(
                        f"{name} has {len(blob)} bytes, the manifest records "
                        f"{entry.get('byte_len')}"
                    )
                if entry.get("sha256") != digest(blob):
                    problems.append(f"{name} does not match its recorded sha256")
                fmt = name.rsplit(".", 1)[-1]
                if fmt == "svg" and not blob.startswith(b'<?xml'):
                    problems.append(f"{name} is not an XML SVG document")
                if fmt == "png" and not blob.startswith(b"\x89PNG\r\n\x1a\n"):
                    problems.append(f"{name} carries no PNG signature")
                if fmt == "pdf" and not blob.startswith(b"%PDF-"):
                    problems.append(f"{name} carries no PDF header")
        elif manifest_rows is not None:
            problems.append(f"{GOLDEN_MANIFEST.relative_to(ROOT)} is not a JSON object")
    xmi_source = read_text(XMI_TESTS) if XMI_TESTS.is_file() else ""
    for relative in XMI_FIXTURES:
        path = ROOT / relative
        if not path.is_file():
            problems.append(f"{relative} is missing")
            continue
        try:
            root = ElementTree.fromstring(path.read_bytes())
        except ElementTree.ParseError as error:
            problems.append(f"{relative} is not parseable XML: {error}")
            continue
        if root.tag != f"{{{ARCHIMATE_NS}}}model":
            problems.append(f"{relative} is not an ArchiMate 3.0 model document")
        if path.name not in xmi_source:
            problems.append(f"{path.name} is not bound into crates/render/tests/xmi_roundtrip.rs")
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: clauses partition the manifest gate; every named test is defined."""
    problems: list[str] = []
    gate = manifest_gate()
    if not gate:
        problems.append("the manifest declares no gate")
    joined = normalize(" ".join(CLAUSES))
    if gate and joined != gate:
        problems.append(
            "the clause map does not partition the manifest gate exactly: "
            f"mapped {joined!r} vs declared {gate!r}"
        )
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
    problems.extend(fixture_problems())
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
    elif (
        "check-s08-render-export-gate.py" not in str(rows[0].get("command"))
        or "--self-test" not in str(rows[0].get("command"))
    ):
        problems.append(
            f"{CHECK_ID} does not run check-s08-render-export-gate.py --self-test"
        )
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s08-render-export-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s08-render-export-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped "
        f"and bound; {len(GOLDEN_MODELS) * len(GOLDEN_FORMATS)} golden artefacts and "
        f"{len(XMI_FIXTURES)} XMI fixtures verified"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--self-test",
        action="store_true",
        required=True,
        help="check the mapping, the fixtures and the manifest binding",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return 1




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
