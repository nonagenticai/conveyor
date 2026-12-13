"""The timing instrument keeps its published contract after moving into the package."""

from __future__ import annotations

import contextlib
import io
import os
import subprocess
import sys
import unittest
from pathlib import Path

from conveyor_ci import timing

HERE = Path(__file__).resolve().parent
CI = HERE.parents[1]
REPO = CI.parents[1]
FIXTURES = HERE / "fixtures"
CREATED = "2026-11-20T10:00:00Z"


def _env() -> dict[str, str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(CI)
    return env


class TimingTest(unittest.TestCase):
    # @verify=ci-foundation.timing.1
    def test_the_recorded_fixture_measures_1163_seconds(self) -> None:
        raw = (FIXTURES / "jobs.json").read_text(encoding="utf-8")
        self.assertEqual(timing.queue_wait_seconds(CREATED, raw), 1163)

    # @verify=ci-foundation.timing.2
    def test_a_quoted_timestamp_is_unmeasured_and_never_reds(self) -> None:
        raw = (FIXTURES / "jobs-quoted.json").read_text(encoding="utf-8")
        self.assertIsNone(timing.queue_wait_seconds(CREATED, raw))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = timing.main(
                ["--created-at", CREATED, "--jobs-json", str(FIXTURES / "jobs-quoted.json")]
            )
        self.assertEqual(code, 0)
        self.assertEqual(out.getvalue().strip(), "queue_wait_s=unmeasured")

    def test_the_shim_and_the_package_print_the_same_stdout(self) -> None:
        args = ["--created-at", CREATED, "--jobs-json", str(FIXTURES / "jobs.json")]
        package = subprocess.run(
            [sys.executable, "-m", "conveyor_ci", "check-timing", *args],
            cwd=REPO,
            env=_env(),
            capture_output=True,
            text=True,
            check=False,
        )
        shim = subprocess.run(
            [sys.executable, "scripts/ci/ci_timing.py", *args],
            cwd=REPO,
            env=_env(),
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(package.returncode, 0, package.stderr)
        self.assertEqual(shim.returncode, 0, shim.stderr)
        self.assertEqual(package.stdout, shim.stdout)
        self.assertEqual(package.stdout.strip(), "queue_wait_s=1163")


if __name__ == "__main__":
    unittest.main()
