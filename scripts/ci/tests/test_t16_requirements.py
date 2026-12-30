#!/usr/bin/env python3
"""The T16 work packages' own requirements, executed offline.

@verify=T16CON08.1 — the T16 gate refuses to compile Rust off a GitHub-hosted runner
@verify=T16CON08.2 — on a GitHub-hosted runner the gate compiles and records which run did
@verify=T16CON08.3 — the branch compile loop and the evidence run are GitHub-hosted

No Rust is compiled here: the gate runs with a recording `cargo` stand-in on PATH.

    python3 -I scripts/ci/tests/test_t16_requirements.py [-k CON08]
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GATE = ROOT / "scripts" / "check-t16-sop-gate.py"


def load_gate(path: Path = GATE):
    spec = importlib.util.spec_from_file_location("t16_sop_gate_requirements", path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


class NoLocalRustCompilationCON08(unittest.TestCase):
    """CON-08 — the hosted runs are the compile verdict; nothing compiles on local hardware."""

    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="t16-con08-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.calls = self.tmp / "cargo.calls"
        self.evidence = self.tmp / "evidence.json"
        self.evidence.write_text("recorded earlier\n", encoding="utf-8")
        cargo = self.tmp / "bin" / "cargo"
        cargo.parent.mkdir()
        # The stand-in answers every requested test as passed and compiles nothing.
        cargo.write_text(
            "#!/bin/sh\n"
            f'echo "$*" >> "{self.calls}"\n'
            'for a in "$@"; do case "$a" in *::*) echo "test $a ... ok";; esac; done\n',
            encoding="utf-8",
        )
        cargo.chmod(0o755)

    def run_gate(self, **runner: str) -> subprocess.CompletedProcess:
        environ = {
            key: value
            for key, value in os.environ.items()
            if not key.startswith(("GITHUB_", "RUNNER_"))
        }
        environ["PATH"] = f"{self.tmp / 'bin'}{os.pathsep}{environ['PATH']}"
        environ.update(runner)
        return subprocess.run(
            [sys.executable, "-I", str(GATE), "--run", "--evidence", str(self.evidence)],
            cwd=ROOT,
            env=environ,
            capture_output=True,
            text=True,
            check=False,
        )

    def test_the_gate_refuses_to_compile_off_a_hosted_runner(self) -> None:
        """@verify=T16CON08.1"""
        hosts = {
            "a workstation": {},
            "a self-hosted runner": {
                "GITHUB_ACTIONS": "true",
                "RUNNER_ENVIRONMENT": "self-hosted",
            },
            "an unidentified runner": {"GITHUB_ACTIONS": "true"},
        }
        for host, runner in hosts.items():
            with self.subTest(host=host):
                refused = self.run_gate(**runner)
                self.assertEqual(refused.returncode, 3, refused.stdout + refused.stderr)
                self.assertIn("CON-08", refused.stderr)
                self.assertIn("gate-evidence.yml", refused.stderr)
                self.assertFalse(self.calls.exists(), "cargo was started")
                self.assertEqual(
                    self.evidence.read_text(encoding="utf-8"),
                    "recorded earlier\n",
                    "a refused run rewrote the evidence",
                )

    def test_a_hosted_runner_compiles_and_is_recorded(self) -> None:
        """@verify=T16CON08.2"""
        ran = self.run_gate(
            GITHUB_ACTIONS="true",
            RUNNER_ENVIRONMENT="github-hosted",
            GITHUB_RUN_ID="4242",
            GITHUB_RUN_ATTEMPT="1",
            GITHUB_WORKFLOW="gate-evidence",
            GITHUB_REPOSITORY="nonagenticai/conveyor",
        )
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test -p conveyor-actions", self.calls.read_text(encoding="utf-8"))
        recorded = json.loads(self.evidence.read_text(encoding="utf-8"))
        self.assertEqual(recorded["runner"]["environment"], "github-hosted")
        self.assertEqual(recorded["runner"]["run_id"], "4242")
        self.assertEqual(recorded["tests_passed"], list(load_gate().TESTS))

    def test_the_compile_loop_and_the_evidence_run_are_hosted(self) -> None:
        """@verify=T16CON08.3"""
        workflows = ROOT / ".github" / "workflows"
        preflight = (workflows / "preflight.yml").read_text(encoding="utf-8")
        branches = re.search(r"^    branches: \[(.+)\]$", preflight, re.M)
        self.assertIsNotNone(branches)
        self.assertIn("'wp/**'", branches.group(1))
        self.assertRegex(
            preflight, r"uses: nonagenticai/ci-workflows/\S*rust-preflight\.yml@[0-9a-f]{40}"
        )
        evidence = (workflows / "gate-evidence.yml").read_text(encoding="utf-8")
        job = evidence.split("\n  rust-gates:\n", 1)[1].split("\n  gate-evidence-walk:\n", 1)[0]
        self.assertRegex(job, r"(?m)^    runs-on: ubuntu-latest$")
        self.assertIn("python3 -I scripts/check-t16-sop-gate.py --run", job)


if __name__ == "__main__":
    unittest.main(verbosity=2)
