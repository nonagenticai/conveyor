"""One result schema, one exit map: a finding is 1, an unreadable subject is 2, pass is 0."""

from __future__ import annotations

import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path

from conveyor_ci.report import Finding, InstrumentError, Verdict, run


def _quiet(*args, **kwargs) -> int:
    """Run a check without its human report in the test output; the return code is the verdict."""
    with contextlib.redirect_stdout(io.StringIO()):
        return run(*args, **kwargs)


class ReportTest(unittest.TestCase):
    # @verify=ci-foundation.report.1
    def test_a_finding_is_reported_and_exits_one(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ci-report.json"
            code = _quiet(
                "demo",
                lambda: [Finding("demo.missing", "the demo input is missing", "demo.json", 1)],
                now="2026-12-13",
                report_path=path,
            )
            self.assertEqual(code, 1)
            record = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(record["verdict"], "findings")
        self.assertEqual(record["now"], "2026-12-13")
        self.assertEqual(record["findings"][0]["check"], "demo.missing")
        self.assertEqual(record["schema"], "conveyor.ci-report/1")

    # @verify=ci-foundation.report.2
    def test_an_unreadable_input_is_an_instrument_failure(self) -> None:
        def check():
            raise InstrumentError("the snapshot is missing")

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ci-report.json"
            code = _quiet("demo", check, report_path=path)
            record = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(code, 2)
        self.assertEqual(record["verdict"], "instrument")
        self.assertEqual(record["error"], "the snapshot is missing")

    def test_no_findings_is_a_pass(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ci-report.json"
            code = _quiet("demo", lambda: [], report_path=path)
            record = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(code, 0)
        self.assertEqual(record["verdict"], Verdict.PASS.value)
        self.assertEqual(record["findings"], [])

    # @verify=CISCRIPT.6
    def test_an_unwritable_report_path_is_an_instrument_failure(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            blocker = Path(tmp) / "file"
            blocker.write_text("not a directory", encoding="utf-8")
            path = blocker / "ci-report.json"
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                code = _quiet("demo", lambda: [], report_path=path)
        self.assertEqual(code, 2)
        self.assertIn("INSTRUMENT FAILURE", err.getvalue())
        self.assertIn("ci-report.json", err.getvalue())


if __name__ == "__main__":
    unittest.main()
