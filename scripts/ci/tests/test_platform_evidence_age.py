#!/usr/bin/env python3
"""The age of a platform measurement is reported and does not stop a change.

    python3 -I scripts/ci/tests/test_platform_evidence_age.py
"""
from __future__ import annotations

import contextlib
import copy
import datetime as dt
import io
import json
import os
import runpy
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LEDGER = json.loads((ROOT / "docs/evidence/platform-perf.json").read_text())
MEASURED = dt.date(2027, 1, 1)


def ledger(no_timers: object = MEASURED.isoformat()) -> dict:
    """The committed ledger with every row measured on MEASURED, except the no-timers date."""
    doc = copy.deepcopy(LEDGER)
    evidence = doc["evidence"]
    for row in (*evidence["cache"]["runs"], evidence["database"]["service"],
                evidence["concurrency"]["nextest"], evidence["concurrency"]["classifier"]["verdict"]):
        row["date"] = MEASURED.isoformat()
    evidence["gate_text"]["no_timers"]["date"] = no_timers
    return doc


class Age(unittest.TestCase):
    def run_check(self, doc: dict, days: int, issues: list | None = None) -> tuple[int, str, list[str]]:
        """Run the check `days` after MEASURED; `issues` stands for what GitHub lists."""
        scope = runpy.run_path(str(ROOT / "scripts/ci/perf-budgets.py"))["main"].__globals__
        calls: list[tuple[str, ...]] = []

        def gh(*args: str) -> str:
            calls.append(args)
            return json.dumps(issues) if args[:2] == ("issue", "list") else ""

        scope.update(today_utc=lambda: MEASURED + dt.timedelta(days=days), gh=gh)
        out = io.StringIO()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ledger.json"
            path.write_text(json.dumps(doc))
            args = ["--check", "--evidence", str(path)]
            if issues is not None:
                args += ["--age-issue", "example/repo", "--apply"]
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
                code = scope["main"](args)
        return code, out.getvalue(), [c[1] for c in calls if c[0] == "issue" and c[1] != "list"]

    def test_old_row_is_reported_and_passes(self) -> None:
        """@verify=PLATAGE.1.1"""
        for days, rows in ((30, 0), (31, 6)):
            code, out, _ = self.run_check(ledger(), days)
            self.assertEqual((code, out.count("TOO OLD")), (0, rows), out)

    def test_missing_or_impossible_value_still_fails(self) -> None:
        """@verify=PLATAGE.1.2"""
        for bad in (None, "", "soon", "2027-13-01", "2027-06-01"):
            code, out, _ = self.run_check(ledger(bad), 1)
            self.assertEqual(code, 1, f"{bad!r}: {out}")
            self.assertIn("gate_text no_timers", out)
        doc = ledger()
        del doc["evidence"]["database"]["service"]["run_id"]
        self.assertEqual(self.run_check(doc, 1)[0], 1)

    def test_one_issue_is_opened_and_kept(self) -> None:
        """@verify=PLATAGE.1.3"""
        for listed, writes in (([], ["create"]),
                               ([{"number": 7, "state": "OPEN", "body": "x"}], ["edit"]),
                               ([{"number": 9, "state": "OPEN", "body": "x"},
                                 {"number": 7, "state": "OPEN", "body": "y"}], ["edit"]),
                               ([{"number": 7, "state": "CLOSED", "body": "x"}], ["edit", "reopen"])):
            self.assertEqual(self.run_check(ledger(), 31, listed)[2], writes)

    def test_issue_closes_when_every_row_is_recent(self) -> None:
        """@verify=PLATAGE.1.4"""
        self.assertEqual(self.run_check(ledger(), 1, [{"number": 7, "state": "OPEN", "body": "x"}])[2], ["close"])
        self.assertEqual(self.run_check(ledger(), 1, [])[2], [])

    def test_age_issue_reports_honestly_when_it_cannot_read(self) -> None:
        """@verify=PLATAGE.1.5"""
        scope = runpy.run_path(str(ROOT / "scripts/ci/perf-budgets.py"))["main"].__globals__
        calls: list[tuple[str, ...]] = []

        def gh(*args: str) -> str:
            calls.append(args)
            return json.dumps([])

        scope.update(today_utc=lambda: MEASURED + dt.timedelta(days=31), gh=gh)
        out = io.StringIO()
        with tempfile.TemporaryDirectory() as tmp:
            missing = Path(tmp) / "missing.json"
            broken = Path(tmp) / "broken.json"
            broken.write_text("{not json")
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
                codes = [
                    scope["main"](["--age-issue", "example/repo", "--evidence", str(missing), "--apply"]),
                    scope["main"](["--age-issue", "example/repo", "--evidence", str(broken), "--apply"]),
                ]
        self.assertEqual(codes, [1, 1], out.getvalue())
        self.assertEqual(calls, [], out.getvalue())
        self.assertIn("ledger not found", out.getvalue())
        self.assertIn("invalid JSON", out.getvalue())

        # A failed GitHub call is an error, never a silent success or a close.
        def failing(*args: str) -> str:
            calls.append(args)
            raise subprocess.CalledProcessError(1, ["gh", *args], stderr="HTTP 403")

        scope.update(gh=failing)
        out2 = io.StringIO()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "good.json"
            path.write_text(json.dumps(ledger()))
            with contextlib.redirect_stdout(out2), contextlib.redirect_stderr(out2):
                code = scope["main"](["--age-issue", "example/repo", "--evidence", str(path), "--apply"])
        self.assertEqual(code, 1, out2.getvalue())
        self.assertIn("GitHub call failed", out2.getvalue())
        self.assertIn("HTTP 403", out2.getvalue())
        self.assertEqual([c[1] for c in calls], ["list"])

    def test_no_timers_receipt_records_the_standing_scope(self) -> None:
        """@verify=PLATEV.1.3"""
        result = subprocess.run(
            ["bash", "scripts/ci/tests/gate_text.sh"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        receipt = (ROOT / "docs/evidence/platform-perf/no-timers-receipt.txt").read_text()
        self.assertIn("command: rg -n 'setInterval' crates/*/src apps/server/src", receipt)
        self.assertIn("exit: 1 (no matches", receipt)
        self.assertRegex(receipt, r"(?m)^date: 2027-01-01$")


if __name__ == "__main__":
    os.chdir(ROOT)
    unittest.main()
