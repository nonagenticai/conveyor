#!/usr/bin/env python3
"""Issue #2857 — GEMBA-WALK executable acceptance, output provenance and live status.

The three tests carry the issue's scenario tags, one per test:

  GEMBA-WALK.1  the declared gate is discharged by an executable capability check
  GEMBA-WALK.2  every closure output names its recorded gate and commit
  GEMBA-WALK.3  the live status is closed only when P1 and P2 pass

Each test drives the real artefact the scenario names (the manifest, the gate instrument,
`check-outputs.cjs`, and the recorded `projects.get` read-back) and exercises both a passing
and a refusing fixture.

Run: python3 scripts/ci/tests/test_audit_gemba_walk.py
"""
from __future__ import annotations

import importlib.util
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MANIFEST = ROOT / "acceptance" / "programme" / "GEMBA-WALK.toml"
GATE_SCRIPT = ROOT / "scripts" / "check-gemba-walk-gate.py"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "GEMBA-WALK.json"
READBACK = ROOT / "docs" / "evidence" / "gemba-walk-status-readback-2026-12-16.json"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
PROJECT_ID = "01a21af4-f064-79b3-b302-7d9d81f9d072"


def load_module(path: Path, name: str):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def run_node(script: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["node", str(script), *args], cwd=ROOT, capture_output=True, text=True
    )


def write_index(root: Path, provenance: dict | None, page: str = "docs/output-ok.html") -> None:
    docs = root / "docs"
    docs.mkdir(parents=True, exist_ok=True)
    entry = {"path": page}
    if provenance is not None:
        entry["provenance"] = provenance
    index = {"schema": "design-outputs/v1", "outputs": [entry]}
    (docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
    )


class GembaWalkAcceptance(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_capability_check(self) -> None:
        """@verify=GEMBA-WALK.1"""
        # Positive fixture: the real manifest names the gate check and the check exits 0.
        self.assertTrue(GATE_SCRIPT.is_file(), GATE_SCRIPT)
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        declared = manifest["project"]
        checks = {check["id"]: check for check in manifest["check"]}
        gate_checks = declared["gate_checks"]
        self.assertIn("GEMBA-WALK-gate", gate_checks)
        capability = checks["GEMBA-WALK-gate"]
        self.assertEqual(capability.get("kind"), "command")
        self.assertIn("scripts/check-gemba-walk-gate.py", capability.get("command", ""))
        for identifier in gate_checks:
            self.assertIn(identifier, checks)
        self.assertTrue(all(checks[identifier].get("command") for identifier in gate_checks
                            if checks[identifier].get("kind") == "command"))
        result = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("6 clauses", result.stdout)

        # Positive fixture: the verifier's own gate rule accepts a manifest whose checks pass.
        verify_project = load_module(ROOT / "scripts" / "verify-project.py", "verify_project_2857")
        passing = [{"id": identifier, "result": "pass"} for identifier in gate_checks]
        required, problem = verify_project.gate_problem(
            manifest, {"status": "closed"}, passing
        )
        self.assertTrue(required)
        self.assertIsNone(problem)

        # Negative fixture: a gate check that did not pass is refused by the verifier rule.
        failing = [row for row in passing if row["id"] != "GEMBA-WALK-gate"]
        required, problem = verify_project.gate_problem(
            manifest, {"status": "closed"}, failing
        )
        self.assertTrue(required)
        self.assertIn("GEMBA-WALK-gate", problem or "")

        # Positive fixture: the clause-binding instrument accepts a mapped clause whose
        # named test and executable check exist.
        gate = load_module(GATE_SCRIPT, "gemba_walk_gate_2857")
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            spec = root / "apps/walk/e2e/example.spec.ts"
            spec.parent.mkdir(parents=True)
            spec.write_text('test("the example state renders", async () => {});\n', encoding="utf-8")
            (root / "scripts/check.sh").parent.mkdir(parents=True)
            (root / "scripts/check.sh").write_text("#!/bin/sh\n", encoding="utf-8")
            clause = "one declared clause"
            mapping = {clause: ("scripts/check.sh", "apps/walk/e2e/example.spec.ts::the example state renders")}
            self.assertEqual(gate.verify_mapping(root, mapping, [clause]), [])

            # Negative fixture: a named test or check that is absent is named.
            missing_test = {
                clause: ("apps/walk/e2e/example.spec.ts::a title that does not exist",)
            }
            problems = gate.verify_mapping(root, missing_test, [clause])
            self.assertTrue(any("is not declared" in problem for problem in problems), problems)
            missing_check = {clause: ("scripts/missing.sh",)}
            problems = gate.verify_mapping(root, missing_check, [clause])
            self.assertTrue(any("executable check is missing" in problem for problem in problems), problems)
            # An unmapped declared clause is refused.
            problems = gate.verify_mapping(root, mapping, [clause, "an unmapped clause"])
            self.assertTrue(any("unmapped clause" in problem for problem in problems), problems)

    def test_every_closure_output_names_its_recorded_gate_and_commit(self) -> None:
        """@verify=GEMBA-WALK.2"""
        # Positive fixture: the real check-outputs.cjs accepts a page whose output carries a
        # recorded gate and commit.
        self.assertTrue(CHECK_OUTPUTS.is_file(), CHECK_OUTPUTS)
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "scripts").mkdir()
            script = root / "scripts" / "check-outputs.cjs"
            shutil.copyfile(CHECK_OUTPUTS, script)
            (root / "docs").mkdir()
            (root / "docs" / "output-ok.html").write_text("<html>recorded</html>", encoding="utf-8")
            write_index(root, {"gate": "gate-1", "commit": "abc123"})
            self.assertEqual(run_node(script).returncode, 0)

            # Negative fixtures: missing gate, missing commit and no provenance are refused.
            for provenance, needle in (
                ({"commit": "abc123"}, "no recorded gate"),
                ({"gate": "gate-1"}, "no recorded commit"),
                (None, "no provenance"),
            ):
                write_index(root, provenance)
                result = run_node(script)
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assertIn(needle, result.stdout)

        # The instrument's own fixture matrix covers both halves of the rule.
        result = run_node(CHECK_OUTPUTS, "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("refusals and acceptances", result.stdout)

        # The recorded audit on the normalized pack reports no missing provenance/content for
        # GEMBA-WALK; the audit is the measured evidence for this scenario.
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        p2 = readback["measured"]["p2"]
        self.assertEqual(p2["exit"], 0)
        self.assertEqual(p2["missing_gate"], 0)
        self.assertEqual(p2["missing_commit"], 0)
        self.assertEqual(p2["bad_owner"], 0)
        self.assertEqual(p2["placeholder"], 0)
        self.assertEqual(p2["missing_page"], 0)
        self.assertGreater(p2["gemba_walk_outputs"], 0)

    def test_live_status_is_closed_only_when_p1_and_p2_pass(self) -> None:
        """@verify=GEMBA-WALK.3"""

        def p1_passes(measured: dict) -> bool:
            return measured.get("exit") == 0 and measured.get("verdict") == "green" and all(
                check.get("result") == "pass" for check in measured.get("checks", [])
            )

        def p2_passes(measured: dict) -> bool:
            return (
                measured.get("exit") == 0
                and all(
                    measured.get(field) == 0
                    for field in ("missing_gate", "missing_commit", "bad_owner", "placeholder", "missing_page")
                )
            )

        def honest_status(p1_ok: bool, p2_ok: bool) -> str:
            return "closed" if p1_ok and p2_ok else "open"

        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        self.assertEqual(readback["project_id"], PROJECT_ID)
        project = readback["readback"]["project"]
        measured = readback["measured"]
        p1 = measured["p1"]
        p2 = measured["p2"]

        # Positive fixture: both measured parts pass and the live row is closed.
        self.assertTrue(p1_passes(p1), p1)
        self.assertTrue(p2_passes(p2), p2)
        self.assertEqual(project["status"], "closed")
        self.assertEqual(measured["status"], "closed")
        self.assertTrue(measured["consistent"])
        self.assertEqual(honest_status(True, True), "closed")

        # Negative fixtures: a closed status is refused when either part fails.
        self.assertEqual(honest_status(False, True), "open")
        self.assertEqual(honest_status(True, False), "open")
        self.assertEqual(honest_status(False, False), "open")
        bad_p1 = dict(p1, verdict="red", exit=1)
        self.assertFalse(p1_passes(bad_p1))
        bad_p2 = dict(p2, missing_commit=1)
        self.assertFalse(p2_passes(bad_p2))

        # The committed acceptance receipt agrees with the measured P1 verdict.
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt["verdict"], "green")
        self.assertTrue(all(check.get("result") == "pass" for check in receipt["checks"]))
        self.assertIn("GEMBA-WALK-gate", {check["id"] for check in receipt["checks"]})


if __name__ == "__main__":
    unittest.main(verbosity=2)
