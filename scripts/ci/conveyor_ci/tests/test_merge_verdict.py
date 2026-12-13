"""The merge verdict keeps its published contract and exit codes after moving."""

from __future__ import annotations

import contextlib
import io
import os
import subprocess
import sys
import unittest
from pathlib import Path

from conveyor_ci import verdict

HERE = Path(__file__).resolve().parent
CI = HERE.parents[1]
REPO = CI.parents[1]
FIXTURES = HERE / "fixtures"
RED = FIXTURES / "run-red.json"
GREEN = FIXTURES / "run-green.json"


def _env() -> dict[str, str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(CI)
    return env


def _run(argv: list[str]) -> tuple[int, str]:
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = verdict.main(argv)
    return code, out.getvalue()


class VerdictTest(unittest.TestCase):
    # @verify=ci-foundation.verdict.1
    def test_a_red_shard_is_red_and_named(self) -> None:
        code, out = _run(["--run-json", str(RED), "--label", "2468"])
        self.assertEqual(code, 1)
        self.assertIn("RED", out)
        self.assertIn("checks-shard (2)", out)
        self.assertIn("9001", out)

    # @verify=ci-foundation.verdict.2
    def test_an_all_green_run_is_green(self) -> None:
        code, out = _run(["--run-json", str(GREEN)])
        self.assertEqual(code, 0)
        self.assertIn("GREEN", out)

    def test_the_shim_and_the_package_agree(self) -> None:
        args = ["--run-json", str(RED)]
        package = subprocess.run(
            [sys.executable, "-m", "conveyor_ci", "merge-verdict", *args],
            cwd=REPO,
            env=_env(),
            capture_output=True,
            text=True,
            check=False,
        )
        shim = subprocess.run(
            [sys.executable, "scripts/ci/merge_verdict.py", *args],
            cwd=REPO,
            env=_env(),
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(package.returncode, 1, package.stderr)
        self.assertEqual(shim.returncode, 1, shim.stderr)
        self.assertEqual(package.stdout, shim.stdout)

    def test_the_shard_helper_self_test_runs_isolated(self) -> None:
        result = subprocess.run(
            [sys.executable, "-I", "scripts/ci/gh_shards.py", "--self-test"],
            cwd=REPO,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("0 failed", result.stdout)


if __name__ == "__main__":
    unittest.main()
