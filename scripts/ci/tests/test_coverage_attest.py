#!/usr/bin/env python3
"""The coverage check of scripts/verify-project.py reads the test record of the checked commit.

  python3 -I scripts/ci/tests/test_coverage_attest.py [CoverageAttest.<test>]
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
COMMIT, LATER = "a" * 40, "b" * 40
MANIFEST = """[project]
key = "ONE"
gate_checks = ["cover"]

[[check]]
id = "cover"
check = "scope_coverage"
{evidence}
[[scenario]]
verify = "ONE.1"

[[scenario]]
verify = "ONE.2"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["ONE.1", "ONE.2"]
"""


def row(identifier, **fields):
    return {
        "id": identifier, "project": "ONE", "evidence_class": "executed", "passed": True,
        "work_packages": ["01a2d0ff-e087-7e3f-982c-f8d94e737928"],
        "work_package_check": "existence not checked", "review": {"reviewed_by": "a reviewer"},
        "detail": "it ran and passed", **fields,
    }


class CoverageAttest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="coverage-attest-")
        self.addCleanup(folder.cleanup)
        self.base = Path(folder.name)
        self.data = self.base / "design" / "data"
        self.data.mkdir(parents=True)
        (self.base / "design" / "docs").mkdir()
        (self.base / "design" / "docs" / "outputs.js").write_text('{"outputs": []}')
        baseline = {
            "id": "b1", "project_id": "project-1", "kind": "scope", "approved_by": "somebody",
            "taken_by": "somebody else",
            "snapshot": {"frozen": True, "wbs": [], "register": [
                {"id": "r1", "code": "R1", "kind": "requirement", "title": "It is tested"}]},
        }
        for name, document in {
            "programme": {"projects": [{"id": "project-1", "key": "ONE", "status": "active"}]},
            "architecture": {}, "work": {}, "msp": {"project_baselines": [baseline]},
            "artefacts": {}, "manifest": {"git_sha": COMMIT},
        }.items():
            (self.data / f"{name}.json").write_text(json.dumps(document))

    def cover(self, *rows, commit=COMMIT, record=True, evidence="", checked=""):
        """Run verify-project.py as a program; (exit code, the coverage check's result, detail)."""
        manifest = self.base / "ONE.toml"
        manifest.write_text(MANIFEST.format(evidence=evidence))
        argv = [
            sys.executable, "-I", str(ROOT / "scripts" / "verify-project.py"), "--project", "ONE",
            "--snapshot", str(self.data), "--manifest", str(manifest),
            "--evidence-dir", str(self.base / "out"),
        ]
        if record:
            path = self.base / "record.json"
            path.write_text(json.dumps({
                "schema": "scenario-attestation/v1", "commit": commit, "scenarios": list(rows)}))
            argv += ["--attestation", str(path)]
        if checked:
            argv += ["--merge-sha", checked]
        done = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True, timeout=60)
        receipt = json.loads((self.base / "out" / "ONE.json").read_text())
        (found,) = [check for check in receipt["checks"] if check["id"] == "cover"]
        return done.returncode, found["result"], found["detail"]

    def test_scenario_covered_when_test_ran_on_checked_commit(self):
        """@verify=ATTREAD.1"""
        code, result, detail = self.cover(row("ONE.1"), row("ONE.2"))
        self.assertEqual((code, result), (0, "pass"), detail)
        self.assertIn(f"2 scenario(s) ran and passed on commit {COMMIT}: ONE.1, ONE.2", detail)
        code, result, detail = self.cover(row("ONE.1"), row("ONE.2"), commit=LATER, checked=LATER)
        self.assertEqual((code, result), (0, "pass"), detail)

        not_run = row("ONE.2", evidence_class="not-run", passed=False, detail="it did not run")
        other = row("ONE.2", project="TWO")
        for second, reason in (
            ([not_run], "ONE.2 (it did not run)"),
            ([other], "ONE.2 (not in the record)"),
            ([], "ONE.2 (not in the record)"),
        ):
            code, result, detail = self.cover(row("ONE.1"), *second)
            self.assertEqual((code, result), (1, "fail"))
            self.assertIn(f"not run and passed on commit {COMMIT}: {reason}", detail)
            self.assertNotIn("ONE.1", detail)
        code, result, detail = self.cover(row("ONE.1"), row("ONE.2"), commit=LATER)
        self.assertEqual((code, result), (1, "fail"))
        self.assertIn(f"is of commit {LATER}, not of the checked commit {COMMIT}", detail)
        # A row that says "passed" without having run makes the whole record invalid.
        code, result, detail = self.cover(row("ONE.1"), row("ONE.2", evidence_class="receipt-read"))
        self.assertEqual((code, result), (1, "fail"))
        self.assertIn("ONE.2: passed without being executed", detail)

    def test_missing_test_record_is_error(self):
        """@verify=ATTREAD.3"""
        asks = 'evidence = "attestation"\n'
        code, result, detail = self.cover(record=False, evidence=asks)
        self.assertEqual((code, result), (1, "fail"))
        self.assertIn(f"the test record of commit {COMMIT} is missing", detail)
        code, result, detail = self.cover(row("ONE.1"), row("ONE.2"), evidence=asks)
        self.assertEqual((code, result), (0, "pass"), detail)


if __name__ == "__main__":
    unittest.main()
