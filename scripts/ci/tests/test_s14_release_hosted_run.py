#!/usr/bin/env python3
"""S14-CON08.1: the cutover image is built from a commit that hosted CI passed.

Drives `scripts/release-receipt.py check`, the command the release claim REL.1 runs.

    python3 -I scripts/ci/tests/test_s14_release_hosted_run.py
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CHECK = ROOT / "scripts" / "release-receipt.py"
RECEIPT = ROOT / "docs" / "evidence" / "v4-release-receipt.json"


def check(receipt: dict) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory(prefix="s14-hosted-run-") as tmp:
        path = Path(tmp) / "receipt.json"
        path.write_text(json.dumps(receipt), encoding="utf-8")
        return subprocess.run(
            [sys.executable, "-I", str(CHECK), "check", "--receipt", str(path)],
            capture_output=True,
            text=True,
            check=False,
        )


class CutoverImageRevision(unittest.TestCase):
    def setUp(self) -> None:
        self.receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))

    def refused(self, needle: str) -> None:
        done = check(self.receipt)
        self.assertEqual(done.returncode, 1, done.stdout)
        self.assertIn(needle, done.stderr)

    def test_the_recorded_cutover_revision_has_a_passing_hosted_run(self) -> None:
        done = check(self.receipt)
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_a_revision_with_no_hosted_run_is_refused(self) -> None:
        del self.receipt["hosted_run"]
        self.refused("no hosted CI run is recorded")

    def test_a_revision_whose_hosted_run_failed_is_refused(self) -> None:
        self.receipt["hosted_run"]["conclusion"] = "failure"
        self.refused("not completed/success")

    def test_an_image_built_from_another_commit_than_the_run_is_refused(self) -> None:
        self.receipt["deployed_revision"] = "b" * 40
        self.refused("a run of another commit does not prove this one")


if __name__ == "__main__":
    unittest.main()
