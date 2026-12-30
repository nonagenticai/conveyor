#!/usr/bin/env python3
"""The one hosted-run rule (scripts/ci/hosted_run.py), offline.

    python3 -I scripts/ci/tests/test_hosted_run.py
"""

from __future__ import annotations

import importlib.util
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
_spec = importlib.util.spec_from_file_location("hosted_run", ROOT / "scripts" / "ci" / "hosted_run.py")
hosted_run = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hosted_run)

COMMIT = "a" * 40
#: The fields of an Actions run API document the record is built from.
API_RUN = {
    "id": 4242424242,
    "path": ".github/workflows/ci-public.yml@refs/heads/main",
    "event": "merge_group",
    "status": "completed",
    "conclusion": "success",
    "head_sha": COMMIT,
    "repository": {"full_name": "nonagenticai/conveyor"},
}


class HostedRunRule(unittest.TestCase):
    def test_a_passing_hosted_run_of_the_commit_is_accepted(self) -> None:
        record = hosted_run.record_from_run(API_RUN)
        self.assertEqual(hosted_run.hosted_run_problems(record, commit=COMMIT), [])

    def test_anything_else_is_refused_by_name(self) -> None:
        good = hosted_run.record_from_run(API_RUN)
        cases = {
            "another commit": ({"head_sha": "b" * 40}, "another commit"),
            "a failed run": ({"conclusion": "failure"}, "not completed/success"),
            "a cancelled run": ({"conclusion": "cancelled"}, "not completed/success"),
            "a run still going": ({"status": "in_progress", "conclusion": ""}, "not completed/success"),
            "a local run": ({"run_id": "local"}, "not a GitHub Actions run id"),
            "no run id": ({"run_id": None}, "not a GitHub Actions run id"),
            "the compile-only workflow": ({"workflow": ".github/workflows/preflight.yml"}, "workflow"),
            "a fork": ({"repository": "someone/conveyor"}, "repository"),
        }
        for label, (change, needle) in cases.items():
            with self.subTest(label):
                problems = hosted_run.hosted_run_problems({**good, **change}, commit=COMMIT)
                self.assertEqual(len(problems), 1, problems)
                self.assertIn(needle, problems[0])

    def test_no_record_and_a_short_commit_are_refused(self) -> None:
        good = hosted_run.record_from_run(API_RUN)
        for absent in (None, {}, "49454829404"):
            self.assertIn("no hosted CI run", hosted_run.hosted_run_problems(absent, commit=COMMIT)[0])
        # A prefix is not the commit: the comparison is exact.
        self.assertTrue(hosted_run.hosted_run_problems(good, commit=COMMIT[:12]))


if __name__ == "__main__":
    unittest.main()
