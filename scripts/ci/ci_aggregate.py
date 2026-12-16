#!/usr/bin/env python3
"""Aggregate the per-gate `ci-report.json` records into one verdict for `checks`.

Each CI gate writes a `conveyor.ci-report/1` record (see `scripts/ci/conveyor_ci/report.py`):
`{"schema", "check", "verdict", "findings", "error", ...}` where `verdict` is `pass`,
`findings` or `instrument`. This reader names every failing gate from those records instead of
one job log at a time, and it fails the aggregate (exit 2) when a *declared* gate left no report
or a report cannot be read — a gate that did not report has not passed.

Exit map (identical to the report module): 0 pass, 1 findings, 2 instrument failure.

This reader deliberately does not import `conveyor_ci`: it depends only on the published JSON
schema, so it can run before the package's producers are wired and cannot itself crash on an
import. The schema string below must match `conveyor_ci.report.SCHEMA`.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

SCHEMA = "conveyor.ci-report/1"
_VERDICTS = {"pass", "findings", "instrument"}


def _read_report(path: Path) -> dict:
    """Return a validated report record, or raise ValueError naming the defect."""
    try:
        record = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"{path}: unreadable ({error})") from error
    if not isinstance(record, dict):
        raise ValueError(f"{path}: not a JSON object")
    if record.get("schema") != SCHEMA:
        raise ValueError(f"{path}: schema {record.get('schema')!r}, expected {SCHEMA!r}")
    verdict = record.get("verdict")
    if verdict not in _VERDICTS:
        raise ValueError(f"{path}: verdict {verdict!r} not in {sorted(_VERDICTS)}")
    if verdict == "findings":
        findings = record.get("findings")
        if not isinstance(findings, list) or not findings:
            raise ValueError(
                f"{path}: verdict findings requires a non-empty findings array"
            )
        for index, finding in enumerate(findings):
            if not isinstance(finding, dict):
                raise ValueError(f"{path}: findings[{index}] is not a JSON object")
    return record


def aggregate(report_paths: list[Path], declared: list[str]) -> int:
    """Print every finding and instrument failure; return the aggregate exit code."""
    instrument: list[str] = []
    findings: list[tuple[str, dict]] = []
    seen_checks: set[str] = set()

    for path in report_paths:
        try:
            record = _read_report(path)
        except ValueError as error:
            # An unreadable report is an instrument failure, named by its file, never a pass.
            instrument.append(str(error))
            continue
        check = str(record.get("check", ""))
        seen_checks.add(check)
        verdict = record["verdict"]
        if verdict == "instrument":
            instrument.append(f"{check}: INSTRUMENT FAILURE — {record.get('error') or 'cannot read input'}")
        elif verdict == "findings":
            for finding in record.get("findings") or []:
                findings.append((check, finding))

    # A declared gate with no report at all is an instrument failure naming that gate.
    for name in declared:
        if name not in seen_checks:
            instrument.append(f"{name}: INSTRUMENT FAILURE — no ci-report.json was uploaded")

    for check, finding in findings:
        where = ""
        if finding.get("path"):
            line = finding.get("line")
            where = f" ({finding['path']}{':' + str(line) if line else ''})"
        named = finding.get("check") or check
        print(f"{check}: {named}: {finding.get('message', '')}{where}")
    for line in instrument:
        print(line)

    if instrument:
        print(f"aggregate: instrument failure on {len(instrument)} gate(s)")
        return 2
    if findings:
        print(f"aggregate: {len(findings)} finding(s) across {len(seen_checks)} gate(s)")
        return 1
    print(f"aggregate: all {len(declared) or len(seen_checks)} gate(s) pass")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="one verdict over the per-gate ci-report.json records")
    parser.add_argument("--report", action="append", default=[], metavar="PATH", help="a ci-report.json (repeatable)")
    parser.add_argument("--declared", default="", help="comma-separated gate names that must report")
    args = parser.parse_args(argv)
    declared = [name.strip() for name in args.declared.split(",") if name.strip()]
    return aggregate([Path(p) for p in args.report], declared)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
