#!/usr/bin/env python3
"""The T16 work packages' own requirements, executed offline.

@verify=T16CON07.2 — the ingestion code can open no database session, its own or another service's
@verify=T16CON08.1 — the T16 gate refuses to compile Rust off a GitHub-hosted runner
@verify=T16CON08.2 — on a GitHub-hosted runner the gate compiles and records which run did
@verify=T16CON08.3 — the branch compile loop and the evidence run are GitHub-hosted

No Rust is compiled here: the gate runs with a recording `cargo` stand-in on PATH.

    python3 -I scripts/ci/tests/test_t16_requirements.py [-k CON08]

T16CON07.1 is the Rust test the T16 gate runs (`REQUIREMENTS` in check-t16-sop-gate.py).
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


#: what opens a PostgreSQL session or names one in Rust source.
SESSION = re.compile(
    r"PgPoolOptions::new|Pg(?:Pool|Connection|Listener)::connect|connect_(?:lazy|bounded)\b"
    r"|postgres(?:ql)?://"
)
#: a link from one database into another in SQL.
DATABASE_LINK = re.compile(r"\bdblink\b|\w+_fdw\b|\bFOREIGN\s+DATA\s+WRAPPER\b|\bCREATE\s+SERVER\b", re.I)
DATABASE_VARIABLE = re.compile(r'"([A-Z0-9_]*(?:DATABASE|POSTGRES|DSN)[A-Z0-9_]*)"')
OWN_DATABASE = {"DATABASE_URL", "DATABASE_LISTEN_URL", "DATABASE_MIGRATE_URL"}


def own_database_problems(root: Path) -> list[str]:
    """Where the action crate or the schema could reach a database other than the caller's."""
    problems: list[str] = []
    sources = sorted((root / "crates" / "actions" / "src").rglob("*.rs"))
    migrations = sorted((root / "migrations").glob("*.sql"))
    if not sources or not migrations:
        return ["the action sources or the migrations are missing"]
    for path in sources:
        text = path.read_text(encoding="utf-8")
        name = path.relative_to(root).as_posix()
        problems += [f"{name} opens a session: {hit}" for hit in SESSION.findall(text)]
        problems += [f"{name} reads {hit}" for hit in DATABASE_VARIABLE.findall(text)]
    for path in migrations:
        text = re.sub(r"--[^\n]*", "", path.read_text(encoding="utf-8"))
        name = path.relative_to(root).as_posix()
        problems += [f"{name} links a database: {hit}" for hit in DATABASE_LINK.findall(text)]
    config = (root / "crates" / "api" / "src" / "config.rs").read_text(encoding="utf-8")
    foreign = set(DATABASE_VARIABLE.findall(config)) - OWN_DATABASE
    problems += [f"the service configuration names {name}" for name in sorted(foreign)]
    return problems


class OneServiceOneDatabaseCON07(unittest.TestCase):
    """CON-07 — no shared service credentials; no cross-service database reuse."""

    def test_the_ingestion_code_can_open_no_database_session(self) -> None:
        """@verify=T16CON07.2"""
        self.assertEqual(own_database_problems(ROOT), [])

    def test_a_reach_into_another_database_is_refused(self) -> None:
        """@verify=T16CON07.2 — the negative control for each way in."""
        ways = {
            "crates/actions/src/ingest.rs": 'PgPool::connect("postgres://strata@db/strata")',
            "crates/actions/src/convert.rs": 'std::env::var("STRATA_DATABASE_URL")',
            "crates/api/src/config.rs": 'get("STRATA_DATABASE_URL")',
            "migrations/0002_link.sql": "CREATE EXTENSION postgres_fdw;",
        }
        for way, text in ways.items():
            with self.subTest(way=way), tempfile.TemporaryDirectory(prefix="t16-con07-") as tmp:
                clean = {
                    "crates/actions/src/lib.rs": "pub fn submit() {}",
                    "crates/api/src/config.rs": 'get("DATABASE_URL")',
                    "migrations/0001_init.sql": "-- no dblink here\nCREATE TABLE t (id int);",
                }
                for name, content in clean.items():
                    path = Path(tmp) / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(content, encoding="utf-8")
                self.assertEqual(own_database_problems(Path(tmp)), [])
                (Path(tmp) / way).write_text(text, encoding="utf-8")
                self.assertNotEqual(own_database_problems(Path(tmp)), [])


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
