#!/usr/bin/env python3
"""The coverage record's own test — #2167 PROJ.5.

A project that measures no tables, actions or modules must not read `built`: it carries an
explicit disposition (behavioural with an open unit, document-only with its output, or archived)
and the coverage record names the gap. The rule is proved offline by the builder's self-test; the
committed record is checked against the tree by `--check`.

    python3 scripts/ci/tests/test_build_coverage.py
"""

from __future__ import annotations

import pathlib
import subprocess
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
BUILDER = ROOT / "scripts" / "build-coverage.py"


def run(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-I", str(BUILDER), *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )


class ZeroMeasuredProject(unittest.TestCase):
    # @verify=PROJ.5
    def test_a_zero_measured_project_is_disposed_not_built(self) -> None:
        # The builder's self-test proves the zero-measured disposition and the probe window on
        # fixtures; it exits non-zero when either rule regresses.
        result = run("--self-test")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertIn("zero-measured disposition", result.stdout)

    # @verify=PROJ.5
    def test_the_committed_record_is_current(self) -> None:
        # The committed coverage record must agree with the tree; a zero-measured project that
        # still reads `built` reds here with its id named.
        result = run("--check")
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
