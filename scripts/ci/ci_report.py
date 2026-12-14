#!/usr/bin/env python3
"""Write one `conveyor.ci-report/1` record for a job that runs several gate steps.

The `policy` job carries nine gates as steps in one job. This reporter turns their step outcomes
into a single record so the `checks` aggregate can name every failing gate from one artifact
instead of one job log at a time.

It must never add a second failure: the failing step already reddened the job, so this reporter
exits 0 whenever it could write the report. Exit 2 only when the report could not be written
(a bad import or an unwritable path) — an instrument failure is never a pass.
"""

from __future__ import annotations

import argparse
import sys

try:
    from conveyor_ci.report import Finding, Report, Verdict
except (ImportError, ModuleNotFoundError) as exc:  # pragma: no cover - environment failure
    print(f"ci_report: cannot import conveyor_ci.report: {exc}", file=sys.stderr)
    raise SystemExit(2) from exc


# A step that failed names a finding. success/skipped/cancelled are clean. Any other outcome — an
# unknown value or a missing one — is not evidence of success, so it names a finding too.
CLEAN_OUTCOMES = {"success", "skipped", "cancelled"}


def parse_step(raw: str) -> tuple[str, str]:
    step_id, _, outcome = raw.partition("=")
    return step_id.strip(), outcome.strip()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", required=True, help="the check (job) name, e.g. policy")
    parser.add_argument("--report", required=True, help="where to write ci-report.json")
    parser.add_argument(
        "--step",
        action="append",
        default=[],
        metavar="ID=OUTCOME",
        help="a step id and its github outcome; repeat once per gate",
    )
    args = parser.parse_args(argv)

    findings: list[Finding] = []
    for raw in args.step:
        step_id, outcome = parse_step(raw)
        if outcome not in CLEAN_OUTCOMES:
            findings.append(Finding(check=step_id, message=f"step '{step_id}' failed"))

    report = Report(
        check=args.check,
        verdict=Verdict.FINDINGS if findings else Verdict.PASS,
        findings=findings,
    )
    try:
        report.write(args.report)
    except OSError as exc:
        print(f"ci_report: cannot write {args.report}: {exc}", file=sys.stderr)
        return 2

    for finding in findings:
        print(f"{report.check}: {finding.check}: {finding.message}")
    if not findings:
        print(f"{report.check}: pass")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
