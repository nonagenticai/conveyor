#!/usr/bin/env python3
"""Verify T20's five behavioural groups against the CI runs that measured them.

The groups' live commands compile Rust (`cargo nextest`); local compilation is withheld
(owner direction 2026-11-20), so the acceptance record's evidence route is the immutable
CI run that executed the same test targets. This verifier reads a pinned run's real log
and refuses anything but a measured green:

  * the run must be `completed` / `success` and its head sha must equal the pinned sha;
  * when the log carries per-test lines, every named target must have a PASS line and
    none may carry a FAIL line (a renamed test is a red group, never a silent green);
  * a run whose log carries only the workspace summary (the merge-queue gate prints
    fail-level statuses only) must show a fully passed summary and a test-plan route
    that names every package the group's tests live in.

A run that cannot be read at all is `NOT-RUN` (exit 3) with the exact reason — never a
pass. Usage:

    python3 -I scripts/ci/t20_ci_evidence.py <group> <run_id>@<head_sha> [...]
    python3 -I scripts/ci/t20_ci_evidence.py --self-test
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys

REPO = "nonagenticai/conveyor"

# The exact test targets acceptance/programme/T20.toml's five group rows name, grouped by
# the nextest binary the live runner selects (`-p <package> --test <target>`).
GROUPS: dict[str, list[tuple[str, str, list[str]]]] = {
    "chart-projections": [
        (
            "conveyor-actions",
            "positions",
            [
                "the_chain_and_the_chart_read_the_same_graph",
                "the_chart_carries_the_raci_overlay_of_its_scope",
            ],
        )
    ],
    "escalation": [
        (
            "conveyor-actions",
            "positions",
            [
                "escalation_lands_on_the_lowest_holder",
                "no_holder_in_the_chain_refuses",
                "a_lapsed_delegation_is_ignored_by_the_escalation",
                "a_vacant_seat_cannot_decide_on_the_escalation_path",
                "a_closed_ancestor_does_not_hold_the_class",
                "a_withhold_beats_a_delegation_at_escalation",
                "a_live_delegation_resolves_the_escalation",
            ],
        )
    ],
    "one-accountable": [
        (
            "conveyor-actions",
            "raci",
            [
                "a_second_accountable_is_refused",
                "one_holder_as_accountable_and_responsible_is_refused",
                "the_implementer_cannot_be_the_accountable",
            ],
        ),
        (
            "conveyor-store",
            "raci_graph",
            [
                "a_second_accountable_is_refused",
                "a_vacant_accountable_never_collides",
                "one_holder_cannot_be_both",
                "the_implementer_cannot_be_the_accountable",
            ],
        ),
        (
            "conveyor-actions",
            "development_project",
            ["the_implementer_cannot_decide_its_own_merge_gate"],
        ),
    ],
    "sole-holder": [
        (
            "conveyor-actions",
            "raci",
            [
                "a_one_human_tenant_completes_a_subject_with_two_seats",
                "one_seat_is_never_both_letters_in_a_one_human_tenant",
                "the_sole_member_may_account_for_the_project_they_implement",
            ],
        ),
        (
            "conveyor-actions",
            "approval_policies",
            ["the_sole_holder_waiver_round_trip"],
        ),
        (
            "conveyor-actions",
            "development_project",
            ["the_sole_holder_implementer_decides_its_own_merge_gate"],
        ),
        (
            "conveyor-api",
            "pm_self_approval",
            ["the_sole_holder_decides_its_own_charter_gate"],
        ),
    ],
    "benefit-accountable-seat": [
        (
            "conveyor-actions",
            "benefits_accountability",
            [
                "the_raci_accountable_wins",
                "the_programmes_accountable_serves_a_project_with_none",
                "the_chain_escalates_to_the_lowest_ancestor_holding_approve",
                "the_change_chain_seat_itself_answers_when_it_holds_approve",
                "a_one_human_tenant_resolves_and_never_refuses",
                "an_empty_chain_names_the_class_and_its_root",
                "a_resolved_vacant_accountable_seat_is_refused",
                "a_resolved_vacant_chain_seat_is_refused",
                "several_chain_roots_that_disagree_are_ambiguous",
                "several_roots_that_agree_resolve_once",
            ],
        ),
        (
            "conveyor-server",
            "organisation_loop",
            ["architecture_and_benefits_acceptance"],
        ),
    ],
}

PIN = re.compile(r"^(?P<run>[0-9]+)@(?P<sha>[0-9a-f]{40})$")
SUMMARY = re.compile(r"(\d+) tests run: (\d+) passed")
ROUTE = re.compile(r"route: nextest --workspace, filtered to (.+)$")


def parse_pins(values: list[str]) -> list[tuple[str, str]]:
    pins = []
    for value in values:
        match = PIN.match(value)
        if not match:
            raise SystemExit(
                "usage: %s <group> <run_id>@<40-hex head sha> [...]" % sys.argv[0]
            )
        pins.append((match.group("run"), match.group("sha")))
    if not pins:
        raise SystemExit("at least one run pin is required")
    return pins


def status_line(status: str, package: str, binary: str, name: str) -> re.Pattern[str]:
    """One nextest per-test line, for either the old per-file binary or the #1893 merged target.

    Before #1893 the test binary is `tests/<binary>.rs` (`conveyor-actions::positions name`); after
    it every crate has one `integration` binary and the test name carries the module prefix
    (`conveyor-actions::integration positions::name`).
    """
    return re.compile(
        status
        + r" \[\s*[0-9.]+s\]\s+\(\s*\d+/\d+\)\s+"
        + re.escape(package)
        + r"::(?:"
        + re.escape(binary)
        + r"|integration)\s+(?:"
        + re.escape(binary)
        + r"::)?"
        + re.escape(name)
        + r"\s*$",
        re.MULTILINE,
    )


def pass_line(package: str, binary: str, name: str) -> re.Pattern[str]:
    return status_line("PASS", package, binary, name)


def fail_line(package: str, binary: str, name: str) -> re.Pattern[str]:
    return status_line("FAIL", package, binary, name)


def named_targets(group: str) -> list[tuple[str, str, str]]:
    return [
        (package, binary, name)
        for package, binary, names in GROUPS[group]
        for name in names
    ]


def verify_run(run: dict, expected_sha: str) -> list[str]:
    problems = []
    if run.get("headSha") != expected_sha:
        problems.append(
            "run head sha %s != pinned %s" % (run.get("headSha"), expected_sha)
        )
    if run.get("status") != "completed" or run.get("conclusion") != "success":
        problems.append(
            "run is %s/%s, not completed/success"
            % (run.get("status"), run.get("conclusion"))
        )
    return problems


def verify_log(group: str, log: str) -> tuple[list[str], list[str], bool]:
    """Return (evidence lines, problems, per_test).

    per_test is True when the log carries per-test status lines for THIS group, False when
    the run printed only the workspace summary (the merge-queue gate prints fail-level
    statuses only, so an unrelated last test's PASS line must not select per-test mode).
    """
    evidence: list[str] = []
    problems: list[str] = []
    found_any = False
    missing: list[str] = []
    for package, binary, name in named_targets(group):
        failed = fail_line(package, binary, name).search(log)
        found = pass_line(package, binary, name).search(log)
        if failed:
            problems.append("FAIL line for %s::%s %s" % (package, binary, name))
            evidence.append(failed.group(0))
            found_any = True
        elif found:
            evidence.append(found.group(0))
            found_any = True
        else:
            missing.append("%s::%s %s" % (package, binary, name))
    if not found_any:
        return [], [], False
    for name in missing:
        problems.append("no PASS line for %s" % name)
    return evidence, problems, True


def verify_summary(group: str, log: str) -> tuple[list[str], list[str]]:
    problems: list[str] = []
    evidence: list[str] = []
    packages = sorted({package for package, _, _ in named_targets(group)})
    route = None
    for line in log.splitlines():
        match = ROUTE.search(line)
        if match:
            route = match  # the live plan is the last such line; self-test output precedes it
    if route is None:
        problems.append("no workspace test-plan route line in the log")
    else:
        named = set(route.group(1).replace("(", " ").replace(")", " ").split())
        missing = [package for package in packages if package not in named]
        if missing:
            problems.append("the test plan omits package(s): %s" % ", ".join(missing))
        evidence.append(route.group(0))
    summary = None
    for line in log.splitlines():
        match = SUMMARY.search(line)
        if match:
            summary = match
    if summary is None:
        problems.append("no `N tests run: M passed` summary line in the log")
    else:
        ran, passed = int(summary.group(1)), int(summary.group(2))
        if ran <= 0:
            problems.append("the summary reports %d tests run" % ran)
        elif passed != ran:
            problems.append("the summary reports %d of %d passed" % (passed, ran))
        evidence.append(summary.group(0).strip())
    return evidence, problems


def gh(*args: str, timeout: int = 180) -> subprocess.CompletedProcess[str]:
    gh_bin = shutil.which("gh")
    if gh_bin is None:
        raise SystemExit("gh is unavailable")
    return subprocess.run(
        [gh_bin, *args],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )


def read_run(run_id: str) -> dict:
    fields = "headSha,status,conclusion,event,workflowName,createdAt,jobs"
    completed = gh("run", "view", run_id, "--repo", REPO, "--json", fields)
    if completed.returncode != 0:
        raise RuntimeError(
            "gh run view %s failed: %s"
            % (run_id, (completed.stderr.strip() or "no output")[-300:])
        )
    try:
        return json.loads(completed.stdout)
    except json.JSONDecodeError as error:
        raise RuntimeError("run %s is not JSON: %s" % (run_id, error)) from error


def read_log(run_id: str) -> str:
    completed = gh("run", "view", run_id, "--repo", REPO, "--log")
    if completed.returncode != 0:
        raise RuntimeError(
            "gh run view %s --log failed: %s"
            % (run_id, (completed.stderr.strip() or "no output")[-300:])
        )
    if not completed.stdout.strip():
        raise RuntimeError("run %s has an empty log" % run_id)
    return completed.stdout


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) < 2:
        print(
            "usage: %s <group> <run_id>@<head_sha> [...]\n"
            "       %s --self-test" % (sys.argv[0], sys.argv[0]),
            file=sys.stderr,
        )
        return 2
    group = argv[0]
    if group not in GROUPS:
        print(
            "unknown group %r; expected one of: %s"
            % (group, ", ".join(sorted(GROUPS))),
            file=sys.stderr,
        )
        return 2
    pins = parse_pins(argv[1:])
    print("t20 evidence: group %s" % group)
    failures: list[str] = []
    verified: list[tuple[str, str]] = []
    for run_id, expected_sha in pins:
        try:
            run = read_run(run_id)
            log = read_log(run_id)
        except (RuntimeError, subprocess.TimeoutExpired) as error:
            print(
                "NOT-RUN: %s; the measured green cannot be read" % error,
                file=sys.stderr,
            )
            return 3
        print(
            "run %s %s %s head %s created %s conclusion %s"
            % (
                run_id,
                run.get("workflowName"),
                run.get("event"),
                run.get("headSha"),
                run.get("createdAt"),
                run.get("conclusion"),
            )
        )
        run_problems = verify_run(run, expected_sha)
        evidence, log_problems, per_test = verify_log(group, log)
        if per_test:
            print("  mode: per-test status lines")
        else:
            print("  mode: workspace summary (the run prints fail-level statuses only)")
            evidence, summary_problems = verify_summary(group, log)
            log_problems.extend(summary_problems)
        for line in evidence:
            print("  " + line)
        jobs = [
            "%s=%s" % (job.get("name"), job.get("databaseId"))
            for job in run.get("jobs") or []
            if job.get("conclusion") not in ("skipped", None)
        ]
        print("  jobs: " + ", ".join(jobs))
        for problem in run_problems + log_problems:
            failures.append("run %s: %s" % (run_id, problem))
        if not run_problems and not log_problems:
            verified.append((run_id, expected_sha))
    if failures:
        print("t20 evidence: FAILED", file=sys.stderr)
        for failure in failures:
            print("  " + failure, file=sys.stderr)
        return 1
    print(
        "t20 evidence: verified %d run(s), %d test(s)"
        % (len(verified), len(named_targets(group)))
    )
    return 0


def self_test() -> int:
    """Prove the refusal logic on fixtures; no network, no run id."""
    passed = 0
    failed = 0

    def check(name: str, condition: bool) -> None:
        nonlocal passed, failed
        if condition:
            passed += 1
        else:
            failed += 1
            print("self-test: FAIL %s" % name, file=sys.stderr)

    def shard(package: str, binary: str, name: str, status: str) -> str:
        return (
            "checks-shard (1)\tUNKNOWN STEP\t2026-12-11T22:19:18.0000000Z"
            "        %s [   1.481s] ( 136/2190) %s::%s %s\n"
            % (status, package, binary, name)
        )

    good = "".join(
        shard(package, binary, name, "PASS")
        for package, binary, name in named_targets("chart-projections")
    )
    evidence, problems, per_test = verify_log("chart-projections", good)
    check("a full PASS log verifies", per_test and not problems and len(evidence) == 2)

    bad = good + shard("conveyor-actions", "positions", "the_chain_and_the_chart_read_the_same_graph", "FAIL")
    _, problems, _ = verify_log("chart-projections", bad)
    check("a FAIL line is refused", any("FAIL line" in p for p in problems))

    missing = shard(
        "conveyor-actions", "positions", "the_chain_and_the_chart_read_the_same_graph", "PASS"
    )
    _, problems, _ = verify_log("chart-projections", missing)
    check(
        "a missing named test is refused",
        any("no PASS line" in p and "the_chart_carries" in p for p in problems),
    )

    run = {
        "headSha": "0" * 40,
        "status": "completed",
        "conclusion": "success",
    }
    check(
        "a wrong head sha is refused",
        bool(verify_run(run, "1" * 40)),
    )
    run_red = {"headSha": "1" * 40, "status": "completed", "conclusion": "failure"}
    check("a failed run is refused", bool(verify_run(run_red, "1" * 40)))

    summary = (
        "route: nextest --workspace, filtered to conveyor-actions conveyor-store "
        "conveyor-api conveyor-server (the queue gate's cache-compatible build)\n"
        "     Summary [2244.096s] 7523 tests run: 7523 passed (9 slow), 18 skipped\n"
    )
    evidence, problems = verify_summary("benefit-accountable-seat", summary)
    check(
        "a fully passed summary naming every package verifies",
        not problems and len(evidence) == 2,
    )
    _, problems = verify_summary(
        "benefit-accountable-seat",
        summary.replace("conveyor-server ", ""),
    )
    check(
        "a summary whose plan omits a package is refused",
        any("omits package" in p for p in problems),
    )
    _, problems = verify_summary(
        "chart-projections",
        "route: nextest --workspace, filtered to conveyor-actions\n"
        "     Summary [1.0s] 2 tests run: 1 passed, 1 failed\n",
    )
    check(
        "a summary with a failed test is refused",
        any("of 2 passed" in p for p in problems),
    )
    if failed:
        print("t20 evidence self-test: passed=%d failed=%d" % (passed, failed))
        return 1
    print("t20 evidence self-test: passed=%d failed=0" % passed)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
