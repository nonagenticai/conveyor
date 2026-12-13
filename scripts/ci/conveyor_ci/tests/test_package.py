"""The package is importable and entrypointed without `sys.path` surgery."""

from __future__ import annotations

import os
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
PACKAGE = HERE.parent
CI = PACKAGE.parent
REPO = CI.parents[1]


def _env() -> dict[str, str]:
    env = dict(os.environ)
    env["PYTHONPATH"] = str(CI)
    return env


class PackageTest(unittest.TestCase):
    def test_no_sys_path_manipulation_in_the_package(self) -> None:
        # The needle is built, not written, so this test does not match its own source; the tests
        # directory is excluded because only the package's shipped modules are the subject.
        needle = "sys.path" + ".insert"
        offenders = [
            str(path.relative_to(REPO))
            for path in PACKAGE.rglob("*.py")
            if "tests" not in path.parts and needle in path.read_text(encoding="utf-8")
        ]
        self.assertEqual(offenders, [], f"the package must not touch sys.path: {offenders}")

    # @verify=ci-foundation.package.1
    def test_entrypoint_lists_its_commands(self) -> None:
        result = subprocess.run(
            [sys.executable, "-m", "conveyor_ci", "--help"],
            cwd=REPO,
            env=_env(),
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        for command in ("check-timing", "merge-verdict", "selftest", "overdue"):
            self.assertIn(command, result.stdout)

    # @verify=ci-foundation.package.2
    def test_the_self_test_runner_discovers_cases(self) -> None:
        modules = sorted((PACKAGE / "tests").glob("test_*.py"))
        self.assertGreaterEqual(len(modules), 4, modules)

    # @verify=ci-foundation.static.1
    def test_the_static_gates_are_wired(self) -> None:
        workflow = (REPO / ".github/workflows/ci-public.yml").read_text(encoding="utf-8")
        self.assertIn("uvx ruff==0.17.6 check", workflow)
        self.assertIn("uvx ty==0.0.115 check scripts/ci/conveyor_ci", workflow)
        self.assertIn("uvx ruff==0.17.6 format --check scripts/ci/conveyor_ci", workflow)

    # @verify=ci-foundation.static.2
    def test_the_lint_mutation_control_is_wired(self) -> None:
        workflow = (REPO / ".github/workflows/ci-public.yml").read_text(encoding="utf-8")
        self.assertIn("mutation.py", workflow)
        self.assertIn("the lint gate did not catch an unused import", workflow)


if __name__ == "__main__":
    unittest.main()
