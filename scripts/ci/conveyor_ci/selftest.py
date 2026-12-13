"""The one self-test runner: every command's cases, discovered as `conveyor_ci.tests`.

`checks-fast` used to invoke 21 separate bash wrappers as separate steps. A single runner keeps
the same tests and gives one named verdict.
"""

from __future__ import annotations

import unittest
from pathlib import Path

__all__ = ["directory", "run_all"]


def directory() -> Path:
    return Path(__file__).resolve().parent / "tests"


def run_all() -> int:
    """Discover and run every test module under `conveyor_ci/tests`; 0 all green."""
    top = directory().parent
    suite = unittest.TestLoader().discover(
        start_dir=str(directory()), pattern="test_*.py", top_level_dir=str(top)
    )
    if suite.countTestCases() == 0:
        print("selftest: no test cases discovered")
        return 2
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    return 0 if result.wasSuccessful() else 1
