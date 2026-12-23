#!/usr/bin/env python3
"""Runtime-balanced shard plan for the eight `checks-shard` legs (conveyor#3374).

Why this exists
---------------
The compile-once archive (#1893) is consumed by `--partition count:N/8`, which splits test
cases by count. Count and runtime are not the same distribution: measured run 51001718637
(2026-12-22) left `checks-shard (6)` at 20m32s while shards 1-5,7,8 finished in
9m19s-13m06s. This script assigns every test case from the archive's nextest list to the
least-loaded of eight shards using a checked-in runtime table (measured nextest JUnit
durations: `scripts/ci/shard_runtimes.json`), and emits each shard's nextest filter
expression so the workflow consumes the balanced partition instead of `count:N/8`.

The table carries per-binary averages (`binaries`: test count and total seconds) plus exact
overrides for tests whose measured duration is at least five seconds (`tests`). A test not in
the table gets its binary's average (or `default_seconds` when the binary is unknown). Tests
are assigned longest-first to the currently lightest shard (LPT); every shard must receive at
least one test.

Usage
-----
    # build a plan from a `cargo nextest list --archive-file ... --message-format json` file
    python3 scripts/ci/shard_plan.py --tests test-list.json \
        --weights scripts/ci/shard_runtimes.json --of 8 --out shard-plan.json

    # emit one shard's nextest `-E` filterset
    python3 scripts/ci/shard_plan.py --plan shard-plan.json --shard 3 \
        --filterset-out shard-filter.expr

    # plan from a fixture runtime table alone (the tests are the table's exact `tests` entries)
    python3 scripts/ci/shard_plan.py --weights fixture.json --of 8 --out plan.json

Exit codes: 0 ok; 1 an unusable assignment (empty shard, fewer tests than shards, bad plan);
2 unreadable input or bad arguments.
"""

from __future__ import annotations

import argparse
import heapq
import json
import statistics
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_WEIGHTS = Path("scripts/ci/shard_runtimes.json")


def _fail_usage(message: str) -> int:
    print(f"shard_plan: {message}", file=sys.stderr)
    return 2


def _read_json(path: str) -> Any:
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except OSError as exc:
        raise SystemExit(_fail_usage(f"cannot read {path}: {exc}")) from exc
    except json.JSONDecodeError as exc:
        raise SystemExit(_fail_usage(f"{path} is not valid JSON: {exc}")) from exc


def _case_included(case: Any) -> bool:
    """Whether nextest would run this test case in a normal `nextest run`."""
    if not isinstance(case, dict):
        return True
    match = case.get("filter-match")
    if isinstance(match, dict):
        return match.get("status") == "matches"
    if case.get("ignored") is True:
        return False
    return True


def tests_from_nextest_list(data: Any) -> list[tuple[str, str]]:
    """(binary_id, test_name) pairs from `nextest list --message-format json`."""
    if not isinstance(data, dict):
        raise ValueError("the nextest list JSON is not an object")
    suites = data.get("rust-suites", data.get("rust_suites"))
    if not isinstance(suites, dict):
        raise ValueError("the nextest list JSON carries no rust-suites map")
    out: set[tuple[str, str]] = set()
    for binary_id, suite in suites.items():
        if not isinstance(suite, dict):
            continue
        status = suite.get("status")
        if isinstance(status, str) and status != "listed":
            continue
        cases = suite.get("testcases", suite.get("test-cases", suite.get("tests", {})))
        if not isinstance(cases, dict):
            continue
        for test_name, case in cases.items():
            if _case_included(case):
                out.add((str(binary_id), str(test_name)))
    return sorted(out)


def load_runtime_table(data: Any) -> tuple[dict[str, dict[str, float]], dict[str, tuple[int, float]], float]:
    """(exact tests, binary stats, default_seconds) from the runtime table shape."""
    if not isinstance(data, dict):
        raise ValueError("the runtime table is not an object")
    exact: dict[str, dict[str, float]] = {}
    binaries: dict[str, tuple[int, float]] = {}
    default = 1.0

    def parse_exact(node: Any, label: str) -> None:
        if not isinstance(node, dict):
            raise ValueError(f"{label} is not an object")
        # Either nested {binary: {test: seconds}} or a top-level table of that shape.
        if node and all(isinstance(v, dict) for v in node.values()):
            for binary, tests in node.items():
                if not isinstance(tests, dict):
                    continue
                for test, seconds in tests.items():
                    try:
                        value = float(seconds)
                    except (TypeError, ValueError) as exc:
                        raise ValueError(f"{label}[{binary}][{test}] is not a number") from exc
                    if value <= 0:
                        raise ValueError(f"{label}[{binary}][{test}] must be positive")
                    exact.setdefault(str(binary), {})[str(test)] = value
            return
        # A flat {test: seconds} table is accepted only when it carries binary::test pairs;
        # the split binds at the first `::` when the binary itself has no `::`, otherwise at
        # the last `::` before the trailing test name is ambiguous and refused.
        for key, seconds in node.items():
            try:
                value = float(seconds)
            except (TypeError, ValueError) as exc:
                raise ValueError(f"{label}[{key}] is not a number") from exc
            text = str(key)
            if "::" not in text:
                raise ValueError(f"{label}[{key}] is not binary::test")
            binary, test = text.split("::", 1)
            exact.setdefault(binary, {})[test] = value

    if "default_seconds" in data:
        try:
            default = float(data["default_seconds"])
        except (TypeError, ValueError) as exc:
            raise ValueError("default_seconds is not a number") from exc
        if default <= 0:
            raise ValueError("default_seconds must be positive")

    raw_binaries = data.get("binaries") or {}
    if isinstance(raw_binaries, dict):
        for binary, stat in raw_binaries.items():
            if isinstance(stat, dict):
                try:
                    count = int(stat.get("tests", 0))
                    seconds = float(stat.get("seconds", 0))
                except (TypeError, ValueError):
                    continue
                if count > 0 and seconds >= 0:
                    binaries[str(binary)] = (count, seconds)
            elif isinstance(stat, (int, float)) and stat > 0:
                # A bare seconds value has no test count; use it as the per-test weight.
                binaries[str(binary)] = (1, float(stat))

    if "tests" in data:
        parse_exact(data["tests"], "tests")
    elif "binaries" in data or "default_seconds" in data or "schema" in data:
        pass
    else:
        parse_exact(data, "weights")

    return exact, binaries, default


def _weight(
    binary: str,
    test: str,
    exact: dict[str, dict[str, float]],
    binaries: dict[str, tuple[int, float]],
    default: float,
) -> float:
    override = exact.get(binary, {}).get(test)
    if override is not None:
        return override
    stats = binaries.get(binary)
    if stats is not None:
        count, seconds = stats
        if count > 0:
            return max(1.0, seconds / count)
    return default


def assign_shards(
    tests: list[tuple[str, str]],
    exact: dict[str, dict[str, float]],
    binaries: dict[str, tuple[int, float]],
    default: float,
    of: int,
) -> tuple[list[list[tuple[str, str]]], dict[tuple[str, str], float]]:
    """LPT assignment of (binary, test) pairs to `of` shards, 1-based shards."""
    unique = sorted(set(tests))
    if of < 1:
        raise ValueError("shard count must be positive")
    if len(unique) < of:
        raise ValueError(f"{len(unique)} test(s) cannot fill {of} non-empty shards")
    weights = {
        (binary, test): _weight(binary, test, exact, binaries, default)
        for binary, test in unique
    }
    ordered = sorted(
        unique,
        key=lambda item: (-weights[item], item[0], item[1]),
    )
    heap: list[tuple[float, int]] = [(0.0, index) for index in range(1, of + 1)]
    heapq.heapify(heap)
    shards: list[list[tuple[str, str]]] = [[] for _ in range(of)]
    for item in ordered:
        load, shard = heapq.heappop(heap)
        shards[shard - 1].append(item)
        heapq.heappush(heap, (load + weights[item], shard))
    for shard, items in enumerate(shards, start=1):
        if not items:
            raise ValueError(f"shard {shard} would be empty")
        items.sort()
    return shards, weights


def plan_payload(
    shards: list[list[tuple[str, str]]],
    weights: dict[tuple[str, str], float],
    source: str = "",
) -> dict[str, Any]:
    rows = []
    loads = []
    for index, items in enumerate(shards, start=1):
        load = sum(weights[item] for item in items)
        loads.append(load)
        rows.append(
            {
                "shard": index,
                "test_count": len(items),
                "weight_s": round(load, 3),
                "tests": [
                    {"binary_id": binary, "test": test}
                    for binary, test in items
                ],
            }
        )
    median = statistics.median(loads) if loads else 0.0
    slowest_shard = max(range(len(loads)), key=lambda i: loads[i]) + 1 if loads else 0
    slowest = max(loads) if loads else 0.0
    return {
        "schema": "conveyor.shard-plan/1",
        "of": len(shards),
        "source": source,
        "shards": rows,
        "summary": {
            "total_tests": sum(len(items) for items in shards),
            "slowest_shard": slowest_shard,
            "slowest_s": round(slowest, 3),
            "median_s": round(median, 3),
            "tail_s": round(slowest - median, 3),
        },
    }


def _escape_matcher(value: str) -> str:
    """Escape a literal for a nextest filterset equality matcher."""
    out: list[str] = []
    for char in value:
        if char == "\\":
            out.append("\\\\")
        elif char == "/":
            out.append("\\/")
        elif char == ",":
            out.append("\\,")
        elif char == ")":
            out.append("\\)")
        elif char == "\n":
            out.append("\\n")
        elif char == "\r":
            out.append("\\r")
        elif char == "\t":
            out.append("\\t")
        else:
            out.append(char)
    return "".join(out)


def filterset_for_shard(plan: dict[str, Any], shard: int) -> str:
    shards = plan.get("shards")
    if not isinstance(shards, list):
        raise ValueError("the plan carries no shards list")
    of = plan.get("of")
    if not isinstance(of, int) or shard < 1 or shard > of:
        raise ValueError(f"shard {shard} is outside the plan's 1..{of}")
    row = next(
        (entry for entry in shards if isinstance(entry, dict) and entry.get("shard") == shard),
        None,
    )
    if row is None:
        raise ValueError(f"the plan has no shard {shard}")
    tests = row.get("tests")
    if not isinstance(tests, list) or not tests:
        raise ValueError(f"shard {shard} carries no tests")
    grouped: dict[str, list[str]] = {}
    for item in tests:
        if not isinstance(item, dict):
            raise ValueError(f"shard {shard} carries a malformed test entry")
        binary = str(item.get("binary_id") or "")
        test = str(item.get("test") or "")
        if not binary or not test:
            raise ValueError(f"shard {shard} carries an empty binary_id or test")
        grouped.setdefault(binary, []).append(test)
    clauses: list[str] = []
    for binary in sorted(grouped):
        names = sorted(set(grouped[binary]))
        terms = " | ".join(f"test(={_escape_matcher(name)})" for name in names)
        binary_term = f"binary_id(={_escape_matcher(binary)})"
        if len(names) == 1:
            clauses.append(f"({binary_term} & {terms})")
        else:
            clauses.append(f"({binary_term} & ({terms}))")
    return " | ".join(clauses)


def print_summary(plan: dict[str, Any]) -> None:
    for row in plan["shards"]:
        print(
            f"shard={row['shard']} tests={row['test_count']} "
            f"weight_s={row['weight_s']:.2f}"
        )
    summary = plan["summary"]
    print(f"total_tests={summary['total_tests']}")
    print(f"slowest_shard={summary['slowest_shard']}")
    print(f"slowest_s={summary['slowest_s']:.2f}")
    print(f"median_s={summary['median_s']:.2f}")
    print(f"tail_s={summary['tail_s']:.2f}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="runtime-balanced checks-shard plan")
    parser.add_argument("--tests", help="a nextest list --message-format json file")
    parser.add_argument(
        "--weights",
        default=str(DEFAULT_WEIGHTS),
        help=f"the runtime table (default {DEFAULT_WEIGHTS})",
    )
    parser.add_argument("--of", type=int, default=8, help="the number of shards (default 8)")
    parser.add_argument("--out", help="write the plan JSON here")
    parser.add_argument("--plan", help="an existing plan JSON (filterset mode)")
    parser.add_argument("--shard", type=int, help="the 1-based shard for filterset output")
    parser.add_argument(
        "--filterset-out",
        help="write the shard's nextest -E filterset here (default stdout)",
    )
    parser.add_argument(
        "--plan-out",
        help="alias for --out",
    )
    args = parser.parse_args(argv)

    if args.plan:
        if args.shard is None:
            return _fail_usage("--plan requires --shard")
        plan = _read_json(args.plan)
        if not isinstance(plan, dict):
            return _fail_usage(f"{args.plan} is not a plan object")
        try:
            expression = filterset_for_shard(plan, args.shard)
        except ValueError as exc:
            print(f"shard_plan: {exc}", file=sys.stderr)
            return 1
        if args.filterset_out:
            try:
                Path(args.filterset_out).write_text(expression + "\n", encoding="utf-8")
            except OSError as exc:
                return _fail_usage(f"cannot write {args.filterset_out}: {exc}")
        else:
            print(expression)
        return 0

    weights_path = Path(args.weights)
    if not weights_path.is_absolute() and not weights_path.exists():
        candidate = REPO_ROOT / weights_path
        if candidate.exists():
            weights_path = candidate
    weights_data = _read_json(str(weights_path))
    try:
        exact, binaries, default = load_runtime_table(weights_data)
    except ValueError as exc:
        return _fail_usage(f"{weights_path}: {exc}")

    if args.tests:
        tests_data = _read_json(args.tests)
        try:
            tests = tests_from_nextest_list(tests_data)
        except ValueError as exc:
            return _fail_usage(f"{args.tests}: {exc}")
        source = f"{args.tests} + {weights_path}"
    else:
        tests = sorted(
            (binary, test)
            for binary, table in exact.items()
            for test in table
        )
        if not tests:
            return _fail_usage(f"{weights_path} carries no exact tests and --tests was not given")
        source = str(weights_path)

    try:
        shards, weights = assign_shards(tests, exact, binaries, default, args.of)
    except ValueError as exc:
        print(f"shard_plan: {exc}", file=sys.stderr)
        return 1

    plan = plan_payload(shards, weights, source=source)
    out = args.out or args.plan_out
    if out:
        try:
            Path(out).write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")
        except OSError as exc:
            return _fail_usage(f"cannot write {out}: {exc}")

    if args.shard is not None:
        try:
            expression = filterset_for_shard(plan, args.shard)
        except ValueError as exc:
            print(f"shard_plan: {exc}", file=sys.stderr)
            return 1
        if args.filterset_out:
            try:
                Path(args.filterset_out).write_text(expression + "\n", encoding="utf-8")
            except OSError as exc:
                return _fail_usage(f"cannot write {args.filterset_out}: {exc}")
        else:
            print(expression)
        return 0

    if not out:
        print_summary(plan)
    return 0


if __name__ == "__main__":
    sys.exit(main())
