#!/usr/bin/env python3
"""One concept has one table: `check-master-data.py --check` on the committed register.

  python3 -I scripts/ci/tests/test_one_store.py

@verify=T0MODEL.7 a second table for a concept that already has one is refused, naming the concept
and both tables

`docs/design/architecture/master-data.json` says which table holds which concept. Each test runs the
checker as the gates do, on that register or on a changed copy of it. Offline.
"""

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CHECKER = ROOT / "scripts/check-master-data.py"
REGISTER = ROOT / "docs/design/architecture/master-data.json"


def migrated_tables() -> set[str]:
    """The tables that exist after every migration, from the replay that the catalogue is built with."""
    spec = importlib.util.spec_from_file_location("data_architecture", ROOT / "scripts/check-data-architecture.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return set(module.replay_migrations(sorted((ROOT / "migrations").glob("*.sql"))))


class OneStore(unittest.TestCase):
    def setUp(self):
        self.register = json.loads(REGISTER.read_text(encoding="utf-8"))
        self.row = next(row for row in self.register["entities"] if row["entity"] == "job_release")

    def check(self, *args: str) -> tuple[int, str]:
        done = subprocess.run(
            [sys.executable, "-I", str(CHECKER), "--check", *args], capture_output=True, text=True, check=False
        )
        return done.returncode, done.stderr

    def check_changed(self) -> tuple[int, list[str]]:
        """The verdict on the changed register, with each refusal on its own line."""
        with tempfile.TemporaryDirectory() as scratch:
            path = Path(scratch) / "master-data.json"
            path.write_text(json.dumps(self.register), encoding="utf-8")
            code, said = self.check("--data", str(path))
        return code, said.splitlines()

    def assert_one_refusal(self, *names: str) -> None:
        code, said = self.check_changed()
        self.assertEqual((code, len(said)), (1, 1), said)
        for name in names:
            self.assertRegex(said[0], rf"\b{name}\b")

    def test_a_second_table_for_a_concept_is_refused(self):
        """@verify=T0MODEL.7"""
        self.assertEqual(self.check(), (0, ""), "the committed register gives each concept one table")
        # `run` is a real table that the register gives to no concept: only the second store is wrong.
        self.register["entities"].append({**self.row, "table": "run"})
        self.assert_one_refusal("job_release", "registered twice", "tables job_release, run")

    def test_two_tables_in_one_row_are_refused(self):
        for second in ({"table": ["job_release", "run"]}, {"record_table": "run"}):
            with self.subTest(second):
                before = dict(self.row)
                self.row.update(second)
                self.assert_one_refusal("job_release", "2 record tables: job_release, run")
                self.row.clear()
                self.row.update(before)

    def test_another_spelling_of_a_concept_is_refused(self):
        self.register["entities"].append({**self.row, "entity": "Job_Release", "table": "run"})
        self.assert_one_refusal("Job_Release", "not a lowercase name")

    def test_a_table_that_no_migration_creates_is_refused(self):
        self.row["table"] = "job_release_copy"
        self.assertNotIn("job_release_copy", migrated_tables())
        self.assert_one_refusal("job_release", "job_release_copy", "no migration creates it")

    def test_every_table_in_the_register_is_created_by_a_migration(self):
        listed = {row["table"] for row in self.register["entities"]}
        self.assertGreater(len(listed), 10)
        self.assertEqual(listed - migrated_tables(), set())


if __name__ == "__main__":
    unittest.main()
