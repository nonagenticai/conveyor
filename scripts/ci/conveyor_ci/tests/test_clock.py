"""The clock is injected: the same fixture yields the same verdict at any wall-clock time."""

from __future__ import annotations

import datetime as dt
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from conveyor_ci.checks.registers import overdue_findings
from conveyor_ci.clock import review_overdue

HERE = Path(__file__).resolve().parent
CI = HERE.parents[1]
REPO = CI.parents[1]
FIXTURES = HERE / "fixtures"


def _items() -> list[dict]:
    return json.loads((FIXTURES / "register-overdue.json").read_text(encoding="utf-8"))[
        "register_items"
    ]


class ClockTest(unittest.TestCase):
    def test_the_review_at_rule_is_strictly_after_the_date(self) -> None:
        day = dt.date(2026, 12, 8)
        self.assertFalse(review_overdue(day, day))
        self.assertTrue(review_overdue(day, day + dt.timedelta(days=1)))

    # @verify=ci-foundation.clock.1
    def test_a_pinned_date_reproduces_the_overdue_finding(self) -> None:
        before = overdue_findings(_items(), dt.date(2026, 12, 7))
        self.assertEqual(before, [])
        at_ninth = overdue_findings(_items(), dt.date(2026, 12, 9))
        self.assertEqual([finding.check for finding in at_ninth], ["issue_review_overdue"])
        # Once passed, the date stays overdue until the row is re-dated: time alone is not a fix.
        self.assertEqual(len(overdue_findings(_items(), dt.date(2026, 12, 12))), 1)

    def test_the_cli_takes_now_and_writes_the_report(self) -> None:
        env = dict(os.environ)
        env["PYTHONPATH"] = str(CI)
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp) / "ci-report.json"
            red = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "conveyor_ci",
                    "overdue",
                    "--snapshot",
                    str(FIXTURES / "register-overdue.json"),
                    "--now",
                    "2026-12-09",
                    "--report",
                    str(report),
                ],
                cwd=REPO,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(red.returncode, 1, red.stdout + red.stderr)
            record = json.loads(report.read_text(encoding="utf-8"))
            self.assertEqual(record["verdict"], "findings")
            self.assertEqual(record["now"], "2026-12-09")

            green = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "conveyor_ci",
                    "overdue",
                    "--snapshot",
                    str(FIXTURES / "register-overdue.json"),
                    "--now",
                    "2026-12-07",
                ],
                cwd=REPO,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(green.returncode, 0, green.stdout + green.stderr)


if __name__ == "__main__":
    unittest.main()
