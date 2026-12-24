#!/usr/bin/env python3
"""The S06c MCP tasks gate as an executable instrument.

`acceptance/programme/S06c.toml` declares the gate:

    At the end, an MCP client that declares `io.modelcontextprotocol/tasks` calls
    `projects.execute`, receives `resultType:"task"`, polls `tasks/get` through a project
    that waits on an approval, answers it with `tasks/update`, and reads a terminal result
    — with no Python service in the path and no new table.

This script binds every clause of that gate to the named tests in the repository that prove
it, and to the static shape that proves the negative half ("no Python service in the path
and no new table"): migration 0023_s06c_mcp_tasks.sql adds two indexes and no table, and the
MCP task handlers in `crates/actions/src/mcp{,.tasks}.rs` serve Postgres directly.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, the static
               shape holds, and the manifest binds this check (no cargo)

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
MANIFEST = ROOT / "acceptance" / "programme" / "S06c.toml"
CHECK_ID = "S06c-mcp-tasks-gate"
MIGRATION = ROOT / "migrations" / "0023_s06c_mcp_tasks.sql"
MCP_SERVER = ROOT / "crates" / "actions" / "src" / "mcp.rs"
MCP_TASKS = ROOT / "crates" / "actions" / "src" / "mcp" / "tasks.rs"

#: the manifest gate, partitioned clause by clause, and the (test file, test name) that
#: prove each one. The clause keys concatenate with single spaces to the manifest gate.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "At the end, an MCP client that declares `io.modelcontextprotocol/tasks` calls "
    "`projects.execute`,": (
        ("crates/api/tests/mcp_tasks.rs", "mcp_tasks_lifecycle_is_the_run_lifecycle"),
        (
            "crates/actions/tests/parity_http_mcp.rs",
            "every_registered_action_returns_the_same_body_over_http_and_mcp",
        ),
        (
            "crates/actions/tests/mcp_tasks_contract.rs",
            "only_projects_execute_is_task_capable",
        ),
    ),
    'receives `resultType:"task"`,': (
        (
            "crates/actions/tests/mcp_tasks_contract.rs",
            "a_task_start_names_the_run_and_carries_the_ttl",
        ),
        ("crates/api/tests/mcp_tasks.rs", "mcp_tasks_lifecycle_is_the_run_lifecycle"),
        (
            "crates/actions/tests/parity_http_mcp.rs",
            "every_registered_action_returns_the_same_body_over_http_and_mcp",
        ),
    ),
    "polls `tasks/get` through a project that waits on an approval,": (
        ("crates/api/tests/mcp_tasks.rs", "mcp_tasks_lifecycle_is_the_run_lifecycle"),
        (
            "crates/api/tests/mcp_tasks.rs",
            "mcp_tasks_answers_a_question_under_a_delegation",
        ),
        ("crates/actions/tests/tool_progress.rs", "tasks_meta_surfaces_progress"),
    ),
    "answers it with `tasks/update`,": (
        ("crates/api/tests/mcp_tasks.rs", "mcp_tasks_lifecycle_is_the_run_lifecycle"),
        (
            "crates/api/tests/mcp_tasks.rs",
            "mcp_tasks_answers_a_question_under_a_delegation",
        ),
    ),
    "and reads a terminal result — with no Python service in the path and no new table.": (
        ("crates/api/tests/mcp_tasks.rs", "mcp_tasks_lifecycle_is_the_run_lifecycle"),
        (
            "crates/actions/tests/mcp_tasks_contract.rs",
            "only_projects_execute_is_task_capable",
        ),
        (
            "crates/store/tests/transitions.rs",
            "a_project_execution_is_create_or_return_and_the_index_refuses_a_second_live_run",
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
        raise SystemExit(f"s06c-mcp-tasks-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"s06c-mcp-tasks-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_gate() -> str:
    return normalize(str(manifest().get("project", {}).get("gate") or ""))


FUNCTION = re.compile(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(")
#: A mapped function is a test only when it carries a test attribute, is not ignored, and
#: asserts something — a hollow or disabled test would otherwise satisfy the mapping.
TEST_ATTRIBUTE = re.compile(r"#\[\s*(?:tokio::)?test\b")
IGNORE_ATTRIBUTE = re.compile(r"#\[\s*ignore\b")
ASSERTION = re.compile(
    r"(?<![A-Za-z0-9_])(?:debug_)?assert(?:_eq|_ne|_matches)?\s*!"
)


def attribute_block(source: str, start: int) -> str:
    """The attributes directly attached to the item starting at ``start``."""
    lines = source[:start].splitlines(keepends=True)
    collected: list[str] = []
    for line in reversed(lines):
        stripped = line.strip()
        if stripped.startswith("#[") or stripped.startswith("//"):
            collected.append(line)
            continue
        break
    return "".join(reversed(collected))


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


def test_details(source: str) -> dict[str, tuple[str, str | None]]:
    """Every top-level function as ``name -> (attributes, body)``."""
    details: dict[str, tuple[str, str | None]] = {}
    for match in FUNCTION.finditer(source):
        name = match.group(1)
        attrs = attribute_block(source, match.start())
        brace = source.find("{", match.end())
        body = body_span(source, brace) if brace >= 0 else None
        details[name] = (attrs, body)
    return details


def static_problems() -> list[str]:
    """The 'no Python service in the path and no new table' half of the gate."""
    problems: list[str] = []
    if not MIGRATION.is_file():
        problems.append(f"{MIGRATION.relative_to(ROOT)} is missing")
    else:
        migration = read_text(MIGRATION)
        if re.search(r"(?im)^\s*(?:CREATE|ALTER)\s+TABLE\b", migration):
            problems.append("migrations/0023_s06c_mcp_tasks.sql creates or alters a table")
        for index_name in ("uq_run_project_live", "approval_project_idx"):
            if index_name not in migration:
                problems.append(f"migrations/0023_s06c_mcp_tasks.sql lacks index {index_name}")
    if not MCP_TASKS.is_file():
        problems.append(f"{MCP_TASKS.relative_to(ROOT)} is missing")
    else:
        tasks = read_text(MCP_TASKS)
        for symbol in ("pub async fn get(", "pub async fn update(", "pub async fn cancel("):
            if symbol not in tasks:
                problems.append(f"crates/actions/src/mcp/tasks.rs lacks `{symbol}`")
        if "python" in tasks.lower():
            problems.append("crates/actions/src/mcp/tasks.rs references a Python service")
    if not MCP_SERVER.is_file():
        problems.append(f"{MCP_SERVER.relative_to(ROOT)} is missing")
    else:
        server = read_text(MCP_SERVER)
        if ".enable_tasks()" not in server:
            problems.append("crates/actions/src/mcp.rs does not enable the tasks extension")
        for hook in ("async fn get_task(", "async fn update_task(", "async fn cancel_task("):
            if hook not in server:
                problems.append(f"crates/actions/src/mcp.rs lacks `{hook}`")
        if "python" in server.lower():
            problems.append("crates/actions/src/mcp.rs references a Python service")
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
    sources: dict[str, dict[str, tuple[str, str | None]]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = {}
                else:
                    sources[path] = test_details(read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
            else:
                attrs, body = sources[path][name]
                if not TEST_ATTRIBUTE.search(attrs):
                    problems.append(f"{name} in {path} is not annotated as a test")
                if IGNORE_ATTRIBUTE.search(attrs):
                    problems.append(
                        f"{name} in {path} is marked #[ignore] and would not exercise the gate"
                    )
                if body is None:
                    problems.append(f"{name} in {path} has no body")
                elif not ASSERTION.search(body):
                    problems.append(f"{name} in {path} carries no assertion")
    problems.extend(static_problems())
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
        "check-s06c-mcp-tasks-gate.py" not in str(rows[0].get("command"))
        or "--self-test" not in str(rows[0].get("command"))
    ):
        problems.append(f"{CHECK_ID} does not run check-s06c-mcp-tasks-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s06c-mcp-tasks-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s06c-mcp-tasks-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--self-test",
        action="store_true",
        required=True,
        help="check the mapping, the static shape and the manifest binding",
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
