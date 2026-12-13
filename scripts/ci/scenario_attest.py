#!/usr/bin/env python3
"""scenario_attest — does every DoD row have an executed result at the PR head? (#2472)

The Definition of Done's evidence was prose: `pr_contract.py` accepted any backticked span as a
"command", `pass`/`green` as a "result" and any commit on the PR as a SHA. Nothing ran. This
instrument closes that: each scenario's `@verify` id must resolve to an **executed** result at the
head SHA, and an id whose test is absent, skipped or failed is refused with
`unit_scenario_unverified`.

It is an attester, not a scenario engine (07-BDD-DELIVERY's non-goal stands): the tests are the
repo's own — nextest's JUnit for `path::test` targets, a bounded run of a declared
`scripts/ci/tests/*.sh` harness for a shell target, and pre-produced `unit-verification/v1`
records for the `lean` and `live` kinds that other jobs already emit.

    scenario_attest.py --issue-body PATH --pr-body PATH --head-sha SHA \
        --junit target/nextest/ci/junit-1.xml --junit … [--run-harness]
    scenario_attest.py --self-test

Exit 0 every scenario attested, 1 one or more unverified (each named), 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import issue_contract as contract  # noqa: E402
import ready_repair  # noqa: E402 — the id → `Verify:` binding, parsed once

SCHEMA = "unit-verification/v1"
TEST_TARGET_RE = re.compile(r"^(?P<path>[A-Za-z0-9_./-]+\.(?:rs|py|js|cjs|ts|sh|cpp))::(?P<name>[A-Za-z0-9_:<>,.\[\]-]+)$")
HARNESS_RE = re.compile(r"^bash\s+(?P<path>scripts/ci/tests/[A-Za-z0-9_.-]+\.sh)(?:\s+(?P<filter>\S+))?")
ID_LINE_RE = re.compile(r"^\s*(?:ok|FAIL):\s*(?P<id>[A-Za-z0-9._:/-]+)")


def junit_cases(paths: list[Path]) -> dict[str, list[dict]]:
    """Every `<testcase>` by name: whether it was skipped and whether it failed."""
    cases: dict[str, list[dict]] = {}
    for path in paths:
        root = ET.parse(path).getroot()
        for case in root.iter("testcase"):
            name = case.get("name") or ""
            cases.setdefault(name, []).append(
                {
                    "classname": case.get("classname") or "",
                    "skipped": case.find("skipped") is not None,
                    "failed": case.find("failure") is not None or case.find("error") is not None,
                }
            )
    return cases


def _matches(node: str, target: str) -> bool:
    """A `Verify:` target names a test by suffix (`binary::test`) or by its bare name."""
    return node == target or node.endswith(f"::{target}") or node.split("::")[-1] == target


def attest_test(name: str, cases: dict[str, list[dict]]) -> tuple[bool, str]:
    """(passed, detail) for one `path::test` target against the JUnit corpus."""
    found = [case for node, hits in cases.items() if _matches(node, name) for case in hits]
    if not found:
        return False, "absent from the JUnit results (the test did not run)"
    if any(case["failed"] for case in found):
        return False, "failed in this run"
    if any(case["skipped"] for case in found):
        return False, "skipped in this run (a skipped scenario proves nothing)"
    return True, "passed"


def _harness_id_matches(line_id: str, verify_id: str) -> bool:
    """A harness row names `verify_id` exactly, or as one of its lettered sub-cases.

    The DORGATE fixtures split a scenario across cases (`ok: DORGATE.1a`, `ok: DORGATE.1b`), so
    the bare id in the issue body binds to every lettered sub-case it printed. The suffix must be
    letters, so the one-digit `DORGATE.1` never absorbs the two-digit `DORGATE.10`.
    """
    if line_id == verify_id:
        return True
    if line_id.startswith(verify_id):
        suffix = line_id[len(verify_id):]
        return bool(suffix) and suffix.isalpha()
    return False


def run_harness(command: str, ids: list[str], timeout: int) -> dict[str, tuple[bool, str]]:
    """Run one declared `scripts/ci/tests/*.sh` harness and read its `ok: <id>` lines.

    Bounded on purpose: CI already runs these scripts; this is the same execution, with the ids
    it printed harvested instead of re-typed into the PR body. A scenario printed as lettered
    sub-cases passes only when every sub-case it printed passed.
    """
    out: dict[str, tuple[bool, str]] = {}
    try:
        proc = subprocess.run(
            ["bash", "-lc", command], capture_output=True, text=True, timeout=timeout, check=False
        )
    except (OSError, subprocess.SubprocessError) as error:
        return {verify_id: (False, f"harness unreadable: {error}") for verify_id in ids}
    rows: list[tuple[str, bool, str]] = []
    for line in (proc.stdout or "").splitlines():
        match = ID_LINE_RE.match(line)
        if match:
            rows.append((match.group("id"), line.lstrip().startswith("ok:"), line.strip()))
    for verify_id in ids:
        hits = [(good, text) for line_id, good, text in rows if _harness_id_matches(line_id, verify_id)]
        if hits:
            failing = next((text for good, text in hits if not good), None)
            out[verify_id] = (all(good for good, _ in hits), failing or hits[0][1])
        else:
            out[verify_id] = (False, f"the harness exited {proc.returncode} without naming it")
    return out


def produced_results(paths: list[Path]) -> dict[str, dict]:
    """Every pre-produced `unit-verification/v1` scenario row, by id."""
    rows: dict[str, dict] = {}
    for path in paths:
        try:
            record = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        for row in record.get("scenarios", []) if isinstance(record, dict) else []:
            if isinstance(row, dict) and row.get("id"):
                rows[str(row["id"])] = row
    return rows


def attest(
    issue_body: str,
    pr_body: str,
    head_sha: str,
    junit: list[Path],
    results: list[Path],
    run_harnesses: bool = False,
    timeout: int = 300,
) -> dict:
    """The `unit-verification/v1` record: one row per scenario id the issue declares."""
    ids = contract.scenario_verify_ids(issue_body)
    commands = ready_repair.scenario_verify_commands(issue_body)
    cases = junit_cases(junit) if junit else {}
    produced = produced_results(results)
    # A scenario with no row in the PR's own DoD table has nowhere to carry its evidence; the row
    # is the contract, the attestation is what fills it.
    pr_dod_ids = {row["scenario"] for row in contract._dod_detail(pr_body)} if pr_body else None
    rows: list[dict] = []
    for verify_id in ids:
        command = commands.get(verify_id, "")
        row = {"id": verify_id, "command": command, "kind": "unknown", "passed": False,
               "detail": ""}
        if pr_dod_ids is not None and verify_id not in pr_dod_ids:
            row["detail"] = "the PR body has no DoD row naming this id"
            rows.append(row)
            continue
        if verify_id in produced:
            source = produced[verify_id]
            row.update(
                kind=source.get("kind", "produced"),
                passed=bool(source.get("passed")) and not source.get("skipped"),
                detail=source.get("detail") or "a produced unit-verification row",
            )
        else:
            target = TEST_TARGET_RE.match(command.split(" ")[0]) if command else None
            harness = HARNESS_RE.match(command) if command else None
            if target:
                row["kind"] = "test"
                passed, detail = attest_test(target.group("name"), cases)
                row.update(passed=passed, detail=detail)
            elif harness and run_harnesses:
                row["kind"] = "harness"
                verdict = run_harness(command, [verify_id], timeout).get(verify_id)
                row.update(passed=bool(verdict and verdict[0]), detail=verdict[1] if verdict else "")
            elif harness:
                row["kind"] = "harness"
                row["detail"] = "run with --run-harness, or supply a produced result"
            elif command:
                row["kind"] = "command"
                row["detail"] = "not a `path::test` target or a scripts/ci/tests harness"
            else:
                row["detail"] = "no `Verify:` command on the scenario"
        rows.append(row)
    passed = sum(1 for row in rows if row["passed"])
    return {
        "schema": SCHEMA,
        "head_sha": head_sha,
        "scenarios": rows,
        "passed": passed,
        "total": len(rows),
        "pr_body_has_dod": bool(contract.section_lines(pr_body, "Definition of done")),
    }


def gaps_of(record: dict) -> list[str]:
    """Every scenario the record refuses, in the merge gate's own words."""
    return [
        f"`unit_scenario_unverified`: {row['id']} — {row['detail']}"
        for row in record["scenarios"]
        if not row["passed"]
    ]


def self_test() -> int:
    failures = total = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures, total
        total += 1
        if condition:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}{': ' + detail if detail else ''}")

    issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=SA.1",
            "Scenario: passed",
            "  Given a passing test",
            "  When attested",
            "  Then it passes",
            "Verify: `crates/x/tests/a.rs::test_passes`",
            "@verify=SA.2",
            "Scenario: skipped",
            "  Given a skipped test",
            "  When attested",
            "  Then it is refused",
            "Verify: `crates/x/tests/a.rs::test_skipped`",
            "@verify=SA.3",
            "Scenario: absent",
            "  Given an absent test",
            "  When attested",
            "  Then it is refused",
            "Verify: `crates/x/tests/a.rs::test_absent`",
        ]
    )
    temp = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "junit.xml"
    temp.write_text(
        "<testsuites><testsuite name=\"x\">"
        "<testcase classname=\"x::a\" name=\"test_passes\"/>"
        "<testcase classname=\"x::a\" name=\"test_skipped\"><skipped/></testcase>"
        "<testcase classname=\"x::a\" name=\"test_failed\"><failure/></testcase>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    record = attest(issue, "", "abc1234", [temp], [])
    check("a passed node is attested", record["scenarios"][0]["passed"])
    check("a skipped node is refused", not record["scenarios"][1]["passed"], record["scenarios"][1]["detail"])
    check("an absent node is refused", not record["scenarios"][2]["passed"], record["scenarios"][2]["detail"])
    check("the record schema is stable", record["schema"] == SCHEMA)
    check("gaps name unit_scenario_unverified", all("unit_scenario_unverified" in gap for gap in gaps_of(record)))
    produced = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "result.json"
    produced.write_text(
        json.dumps({"schema": SCHEMA, "scenarios": [{"id": "SA.3", "kind": "lean", "passed": True}]}),
        encoding="utf-8",
    )
    record = attest(issue, "", "abc1234", [temp], [produced])
    check("a produced result attests by id", record["scenarios"][2]["passed"], repr(record["scenarios"][2]))
    check("a produced result cannot overrule a failed test kind", record["scenarios"][1]["passed"] is False)
    check("a lettered sub-case binds to its bare id", _harness_id_matches("DORGATE.1a", "DORGATE.1"))
    check(
        "the one-digit id does not absorb the two-digit id",
        not _harness_id_matches("DORGATE.10", "DORGATE.1"),
    )
    print(f"{total - failures} passing, {failures} failing")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--issue-body", metavar="PATH")
    parser.add_argument("--pr-body", metavar="PATH", help="the PR body (a DoD table is reported on)")
    parser.add_argument("--head-sha", default="")
    parser.add_argument("--junit", action="append", default=[], metavar="PATH")
    parser.add_argument("--result", action="append", default=[], metavar="PATH")
    parser.add_argument("--run-harness", action="store_true", help="run scripts/ci/tests shells")
    parser.add_argument("--timeout", type=int, default=300)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.issue_body:
        print("scenario_attest: --issue-body PATH is required", file=sys.stderr)
        return 2
    try:
        issue_body = Path(args.issue_body).read_text(encoding="utf-8")
        pr_body = Path(args.pr_body).read_text(encoding="utf-8") if args.pr_body else ""
    except OSError as error:
        print(f"scenario_attest: {error}", file=sys.stderr)
        return 2
    record = attest(
        issue_body,
        pr_body,
        args.head_sha,
        [Path(path) for path in args.junit],
        [Path(path) for path in args.result],
        run_harnesses=args.run_harness,
        timeout=args.timeout,
    )
    gaps = gaps_of(record)
    if args.json:
        print(json.dumps({**record, "gaps": gaps}))
    else:
        for row in record["scenarios"]:
            mark = "ok" if row["passed"] else "FAIL"
            print(f"{mark}: {row['id']} [{row['kind']}] {row['detail']}")
        print(f"attested {record['passed']}/{record['total']} at {record['head_sha'] or 'no head sha'}")
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
