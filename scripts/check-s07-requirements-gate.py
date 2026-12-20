#!/usr/bin/env python3
"""The S07 requirements / catalogues / revisions / quality / search gate as an executable instrument.

`acceptance/programme/S07.toml` declares the gate:

    the relevance eval set beats the agreed baseline — 3 revisions with a dense sequence, an
    idempotent seed, both GIN indexes used, relevance targets met, traceability in both
    directions with 0 cross-tenant rows, quality read-only, and no orphan

This script binds every clause of that gate to the named tests, actions and structural checks
in the repository that prove it, and refuses a clause that maps to nothing, a test that no
longer exists or is hollow, or an acceptance manifest that does not bind this check.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests/actions/checks,
               the mapped tests are real (annotated, asserting; an ignored test only with its
               documented `--ignored` run reason), the RM coverage list is complete, and the
               manifest binds this check (no cargo)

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
MANIFEST = ROOT / "acceptance" / "programme" / "S07.toml"
PLAN = ROOT / "docs" / "plans" / "slices" / "S07-requirements-search.md"
ACTION_FILE = ROOT / "crates" / "actions" / "src" / "governance" / "quality.rs"
STORE_QUALITY_FILE = ROOT / "crates" / "store" / "src" / "quality.rs"
CHECK_ID = "S07-requirements-gate"

#: The declared gate, clause by clause, and the named executable evidence that discharges it.
#: A reference is `(kind, path-or-check, name)`:
#:   test    — a Rust test function in the named file
#:   action  — an action handler in the named file
#:   check   — a structural check built into this instrument
CLAUSES: dict[str, tuple[tuple[str, str, str], ...]] = {
    "the relevance eval set beats the agreed baseline": (
        (
            "test",
            "crates/api/tests/search_eval.rs",
            "full_text_beats_the_ilike_floor",
        ),
    ),
    "3 revisions with a dense sequence": (
        (
            "test",
            "crates/store/tests/s07_governance.rs",
            "create_update_transition_write_exactly_three_revisions",
        ),
        (
            "test",
            "crates/api/tests/s07_assets.rs",
            "update_requires_the_current_version_and_writes_exactly_one_revision",
        ),
        (
            "test",
            "crates/api/tests/s07_assets.rs",
            "create_update_transition_then_compare_reports_the_status_change",
        ),
    ),
    "an idempotent seed": (
        (
            "test",
            "crates/store/tests/s07_seed.rs",
            "the_catalogue_seed_imports_every_exported_row_and_is_idempotent",
        ),
        (
            "test",
            "crates/api/tests/s07_requests.rs",
            "a_dry_run_import_writes_nothing_and_a_real_one_imports_once",
        ),
        (
            "test",
            "crates/store/tests/s07_seed.rs",
            "the_dev_seed_leaves_dev_b_empty_and_is_idempotent",
        ),
    ),
    "both GIN indexes used": (
        (
            "test",
            "crates/api/tests/search_index.rs",
            "the_search_indexes_exist",
        ),
        (
            "test",
            "crates/api/tests/search_index.rs",
            "a_stemmed_query_uses_the_full_text_gin",
        ),
        (
            "test",
            "crates/api/tests/search_index.rs",
            "a_typo_query_uses_the_trigram_gin",
        ),
        (
            "test",
            "crates/api/tests/search_index.rs",
            "the_planner_picks_an_index_without_help_at_scale",
        ),
    ),
    "relevance targets met": (
        (
            "test",
            "crates/api/tests/search_eval.rs",
            "full_text_beats_the_ilike_floor",
        ),
        (
            "test",
            "crates/api/tests/search_eval.rs",
            "the_eval_data_is_structurally_sound",
        ),
    ),
    "traceability in both directions with 0 cross-tenant rows": (
        (
            "test",
            "crates/api/tests/s07_requests.rs",
            "a_trace_link_is_visible_from_both_ends_and_never_across_tenants",
        ),
        (
            "test",
            "crates/store/tests/s07_store.rs",
            "trace_links_read_both_directions_and_resolve_both_ends_in_tenant",
        ),
        (
            "test",
            "crates/store/tests/s07_store.rs",
            "the_trace_view_walks_requirement_to_run_step_artefact_and_evidence",
        ),
    ),
    "quality read-only": (
        (
            "action",
            "crates/actions/src/governance/quality.rs",
            "quality_score",
        ),
        (
            "test",
            "crates/store/tests/s07_store.rs",
            "quality_evaluations_append_and_similarity_is_read_in_tenant",
        ),
        ("check", "quality-read-only", ""),
    ),
    "no orphan": (
        ("check", "rm-coverage", ""),
        (
            "test",
            "crates/api/tests/s07_requests.rs",
            "an_orphan_card_in_a_governed_project_is_refused_and_writes_nothing",
        ),
    ),
}

#: The action name registered by a mapped action handler.
ACTION_NAMES = {"quality_score": "quality.score"}

FUNCTION = re.compile(r"(?m)^(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(")
#: A mapped function is a test only when it carries a test attribute and asserts something.
TEST_ATTRIBUTE = re.compile(r"#\[\s*(?:tokio::)?test\b")
IGNORE_ATTRIBUTE = re.compile(r'#\[\s*ignore\b(?:\s*=\s*"([^"]*)")?')
ASSERTION = re.compile(r"(?<![A-Za-z0-9_])(?:debug_)?assert(?:_eq|_ne|_matches)?\s*!")
ACTION_ATTRIBUTE = re.compile(r"#\[\s*crate::action\s*\(")
GOVERNED_ASSET_WRITE = re.compile(
    r"(?:UPDATE|INSERT\s+INTO|DELETE\s+FROM)\s+governed_asset", re.IGNORECASE
)
QUALITY_EVALUATION_WRITE = re.compile(r"INSERT\s+INTO\s+quality_evaluation", re.IGNORECASE)
RM_COVERAGE_HEADER = re.compile(
    r"\*\*RM coverage — 28 modules: (\d+) here, (\d+) dropped, (\d+) elsewhere\.\*\* No orphan\."
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def display_path(path: Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s07-requirements-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s07-requirements-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def declared_gate() -> str:
    return str(manifest().get("project", {}).get("gate") or "").strip()


def attribute_spans(source: str) -> list[tuple[int, int]]:
    """Every balanced `#[...]` attribute span in the source."""
    spans: list[tuple[int, int]] = []
    i = 0
    length = len(source)
    while i < length:
        if not source.startswith("#[", i):
            i += 1
            continue
        depth = 1
        j = i + 2
        while j < length and depth > 0:
            char = source[j]
            if char == '"':
                j += 1
                while j < length:
                    if source[j] == "\\":
                        j += 2
                        continue
                    if source[j] == '"':
                        j += 1
                        break
                    j += 1
                continue
            if char == "[":
                depth += 1
            elif char == "]":
                depth -= 1
            j += 1
        spans.append((i, j))
        i = j
    return spans


def gap_is_plain(gap: str) -> bool:
    """Whitespace and comments only — the ordinary gap between an attribute and its item."""
    for line in gap.splitlines():
        stripped = line.strip()
        if stripped and not stripped.startswith("//"):
            return False
    return True


def attribute_block(
    source: str, start: int, spans: list[tuple[int, int]] | None = None
) -> str:
    """The attributes directly attached to the item starting at ``start``."""
    if spans is None:
        spans = attribute_spans(source)
    attached: list[tuple[int, int]] = []
    cursor = start
    for begin, end in reversed(spans):
        if end > cursor:
            continue
        if not gap_is_plain(source[end:cursor]):
            break
        attached.append((begin, end))
        cursor = begin
    attached.reverse()
    if not attached:
        return ""
    return source[attached[0][0] : attached[-1][1]]


def body_span(source: str, open_brace: int) -> str | None:
    """The text inside the balanced braces starting at ``open_brace``, string/comment aware."""
    depth = 0
    i = open_brace
    length = len(source)
    while i < length:
        char = source[i]
        if char == '"':
            i += 1
            while i < length:
                if source[i] == "\\":
                    i += 2
                    continue
                if source[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if char == "r" and i + 1 < length and source[i + 1] in ('"', "#"):
            raw = re.match(r'r(#*)"', source[i:])
            if raw:
                marker = '"' + raw.group(1)
                end = source.find(marker, i + raw.end())
                i = length if end < 0 else end + len(marker)
                continue
        if char == "/" and i + 1 < length and source[i + 1] == "/":
            end = source.find("\n", i)
            i = length if end < 0 else end + 1
            continue
        if char == "/" and i + 1 < length and source[i + 1] == "*":
            nesting = 1
            j = i + 2
            while j < length and nesting > 0:
                if source.startswith("/*", j):
                    nesting += 1
                    j += 2
                elif source.startswith("*/", j):
                    nesting -= 1
                    j += 2
                else:
                    j += 1
            i = j
            continue
        if char == "'":
            literal = re.match(r"'(?:\\.|[^\\'])'", source[i:])
            if literal:
                i += literal.end()
                continue
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[open_brace + 1 : i]
        i += 1
    return None


def function_details(source: str) -> dict[str, tuple[str, str | None]]:
    """Every top-level function as ``name -> (attributes, body)``."""
    spans = attribute_spans(source)
    details: dict[str, tuple[str, str | None]] = {}
    for match in FUNCTION.finditer(source):
        name = match.group(1)
        attrs = attribute_block(source, match.start(), spans)
        brace = source.find("{", match.end())
        body = body_span(source, brace) if brace >= 0 else None
        details[name] = (attrs, body)
    return details


def expand_module_name(raw: str) -> list[str]:
    """Expand a brace group in a plan backtick name (`architecture_{a,b}` → three names)."""
    if "{" not in raw:
        return [raw]
    prefix, rest = raw.split("{", 1)
    if "}" not in rest:
        return [raw]
    inside, suffix = rest.split("}", 1)
    return [prefix + part.strip() + suffix for part in inside.split(",")]


def rm_coverage_problems() -> list[str]:
    """The plan's RM coverage list covers all 28 modules with no orphan (7 here, 2 dropped, 19 elsewhere)."""
    if not PLAN.is_file():
        return [f"{display_path(PLAN)} is missing"]
    text = read_text(PLAN)
    header = RM_COVERAGE_HEADER.search(text)
    if not header:
        return ["the slice plan carries no 'RM coverage — 28 modules: 7 here, 2 dropped, 19 elsewhere. No orphan.' line"]
    expected = [int(value) for value in header.groups()]
    problems: list[str] = []
    if sum(expected) != 28:
        problems.append(f"the coverage header sums to {sum(expected)}, not 28")
    groups: list[tuple[str, list[str]]] = []
    started = False
    for line in text[header.end() :].splitlines():
        if not line.strip():
            if started:
                break
            continue
        if line.startswith("- **"):
            started = True
            label = re.match(r"- \*\*([^*]+)\*\*", line)
            cleaned = re.sub(r"\([^)]*\)", " ", line)
            names: list[str] = []
            for raw in re.findall(r"`([^`]*)`", cleaned):
                names.extend(expand_module_name(raw))
            groups.append((label.group(1) if label else "?", names))
    if len(groups) != 3:
        problems.append(f"the coverage list carries {len(groups)} group(s), expected 3")
        return problems
    labels = ("here", "dropped", "elsewhere")
    all_names: list[str] = []
    for index, expected_count in enumerate(expected):
        label, names = groups[index]
        if expected_count and str(expected_count) not in label:
            problems.append(f"coverage group {label!r} does not state its count {expected_count}")
        if len(names) != expected_count:
            problems.append(f"coverage group {label!r} lists {len(names)} module(s), expected {expected_count}")
        all_names.extend(names)
    if len(all_names) != 28:
        problems.append(f"the coverage list names {len(all_names)} module(s), expected 28")
    duplicates = sorted({name for name in all_names if all_names.count(name) > 1})
    if duplicates:
        problems.append("module(s) appear in more than one coverage group: " + ", ".join(duplicates))
    return problems


def quality_read_only_problems() -> list[str]:
    """`quality.score` enqueues the score job and touches only `quality_evaluation`, never the asset."""
    problems: list[str] = []
    if not ACTION_FILE.is_file():
        return [f"{display_path(ACTION_FILE)} is missing"]
    details = function_details(read_text(ACTION_FILE))
    handler = details.get("quality_score")
    if handler is None:
        return ["the quality_score action handler is not defined in the quality module"]
    attrs, body = handler
    if not ACTION_ATTRIBUTE.search(attrs) or 'name = "quality.score"' not in attrs:
        problems.append("quality_score is not registered as the quality.score action")
    if body is None:
        problems.append("quality_score has no body")
    else:
        if "enqueue_quality_score_tx" not in body:
            problems.append("quality.score does not enqueue the post-commit scoring job")
        if GOVERNED_ASSET_WRITE.search(body):
            problems.append("quality.score writes the governed asset row")
    if not STORE_QUALITY_FILE.is_file():
        problems.append(f"{display_path(STORE_QUALITY_FILE)} is missing")
    else:
        store = read_text(STORE_QUALITY_FILE)
        if GOVERNED_ASSET_WRITE.search(store):
            problems.append("the quality store writes governed_asset")
        if not QUALITY_EVALUATION_WRITE.search(store):
            problems.append("the quality store carries no append-only quality_evaluation insert")
    return problems


def check_problems(name: str) -> list[str]:
    if name == "rm-coverage":
        return rm_coverage_problems()
    if name == "quality-read-only":
        return quality_read_only_problems()
    return [f"unknown built-in check {name!r}"]


def mapping_problems() -> list[str]:
    """The gate's shape: every declared clause mapped, every ref real, no hollow test."""
    problems: list[str] = []
    gate = declared_gate()
    if not gate:
        problems.append("the manifest declares no gate")
    for clause in CLAUSES:
        if clause not in gate:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    residual = gate
    for clause in sorted(CLAUSES, key=len, reverse=True):
        residual = residual.replace(clause, " ")
    residual = re.sub(r"\band\b", " ", residual)
    if re.search(r"[A-Za-z0-9]", residual):
        problems.append(f"manifest gate text is not fully mapped: {residual.strip()!r}")

    sources: dict[Path, dict[str, tuple[str, str | None]]] = {}
    for clause, refs in CLAUSES.items():
        if not refs:
            problems.append(f"clause {clause!r} maps to no test, action or check")
            continue
        seen: set[tuple[str, str, str]] = set()
        for kind, path_or_check, name in refs:
            ref = (kind, path_or_check, name)
            if ref in seen:
                problems.append(f"duplicate mapping {path_or_check}::{name} in clause {clause!r}")
                continue
            seen.add(ref)
            if kind == "test":
                path = ROOT / path_or_check
                if not path.is_file():
                    problems.append(f"{path_or_check} is missing")
                    continue
                if path not in sources:
                    sources[path] = function_details(read_text(path))
                details = sources[path].get(name)
                if details is None:
                    problems.append(f"{name} is not defined in {path_or_check}")
                    continue
                attrs, body = details
                if not TEST_ATTRIBUTE.search(attrs):
                    problems.append(f"{name} is not annotated as a test")
                ignored = IGNORE_ATTRIBUTE.search(attrs)
                if ignored and "--ignored" not in (ignored.group(1) or ""):
                    problems.append(f"{name} is marked #[ignore] without a documented --ignored run")
                if body is None:
                    problems.append(f"{name} has no body")
                elif not ASSERTION.search(body):
                    problems.append(f"{name} carries no assertion")
            elif kind == "action":
                path = ROOT / path_or_check
                if not path.is_file():
                    problems.append(f"{path_or_check} is missing")
                    continue
                if path not in sources:
                    sources[path] = function_details(read_text(path))
                details = sources[path].get(name)
                if details is None:
                    problems.append(f"{name} is not defined in {path_or_check}")
                    continue
                attrs, body = details
                expected_action = ACTION_NAMES.get(name, name)
                if not ACTION_ATTRIBUTE.search(attrs):
                    problems.append(f"{name} is not registered as a crate action")
                elif f'name = "{expected_action}"' not in attrs:
                    problems.append(f"{name} does not carry action name {expected_action!r}")
                if body is None:
                    problems.append(f"{name} has no body")
            elif kind == "check":
                problems.extend(f"built-in check {path_or_check!r}: {problem}" for problem in check_problems(path_or_check))
            else:
                problems.append(f"unknown reference kind {kind!r} for {path_or_check}::{name}")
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
    elif "check-s07-requirements-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s07-requirements-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s07-requirements-gate: {problem}", file=sys.stderr)
        return 1
    total = sum(len(refs) for refs in CLAUSES.values())
    print(
        f"s07-requirements-gate: {len(CLAUSES)} clauses and {total} named tests/actions/checks "
        "are mapped and bound"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    args = parser.parse_args(argv)
    if not args.self_test:
        parser.error("choose --self-test")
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
