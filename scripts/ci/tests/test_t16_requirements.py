#!/usr/bin/env python3
"""The T16 work packages' own requirements, executed offline.

@verify=T16ARCH.1 — the architecture design names exactly the actions and refusals the code has
@verify=T16ARCH.2 — an approved contract is reviewed and the scope baseline covers the live WBS
@verify=T16CON07.2 — the ingestion code can open no database session, its own or another service's
@verify=T16CON08.1 — the T16 gate refuses to compile Rust off a GitHub-hosted runner
@verify=T16CON08.2 — on a GitHub-hosted runner the gate compiles and records which run did
@verify=T16CON08.3 — the branch compile loop and the evidence run are GitHub-hosted

No Rust is compiled here: the gate runs with a recording `cargo` stand-in on PATH.

    python3 -I scripts/ci/tests/test_t16_requirements.py [-k CON08]

T16CON07.1 and T16RQ07.1-3 are the Rust tests the T16 gate runs (`REQUIREMENTS` in
check-t16-sop-gate.py). T16ARCH.2 judges the live record, so its rule is tested here on fixtures
and applied to a directory of read-backs (contracts.json, reviews.json, baselines.json, wbs.json):

    python3 -I scripts/ci/tests/test_t16_requirements.py --record <dir>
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


DESIGN = ROOT / "docs" / "plans" / "T16" / "architecture-design.md"
INGEST = ROOT / "crates" / "actions" / "src" / "procedure" / "ingest.rs"


def table_rows(text: str, heading: str) -> list[list[str]]:
    """The cells of the first table under `## heading`, without its header and rule."""
    section = re.split(r"(?m)^## ", text.split(f"\n## {heading}\n", 1)[1], maxsplit=1)[0]
    lines = [line for line in section.splitlines() if line.startswith("|")]
    return [[cell.strip().strip("`") for cell in line.strip("|").split("|")] for line in lines[2:]]


def design_problems(design: str, source: str) -> list[str]:
    """Each action or refusal that only the design, or only the code, has."""
    actions = set(re.findall(r'(?m)^    name = "(procedures\.[a-z_]+)"', source))
    refusals = {
        (code, status)
        for status, code in re.findall(r'(\d{3}),\s*"((?:source|converter)\.[a-z_]+)"', source)
    }
    named = {row[0] for row in table_rows(design, "Actions")}
    refused = {(row[0], row[1]) for row in table_rows(design, "Refusals")}
    return (
        [f"the design omits {name}" for name in sorted(actions - named)]
        + [f"the code has no {name}" for name in sorted(named - actions)]
        + [f"the design omits {code} {status}" for code, status in sorted(refusals - refused)]
        + [f"the code has no {code} {status}" for code, status in sorted(refused - refusals)]
    )


def record_problems(contracts: list, reviews: list, baselines: list, wbs: list) -> list[str]:
    """Why the recorded contract and scope baseline do not cover the project as it stands."""
    problems: list[str] = []
    live = [
        row for row in contracts if row["kind"] == "delivery_contract" and row["status"] == "live"
    ]
    if len(live) != 1:
        problems.append(f"{len(live)} delivery contracts are live, not one")
    for row in live:
        if not row.get("approval_id") or not row.get("approved_by"):
            problems.append(f"contract {row['id']} carries no approval")
        elif row["approved_by"] == row.get("requested_by"):
            problems.append(f"contract {row['id']} was approved by its requester")
        if not any(
            review["contract_id"] == row["id"] and review["level"] in ("consistent", "conformant")
            for review in reviews
        ):
            problems.append(f"contract {row['id']} has no passing Phase-G review")
    scopes = [row for row in baselines if row["kind"] == "scope" and row.get("approved_by")]
    if not scopes:
        return [*problems, "no scope baseline is approved"]
    latest = max(scopes, key=lambda row: row["taken_at"])
    covered = {node["id"] for node in latest["snapshot"]["wbs"]}
    problems += [
        f"the scope baseline omits {node['kind']} {node['id']}: {node['title']}"
        for node in wbs
        if node["kind"] in ("work_package", "deliverable") and node["id"] not in covered
    ]
    return problems


class ArchitectureContractAndScope(unittest.TestCase):
    """WP0 — the architecture contract and the scope baseline of T16."""

    def test_the_design_names_what_the_code_has(self) -> None:
        """@verify=T16ARCH.1"""
        design, source = DESIGN.read_text(encoding="utf-8"), INGEST.read_text(encoding="utf-8")
        self.assertGreaterEqual(len(table_rows(design, "Actions")), 7)
        self.assertEqual(design_problems(design, source), [])
        # Negative controls: drift on either side, in an action, a refusal and its status.
        for drifted_design, drifted_source in (
            (design.replace("| `procedures.ingest_rdf` |", "| `procedures.ingest_owl` |"), source),
            (design, source.replace('"source.not_sop"', '"source.wrong_kind"')),
            (design.replace("`source.strata_failed` | 502", "`source.strata_failed` | 500"), source),
        ):
            self.assertNotEqual(design_problems(drifted_design, drifted_source), [])

    def test_the_contract_and_baseline_rule(self) -> None:
        """@verify=T16ARCH.2 — the rule itself, on a covered project and on each way to fail it."""

        def record() -> dict:
            return {
                "contracts": [{
                    "id": "c", "kind": "delivery_contract", "status": "live",
                    "approval_id": "a", "requested_by": "u1", "approved_by": "u2",
                }],
                "reviews": [{"contract_id": "c", "level": "consistent"}],
                "baselines": [{
                    "kind": "scope", "approved_by": "u2", "taken_at": "2026-01-01",
                    "snapshot": {"wbs": [{"id": "w"}]},
                }],
                "wbs": [
                    {"id": "p", "kind": "phase", "title": "a phase needs no baseline entry"},
                    {"id": "w", "kind": "work_package", "title": "covered"},
                ],
            }

        self.assertEqual(record_problems(**record()), [])
        breaks = {
            "self-approved": lambda r: r["contracts"][0].update(approved_by="u1"),
            "unapproved": lambda r: r["contracts"][0].update(approval_id=None),
            "superseded": lambda r: r["contracts"][0].update(status="superseded"),
            "unreviewed": lambda r: r["reviews"].clear(),
            "no baseline": lambda r: r["baselines"].clear(),
            "scope added later": lambda r: r["wbs"].append(
                {"id": "n", "kind": "work_package", "title": "new"}
            ),
        }
        for label, change in breaks.items():
            with self.subTest(label):
                broken = record()
                change(broken)
                self.assertNotEqual(record_problems(**broken), [])


def judge_record(directory: Path) -> int:
    """@verify=T16ARCH.2 on the live read-backs in `directory`."""
    rows = {
        name: json.loads((directory / f"{name}.json").read_text(encoding="utf-8"))["items"]
        for name in ("contracts", "reviews", "baselines", "wbs")
    }
    problems = record_problems(**rows)
    for problem in problems:
        print(f"T16ARCH.2: {problem}", file=sys.stderr)
    if not problems:
        print("T16ARCH.2: the contract is approved and reviewed, and the baseline covers the WBS")
    return 1 if problems else 0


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
    if len(sys.argv) == 3 and sys.argv[1] == "--record":
        raise SystemExit(judge_record(Path(sys.argv[2])))
    unittest.main(verbosity=2)
