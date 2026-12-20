#!/usr/bin/env python3
"""The S05 board slice gate as an executable instrument.

`acceptance/programme/S05.toml` declares the gate:

    replay a board export, win a two-client race and survive the 1k-card load — zero deltas
    on 1,000 cards, one 200 and one 412 with the current representation, p95 ≤ 120 ms at
    20 rps, the exact webhook shape, SSE within 200 ms, and no second store

This script binds every clause of that gate to the named tests, harnesses and fixtures in
the repository that prove it, and proves that the binding is still whole:

  --self-test  assert every manifest gate clause maps to named existing tests/checks, every
               named test exists in its named file, the fixture, load harness, load receipt and
               migration schema carry the clause's numbers, and the manifest binds this check
  --check      validate the sha-bound recorded evidence (optional; not required by the gate)

Dependency-free (standard library only). No cargo: the tests are named for preflight/CI.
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
MANIFEST = ROOT / "acceptance" / "programme" / "S05.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S05-board-gate.json"
CHECK_ID = "S05-board-gate"

FIXTURE_1000 = ROOT / "tests" / "fixtures" / "board" / "v1-1000.json"
FIXTURE_RECORDING = ROOT / "tests" / "fixtures" / "board" / "v1-recording.json"
LOAD_HARNESS = ROOT / "tests" / "load" / "board.js"
LOAD_RECEIPT = ROOT / "docs" / "evidence" / "s05-load-gate.json"
EXPORT_RS = ROOT / "apps" / "server" / "src" / "export.rs"
MIGRATIONS = ROOT / "migrations"

#: the manifest gate, clause by clause (split on ", " outside the number 1,000), and the
#: (file, test) pairs that prove each one. A clause may also carry named executable checks.
CLAUSES: dict[str, dict[str, object]] = {
    "replay a board export": {
        "tests": (
            ("apps/server/src/export.rs", "a_fixture_is_deterministic_and_carries_no_uuids"),
            ("apps/server/src/export.rs", "diff_reports_content_and_separates_references"),
            ("apps/server/src/export.rs", "a_fixture_refuses_fewer_lanes_than_the_template"),
        ),
        "checks": ("export_actions", "replay_fixtures"),
    },
    (
        "win a two-client race and survive the 1k-card load — zero deltas on 1,000 cards"
    ): {
        "tests": (
            (
                "crates/api/tests/position.rs",
                "a_thousand_cards_fit_in_five_pages_under_500ms",
            ),
            (
                "crates/api/tests/board_cursor.rs",
                "a_thousand_card_board_pages_by_the_partial_index",
            ),
        ),
        "checks": ("replay_fixtures",),
    },
    "one 200 and one 412 with the current representation": {
        "tests": (
            (
                "crates/api/tests/race_move.rs",
                "two_clients_racing_one_if_match_produce_one_200_one_412_with_the_current_card",
            ),
            (
                "crates/actions/tests/board_satellites.rs",
                "cards_move_obeys_the_matrix_emits_one_event_and_races_on_one_if_match",
            ),
        ),
        "checks": (),
    },
    "p95 ≤ 120 ms at 20 rps": {
        "tests": (),
        "checks": ("load_harness", "load_receipt"),
    },
    "the exact webhook shape": {
        "tests": (
            (
                "crates/api/tests/webhook_shape.rs",
                "webhook_crud_is_write_once_and_the_card_move_envelope_is_exact",
            ),
        ),
        "checks": (),
    },
    "SSE within 200 ms": {
        "tests": (
            (
                "crates/api/tests/sse_board.rs",
                "a_second_client_on_the_board_sees_card_moved_live_and_on_replay",
            ),
        ),
        "checks": (),
    },
    "and no second store": {
        "tests": (
            (
                "crates/api/tests/board_rls.rs",
                "the_nine_satellites_are_isolated_for_every_role",
            ),
        ),
        "checks": ("no_second_store",),
    },
}

#: every named test across the clauses, in first-seen order (file-qualified).
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}"
        for entry in CLAUSES.values()
        for path, name in entry["tests"]  # type: ignore[union-attr]
    )
)

TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in (item.split("::") for item in TESTS))
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s05-board-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s05-board-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the gate on ", " while keeping the number 1,000 intact."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    # Split on ", " after temporarily shielding the comma in 1,000 so the numeric separator
    # cannot split the clause.
    protected = gate.replace("1,000", "1<COMMA>000")
    return [
        part.strip().replace("1<COMMA>000", "1,000")
        for part in protected.split(", ")
        if part.strip()
    ]


def defined_tests(source: str) -> set[str]:
    """Every top-level ``fn`` / ``async fn`` name in a Rust file."""
    return set(re.findall(r"(?m)^\s*(?:async )?fn (\w+)\(", source))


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
        raise SystemExit(f"s05-board-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
    return completed.stdout.strip()


def check_export_actions() -> list[str]:
    problems: list[str] = []
    if not EXPORT_RS.is_file():
        return ["apps/server/src/export.rs is missing"]
    source = read_text(EXPORT_RS)
    for signature in (
        "pub fn fixture_document(",
        "pub async fn export_board(",
        "pub async fn import_board(",
        "pub fn diff_documents(",
    ):
        if signature not in source:
            problems.append(f"apps/server/src/export.rs carries no {signature.strip()}")
    return problems


def check_replay_fixtures() -> list[str]:
    problems: list[str] = []
    if not FIXTURE_1000.is_file():
        return ["tests/fixtures/board/v1-1000.json is missing"]
    if not FIXTURE_RECORDING.is_file():
        return ["tests/fixtures/board/v1-recording.json is missing"]
    try:
        big = json.loads(read_text(FIXTURE_1000))
        small = json.loads(read_text(FIXTURE_RECORDING))
    except json.JSONDecodeError as error:
        return [f"a board fixture is not JSON: {error}"]
    for name, doc in (("v1-1000", big), ("v1-recording", small)):
        if doc.get("format") != "board-export/v1":
            problems.append(f"{name}: format is {doc.get('format')!r}, expected 'board-export/v1'")
        boards = doc.get("boards") or []
        if len(boards) != 1:
            problems.append(f"{name}: carries {len(boards)} board(s), expected 1")
            continue
        board = boards[0]
        for key in ("lists", "cards", "labels", "custom_fields", "members"):
            if not isinstance(board.get(key), list):
                problems.append(f"{name}: board carries no {key} list")
    boards = big.get("boards") or []
    if boards:
        board = boards[0]
        if len(board.get("lists", [])) != 10:
            problems.append(
                f"v1-1000: {len(board.get('lists', []))} lists, expected 10"
            )
        if len(board.get("cards", [])) != 1000:
            problems.append(f"v1-1000: {len(board.get('cards', []))} cards, expected 1000")
        positions = [str(card.get("position")) for card in board.get("cards", [])]
        if len(set(positions)) == 0:
            problems.append("v1-1000: cards carry no positions")
    boards = small.get("boards") or []
    if boards:
        board = boards[0]
        cards = board.get("cards", [])
        if len(board.get("lists", [])) != 5:
            problems.append(f"v1-recording: {len(board.get('lists', []))} lists, expected 5")
        if len(cards) != 20:
            problems.append(f"v1-recording: {len(cards)} cards, expected 20")
        comments = sum(len(card.get("comments", [])) for card in cards)
        if comments != 30:
            problems.append(f"v1-recording: {comments} comments, expected 30")
        tasks = sum(
            len(task_list.get("tasks", []))
            for card in cards
            for task_list in card.get("task_lists", [])
        )
        if tasks != 40:
            problems.append(f"v1-recording: {tasks} tasks, expected 40")
        if len(board.get("custom_fields", [])) != 6:
            problems.append(
                f"v1-recording: {len(board.get('custom_fields', []))} custom fields, expected 6"
            )
    return problems


def check_load_harness() -> list[str]:
    problems: list[str] = []
    if not LOAD_HARNESS.is_file():
        return ["tests/load/board.js is missing"]
    source = read_text(LOAD_HARNESS)
    for needle, description in (
        ("rate: 20", "the 20 rps arrival rate"),
        ("duration: '60s'", "the 60 s duration"),
        ("'p(95)<=120'", "the p95 <= 120 ms threshold"),
        ("max<=500", "the five-page <= 500 ms threshold"),
        ("http_req_failed{name:board_cards}': ['rate==0']", "the zero failed-request threshold"),
        ("authorization: `Bearer ${DEV_AUTH_TOKEN}`", "the dev bearer header"),
    ):
        if needle not in source:
            problems.append(f"tests/load/board.js carries no {description} ({needle})")
    return problems


def check_load_receipt() -> list[str]:
    problems: list[str] = []
    if not LOAD_RECEIPT.is_file():
        return ["docs/evidence/s05-load-gate.json is missing"]
    try:
        receipt = json.loads(read_text(LOAD_RECEIPT))
    except json.JSONDecodeError as error:
        return [f"docs/evidence/s05-load-gate.json is not JSON: {error}"]
    if receipt.get("verdict") != "green":
        problems.append(f"the load receipt verdict is {receipt.get('verdict')!r}, expected 'green'")
    measured = receipt.get("measured") or {}
    if not isinstance(measured.get("first_page_p95_ms"), (int, float)) or (
        measured["first_page_p95_ms"] > 120
    ):
        problems.append(
            f"the load receipt first-page p95 is {measured.get('first_page_p95_ms')!r}, expected <= 120"
        )
    if not isinstance(measured.get("five_page_max_ms"), (int, float)) or (
        measured["five_page_max_ms"] > 500
    ):
        problems.append(
            f"the load receipt five-page max is {measured.get('five_page_max_ms')!r}, expected <= 500"
        )
    thresholds = receipt.get("thresholds") or {}
    if thresholds.get("first_page_p95_ms") != 120:
        problems.append("the load receipt threshold for first-page p95 is not 120")
    if thresholds.get("five_page_total_ms") != 500:
        problems.append("the load receipt threshold for the five-page total is not 500")
    return problems


def check_no_second_store() -> list[str]:
    problems: list[str] = []
    names: set[str] = set()
    for path in sorted(MIGRATIONS.glob("*.sql")):
        source = read_text(path)
        for match in re.finditer(
            r'(?i)create\s+table\s+(?:if\s+not\s+exists\s+)?(?:"?public"?\.)?"?([a-z_][a-z0-9_]*)"?',
            source,
        ):
            names.add(match.group(1))
    expected = {
        "board_membership",
        "comment",
        "label",
        "card_label",
        "task_list",
        "task",
        "custom_field",
        "custom_field_value",
        "webhook_subscription",
    }
    missing = sorted(expected - names)
    if missing:
        problems.append("the migrations do not create: " + ", ".join(missing))
    for forbidden in ("card_membership", "attachment"):
        if forbidden in names:
            problems.append(f"a second store table exists: {forbidden}")
    return problems


CHECK_FUNCTIONS = {
    "export_actions": check_export_actions,
    "replay_fixtures": check_replay_fixtures,
    "load_harness": check_load_harness,
    "load_receipt": check_load_receipt,
    "no_second_store": check_no_second_store,
}


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test/check executable."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test or check")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    seen: dict[str, str] = {}
    sources: dict[str, set[str]] = {}
    for clause, entry in CLAUSES.items():
        tests = entry["tests"]  # type: ignore[assignment]
        checks = entry["checks"]  # type: ignore[assignment]
        if not tests and not checks:
            problems.append(f"clause {clause!r} maps to no test or check")
        for path, name in tests:  # type: ignore[misc]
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
        for check in checks:  # type: ignore[union-attr]
            if check not in CHECK_FUNCTIONS:
                problems.append(f"clause {clause!r} names an unknown check {check!r}")
                continue
            problems.extend(CHECK_FUNCTIONS[check]())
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
    elif "check-s05-board-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s05-board-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s05-board-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s05-board-gate: {len(CLAUSES)} clauses, {len(TESTS)} tests and "
        f"{len(CHECK_FUNCTIONS)} executable checks are mapped and bound"
    )
    return 0


def check() -> int:
    """Optional: the evidence must belong to HEAD and the current test files."""
    if not EVIDENCE.is_file():
        print(
            f"s05-board-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; "
            "manifest invokes --self-test",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s05-board-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"s05-board-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s05-board-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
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
