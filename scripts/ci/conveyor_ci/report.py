"""One result schema and one exit map for every CI check.

Exit 0 pass, 1 findings, 2 instrument failure. The distinction is evidential: a check that could
not read its subject has not found the subject clean, so it must never read as a pass. `--report`
writes `ci-report.json`; the aggregate job can then name every failing gate from one artifact
instead of one job log at a time.

A check is a callable returning `Finding` records or raising `InstrumentError`.
"""

from __future__ import annotations

import json
import os
import sys
import time
from collections.abc import Callable, Iterable
from dataclasses import asdict, dataclass, field
from enum import StrEnum
from pathlib import Path

__all__ = ["Finding", "InstrumentError", "Report", "Verdict", "run"]

SCHEMA = "conveyor.ci-report/1"


class Verdict(StrEnum):
    PASS = "pass"
    FINDINGS = "findings"
    INSTRUMENT = "instrument"


class InstrumentError(RuntimeError):
    """The check could not see its subject (missing or unreadable input, failed lookup)."""


@dataclass(frozen=True)
class Finding:
    check: str
    message: str
    path: str = ""
    line: int = 0


@dataclass
class Report:
    check: str
    verdict: Verdict
    findings: list[Finding] = field(default_factory=list)
    now: str = ""
    duration_ms: int = 0
    error: str = ""

    @property
    def exit_code(self) -> int:
        return {Verdict.PASS: 0, Verdict.FINDINGS: 1, Verdict.INSTRUMENT: 2}[self.verdict]

    def to_record(self) -> dict:
        return {
            "schema": SCHEMA,
            "check": self.check,
            "verdict": self.verdict.value,
            "now": self.now,
            "duration_ms": self.duration_ms,
            "error": self.error,
            "findings": [asdict(finding) for finding in self.findings],
        }

    def to_json(self) -> str:
        return json.dumps(self.to_record(), indent=2, sort_keys=True) + "\n"

    def write(self, path: str | os.PathLike | None) -> None:
        if not path:
            return
        target = Path(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(self.to_json(), encoding="utf-8")

    def render(self) -> str:
        """The human report: every finding on its own line, the error named as an error."""
        lines: list[str] = []
        if self.verdict is Verdict.INSTRUMENT:
            lines.append(f"{self.check}: INSTRUMENT FAILURE — {self.error or 'cannot read input'}")
        for finding in self.findings:
            where = ""
            if finding.path:
                where = f" ({finding.path}{':' + str(finding.line) if finding.line else ''})"
            lines.append(f"{self.check}: {finding.check}: {finding.message}{where}")
        if self.verdict is Verdict.PASS:
            lines.append(f"{self.check}: pass")
        return "\n".join(lines)


def run(
    check: str,
    fn: Callable[[], Iterable[Finding] | None],
    *,
    now: str = "",
    report_path: str | os.PathLike | None = None,
) -> int:
    """Run one check, render it, write the report when asked, and return the exit code."""
    started = time.monotonic()
    try:
        findings = list(fn() or [])
    except InstrumentError as exc:
        report = Report(
            check=check,
            verdict=Verdict.INSTRUMENT,
            now=now,
            duration_ms=int((time.monotonic() - started) * 1000),
            error=str(exc),
        )
    else:
        report = Report(
            check=check,
            verdict=Verdict.FINDINGS if findings else Verdict.PASS,
            findings=findings,
            now=now,
            duration_ms=int((time.monotonic() - started) * 1000),
        )
    print(report.render())
    try:
        report.write(report_path)
    except OSError as exc:
        print(
            f"{check}: INSTRUMENT FAILURE — cannot write report {report_path}: {exc}",
            file=sys.stderr,
        )
        return 2
    return report.exit_code
