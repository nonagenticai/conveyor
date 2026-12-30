#!/usr/bin/env python3
"""T12-CON08.1: the loop verdict comes from a hosted run.

Drives the pin line of the T12-loop-gate command, `scripts/verify-project.py --ci-evidence-pin T12
--hosted-run`, over the recorded pin and over changed copies of it. Each copy is checked against a
small tree that holds the files the pin binds, so nothing in the repository is written.

    python3 -I scripts/ci/tests/test_t12_hosted_run.py
"""

from __future__ import annotations

import json
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MANIFEST = ROOT / "acceptance" / "programme" / "T12.toml"
PIN = Path("docs/evidence/rework/T12/ci-evidence.json")


def gate_command() -> list[str]:
    """The pin line of the manifest's own T12-loop-gate command."""
    checks = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))["check"]
    command = next(row["command"] for row in checks if row["id"] == "T12-loop-gate")
    line = next(
        line for line in command.replace("\\\n", " ").splitlines() if "--ci-evidence-pin" in line
    )
    return shlex.split(line)[2:]


class LoopVerdict(unittest.TestCase):
    def setUp(self) -> None:
        holder = tempfile.TemporaryDirectory(prefix="t12-hosted-run-")
        self.addCleanup(holder.cleanup)
        self.tree = Path(holder.name)
        self.pin = json.loads((ROOT / PIN).read_text(encoding="utf-8"))
        for relative in [*self.pin["test_files"], *self.pin["source_files"]]:
            target = self.tree / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)

    def gate(self, pin: dict | None) -> subprocess.CompletedProcess:
        if pin is not None:
            target = self.tree / PIN
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(json.dumps(pin), encoding="utf-8")
        return subprocess.run(
            [sys.executable, "-I", *gate_command(), "--tree-root", str(self.tree)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )

    def refused(self, pin: dict | None, needle: str) -> None:
        done = self.gate(pin)
        self.assertNotEqual(done.returncode, 0, done.stdout)
        self.assertIn(needle, done.stderr)

    def test_the_recorded_loop_verdict_is_a_passing_hosted_run(self) -> None:
        done = self.gate(self.pin)
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_a_loop_verdict_with_no_hosted_run_is_refused(self) -> None:
        self.refused(None, "no hosted run proves this check")
        del self.pin["hosted_run"]
        self.refused(self.pin, "no hosted CI run is recorded")

    def test_a_loop_verdict_from_a_failed_or_other_commit_run_is_refused(self) -> None:
        good = self.pin["hosted_run"]
        self.refused({**self.pin, "hosted_run": {**good, "conclusion": "failure"}}, "not completed/success")
        self.refused({**self.pin, "hosted_run": {**good, "head_sha": "b" * 40}}, "another commit")
        self.refused({**self.pin, "hosted_run": {**good, "run_id": "4242424242"}}, "but its hosted run is")


if __name__ == "__main__":
    unittest.main()
