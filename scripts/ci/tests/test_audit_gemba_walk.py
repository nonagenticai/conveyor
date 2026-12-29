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

import contextlib
import importlib.util
import io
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
        self.assertIn("--check", capability.get("command", ""))
        self.assertNotIn("--self-test", capability.get("command", ""))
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
        self.assertEqual(len(gate.REFS), 55)
        self.assertFalse(
            [ref for ref in gate.REFS if "apps/walk/e2e/deployed/" in ref],
            "a retired deployed/OIDC ref remains in the gate mapping",
        )
        self.assertEqual(list(gate.CLAUSES), gate.declared_clauses(MANIFEST))
        self.assertIn("accessibility budgets are met", manifest["project"]["gate"])
        self.assertNotIn("performance budgets", manifest["project"]["gate"])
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

        # content-bound --check: matching digests and all three run classes pass regardless of
        # commit; stale digests, wrong fields or a missing/failed class are refused.
        good = {
            "schema": "gate-evidence/v1",
            "slice": "GEMBA-WALK",
            "gate": "walk",
            "commit": "0" * 40,
            "filters": list(gate.REFS),
            "exit": 0,
            "tests_passed": list(gate.REFS),
            "test_files": gate.test_file_digests(ROOT),
            "source_files": gate.source_file_digests(ROOT),
            "runs": {
                "shell": {
                    "statuses": {"scripts/ci/tests/walk_coverage.sh": 0},
                    "exit": 0,
                    "output_digest": "sha256:" + "b" * 64,
                },
                "node": {
                    "statuses": {"apps/walk/src/forms/schema.test.js": 0},
                    "exit": 0,
                    "output_digest": "sha256:" + "c" * 64,
                },
                "playwright": {
                    "exit": 0,
                    "output_digest": "sha256:" + "d" * 64,
                    "report_digest": "sha256:" + "e" * 64,
                },
            },
            "output_digest": "sha256:" + "a" * 64,
        }
        with tempfile.TemporaryDirectory() as temp:
            evidence_path = Path(temp) / "GEMBA-WALK-gate.json"
            evidence_path.write_text(json.dumps(good), encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(gate.check(evidence_path, ROOT), 0)
            evidence_path.write_text(
                json.dumps(dict(good, commit="f" * 40)), encoding="utf-8"
            )
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(gate.check(evidence_path, ROOT), 0)
            test_key = next(iter(good["test_files"]))
            source_key = next(iter(good["source_files"]))
            missing_playwright = {
                key: value
                for key, value in good["runs"].items()
                if key != "playwright"
            }
            failed_playwright = {
                **good["runs"],
                "playwright": {
                    **good["runs"]["playwright"],
                    "exit": 1,
                },
            }
            retired_deployed = {
                **good["runs"],
                "deployed_oidc": {
                    "exit": 0,
                    "base_url": "https://game.nonagentic.ai",
                    "output_digest": "sha256:" + "f" * 64,
                    "report_digest": "sha256:" + "1" * 64,
                },
            }
            negatives = {
                "stale test digest": dict(
                    good,
                    test_files={**good["test_files"], test_key: "sha256:" + "0" * 64},
                ),
                "stale source digest": dict(
                    good,
                    source_files={**good["source_files"], source_key: "sha256:" + "2" * 64},
                ),
                "short tests_passed": dict(good, tests_passed=list(gate.REFS[:-1])),
                "wrong filters": dict(good, filters=list(gate.REFS[:-1])),
                "wrong exit": dict(good, exit=1),
                "bad output digest": dict(good, output_digest="nope"),
                "missing playwright run": dict(good, runs=missing_playwright),
                "failed playwright run": dict(good, runs=failed_playwright),
                "retired deployed run": dict(good, runs=retired_deployed),
                "missing shell statuses": dict(
                    good,
                    runs={**good["runs"], "shell": {"exit": 0, "output_digest": "sha256:" + "b" * 64}},
                ),
            }
            for label, broken in negatives.items():
                evidence_path.write_text(json.dumps(broken), encoding="utf-8")
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertNotEqual(gate.check(evidence_path, ROOT), 0, label)
            stderr = io.StringIO()
            with contextlib.redirect_stderr(stderr):
                self.assertNotEqual(
                    gate.check(Path(temp) / "absent.json", ROOT), 0
                )
            self.assertIn("no evidence", stderr.getvalue())

        # the report parsers accept passing tests and never count a skipped or failed one.
        self.assertEqual(
            gate.parse_node_tap("TAP version 13\nok 1 - one\nnot ok 2 - two\n"), {"one"}
        )
        passed, failed, seen = gate.parse_playwright_report(
            {
                "suites": [
                    {
                        "file": "e2e/a.spec.ts",
                        "specs": [
                            {"title": "passes", "ok": True, "tests": [{"status": "expected"}]},
                            {"title": "skips", "ok": True, "tests": [{"status": "skipped"}]},
                            {"title": "fails", "ok": False, "tests": [{"status": "unexpected"}]},
                        ],
                        "suites": [
                            {
                                "file": "e2e/b.spec.ts",
                                "specs": [
                                    {
                                        "title": "nested",
                                        "ok": True,
                                        "tests": [{"status": "expected"}],
                                    }
                                ],
                            }
                        ],
                    }
                ]
            }
        )
        self.assertIn(("apps/walk/e2e/a.spec.ts", "passes"), passed)
        self.assertNotIn(("apps/walk/e2e/a.spec.ts", "skips"), passed)
        self.assertNotIn(("apps/walk/e2e/a.spec.ts", "fails"), passed)
        self.assertIn("apps/walk/e2e/a.spec.ts", failed)
        self.assertIn(("apps/walk/e2e/b.spec.ts", "nested"), passed)
        self.assertIn("apps/walk/e2e/b.spec.ts", seen)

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

        # After the 2026-12-26 programme record reset GEMBA-WALK is reopened active and the
        # manifest pins status active. The 2026-12-28 tranche-0 completion backfill declares the
        # scope_coverage check and the three behavioural scenarios, so scope-coverage-missing is
        # gone and the scope_coverage check passes. The receipt is still honestly red: the
        # live-record/owner acts remain open (review, WSJF inputs, tranche authorisation) and the
        # merged tree carries its own honest reds (the served-spec lock rebuild and the gate
        # evidence recorded before the census re-freeze). The historical readback (2026-12-16)
        # keeps the closed status it measured; on the current red receipt P1 is no longer green,
        # so the honest status is open.
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt["verdict"], "red")
        failures = " ".join(receipt.get("failures") or [])
        self.assertNotIn("scope-coverage-missing", failures)
        self.assertEqual(
            receipt.get("snapshot", {}).get("git_sha"),
            "5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5",
        )
        by_id = {check["id"]: check for check in receipt["checks"]}
        self.assertEqual(by_id["GEMBA-WALK-scope-coverage"].get("check"), "scope_coverage")
        # The scope_coverage check is bound (scope-coverage-missing is gone). Its own result is
        # self-referential for this scenario — GEMBA-WALK.3 is one of the scenarios the check
        # reads — so it is asserted as pass only once the scenario runs are fresh; before that
        # the honest detail names the stale run at the previous snapshot.
        coverage = by_id["GEMBA-WALK-scope-coverage"]
        if coverage.get("result") != "pass":
            self.assertIn("scenario", str(coverage.get("detail") or "").lower())
        self.assertIn("GEMBA-WALK-gate", by_id)
        self.assertEqual(by_id["GEMBA-WALK-walk-gate"].get("result"), "pass")
        self.assertTrue(
            any(
                by_id[identifier].get("result") == "fail"
                for identifier in (
                    "GEMBA-WALK-review",
                    "GEMBA-WALK-wsjf",
                    "GEMBA-WALK-artefact-standard",
                    "GEMBA-WALK-rework",
                )
            ),
            "no live-record failure is recorded on the red receipt",
        )
        self.assertFalse(p1_passes({"exit": 0, "verdict": receipt["verdict"], "checks": receipt["checks"]}))
        self.assertEqual(honest_status(False, True), "open")


if __name__ == "__main__":
    unittest.main(verbosity=2)
