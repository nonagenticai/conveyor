#!/usr/bin/env python3
"""Content-bound clause-gate evidence checks (issue #2961 P3, owner decision D3).

Proves, for T16, T2, T4 and GEMBA-WALK:

* the manifest gate check invokes the script's ``--check`` path (never ``--self-test``);
* ``--check`` compares content-bound digests and run results: matching digests pass
  regardless of ``commit`` (``0*40`` or an old sha), a changed test-file digest or
  tested-source digest fails, and wrong filters/tests_passed/exit/output_digest, a
  missing run class or missing evidence fail with a clear message;
* each script exposes a ``--run`` mode;
* ``scripts/verify-project.py`` fails the project gate (red) on missing or stale
  evidence and passes (green) on valid content-bound evidence, through a fixture
  manifest and fixture snapshot (never the real snapshot).

Run: python3 -I scripts/ci/tests/test_gate_evidence.py
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import shlex
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

GATES = {
    "T16": {
        "manifest": ROOT / "acceptance" / "programme" / "T16.toml",
        "script": ROOT / "scripts" / "check-t16-sop-gate.py",
        "check_id": "T16-sop-gate",
        "evidence": "T16-sop-gate.json",
    },
    "T2": {
        "manifest": ROOT / "acceptance" / "programme" / "T2.toml",
        "script": ROOT / "scripts" / "check-t2-decision-ladder-gate.py",
        "check_id": "T2-decision-ladder-gate",
        "evidence": "T2-gate.json",
    },
    "T4": {
        "manifest": ROOT / "acceptance" / "programme" / "T4.toml",
        "script": ROOT / "scripts" / "check-t4-coach-gate.py",
        "check_id": "T4-coach-gate",
        "evidence": "T4-coach-gate.json",
    },
    "GEMBA-WALK": {
        "manifest": ROOT / "acceptance" / "programme" / "GEMBA-WALK.toml",
        "script": ROOT / "scripts" / "check-gemba-walk-gate.py",
        "check_id": "GEMBA-WALK-gate",
        "evidence": "GEMBA-WALK-gate.json",
    },
}


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def load_gates() -> dict[str, object]:
    return {
        "T16": load_module("t16_gate_evidence_test", GATES["T16"]["script"]),
        "T2": load_module("t2_gate_evidence_test", GATES["T2"]["script"]),
        "T4": load_module("t4_gate_evidence_test", GATES["T4"]["script"]),
        "GEMBA-WALK": load_module(
            "gemba_gate_evidence_test", GATES["GEMBA-WALK"]["script"]
        ),
    }


def check_gate(module, evidence_path: Path) -> int:
    if hasattr(module, "REFS"):
        return module.check(evidence_path, ROOT)
    return module.check(evidence_path)


def valid_evidence(key: str, module) -> dict:
    if key == "T16":
        return {
            "schema": "gate-evidence/v1",
            "slice": "T16",
            "commit": "0" * 40,
            "filters": list(module.TESTS),
            "exit": 0,
            "tests_passed": list(module.TESTS),
            "test_files": module.test_file_digests(),
            "source_files": module.source_file_digests(),
            "output_digest": "sha256:" + "a" * 64,
        }
    if key == "T2":
        return {
            "schema": "gate-evidence/v1",
            "slice": "T2",
            "commit": "0" * 40,
            "filters": list(module.REFS),
            "exit": 0,
            "tests_passed": list(module.REFS),
            "test_files": module.test_file_digests(ROOT),
            "source_files": module.source_file_digests(ROOT),
            "output_digest": "sha256:" + "a" * 64,
        }
    if key == "T4":
        return {
            "schema": "gate-evidence/v1",
            "slice": "T4",
            "commit": "0" * 40,
            "filters": list(module.TESTS),
            "exit": 0,
            "tests_passed": list(module.TESTS),
            "test_files": module.test_file_digests(),
            "source_files": module.source_file_digests(),
            "output_digest": "sha256:" + "a" * 64,
        }
    return {
        "schema": "gate-evidence/v1",
        "slice": "GEMBA-WALK",
        "gate": "walk",
        "commit": "0" * 40,
        "filters": list(module.REFS),
        "exit": 0,
        "tests_passed": list(module.REFS),
        "test_files": module.test_file_digests(ROOT),
        "source_files": module.source_file_digests(ROOT),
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
            "deployed_oidc": {
                "exit": 0,
                "base_url": "https://game.nonagentic.ai",
                "output_digest": "sha256:" + "f" * 64,
                "report_digest": "sha256:" + "1" * 64,
            },
        },
        "output_digest": "sha256:" + "a" * 64,
    }


class ManifestBinding(unittest.TestCase):
    def test_every_gate_manifest_invokes_check_not_self_test(self) -> None:
        for key, gate in GATES.items():
            manifest = tomllib.loads(gate["manifest"].read_text(encoding="utf-8"))
            self.assertIn(gate["check_id"], manifest["project"]["gate_checks"], key)
            rows = [
                row
                for row in manifest.get("check", [])
                if row.get("id") == gate["check_id"]
            ]
            self.assertEqual(len(rows), 1, key)
            command = str(rows[0].get("command", ""))
            self.assertEqual(rows[0].get("kind"), "command", key)
            self.assertIn(gate["script"].name, command, key)
            self.assertIn("--check", command, key)
            self.assertNotIn("--self-test", command, key)

    def test_every_gate_script_exposes_run_and_check_modes(self) -> None:
        for key, gate in GATES.items():
            completed = subprocess.run(
                [sys.executable, "-I", str(gate["script"]), "--help"],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertEqual(completed.returncode, 0, key + completed.stderr)
            self.assertIn("--check", completed.stdout, key)
            self.assertIn("--run", completed.stdout, key)

    def test_missing_evidence_is_exit_one_with_a_clear_message(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            missing = Path(tmp) / "missing.json"
            for key, gate in GATES.items():
                completed = subprocess.run(
                    [
                        sys.executable,
                        "-I",
                        str(gate["script"]),
                        "--check",
                        "--evidence",
                        str(missing),
                    ],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(completed.returncode, 1, key + completed.stdout)
                self.assertIn("no evidence", completed.stderr, key)


class ContentBoundCheck(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.gates = load_gates()

    def test_valid_evidence_passes_regardless_of_commit(self) -> None:
        for key, module in self.gates.items():
            evidence = valid_evidence(key, module)
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp) / GATES[key]["evidence"]
                path.write_text(json.dumps(evidence), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(check_gate(module, path), 0, key)
                old = dict(evidence, commit="deadbeef" * 5)
                path.write_text(json.dumps(old), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(check_gate(module, path), 0, key)

    def test_stale_test_or_source_digest_is_refused(self) -> None:
        for key, module in self.gates.items():
            evidence = valid_evidence(key, module)
            test_key = next(iter(evidence["test_files"]))
            source_key = next(iter(evidence["source_files"]))
            negatives = {
                "test file": {
                    **evidence,
                    "test_files": {
                        **evidence["test_files"],
                        test_key: "sha256:" + "0" * 64,
                    },
                },
                "source file": {
                    **evidence,
                    "source_files": {
                        **evidence["source_files"],
                        source_key: "sha256:" + "1" * 64,
                    },
                },
            }
            for label, broken in negatives.items():
                with tempfile.TemporaryDirectory() as tmp:
                    path = Path(tmp) / GATES[key]["evidence"]
                    path.write_text(json.dumps(broken), encoding="utf-8")
                    with contextlib.redirect_stderr(io.StringIO()):
                        self.assertEqual(check_gate(module, path), 1, f"{key} {label}")

    def test_wrong_run_fields_are_refused(self) -> None:
        for key, module in self.gates.items():
            evidence = valid_evidence(key, module)
            filters = evidence["filters"]
            negatives = {
                "filters": {**evidence, "filters": filters[:-1]},
                "tests_passed": {**evidence, "tests_passed": filters[:-1]},
                "exit": {**evidence, "exit": 1},
                "output_digest": {**evidence, "output_digest": "not-a-digest"},
                "schema": {**evidence, "schema": "gate-evidence/v0"},
            }
            for label, broken in negatives.items():
                with tempfile.TemporaryDirectory() as tmp:
                    path = Path(tmp) / GATES[key]["evidence"]
                    path.write_text(json.dumps(broken), encoding="utf-8")
                    with contextlib.redirect_stderr(io.StringIO()):
                        self.assertEqual(check_gate(module, path), 1, f"{key} {label}")

    def test_corrupt_evidence_is_refused(self) -> None:
        for key, module in self.gates.items():
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp) / GATES[key]["evidence"]
                path.write_text("{not json", encoding="utf-8")
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertEqual(check_gate(module, path), 1, key)

    def test_gemba_runs_cover_all_four_classes_and_deployed_perf(self) -> None:
        module = self.gates["GEMBA-WALK"]
        evidence = valid_evidence("GEMBA-WALK", module)
        self.assertEqual(len(module.REFS), 59)
        self.assertIn(
            "apps/walk/e2e/deployed/perf.spec.ts::the shell and entrance stay within 250 KB gzip",
            module.REFS,
        )
        self.assertIn(
            "apps/walk/e2e/deployed/full-matrix.spec.ts", module.REFS
        )
        for needed in (
            "apps/walk/e2e/deployed/perf.spec.ts",
            "apps/walk/e2e/deployed/full-matrix.spec.ts",
            "scripts/ci/tests/walk_coverage.sh",
            "scripts/ci/walk-gate-decision.sh",
        ):
            self.assertIn(needed, evidence["test_files"])
        for needed in (
            "apps/walk/src/forms/schema.js",
            "apps/walk/src/api/idempotency.js",
            "docs/evidence/walk-census.json",
        ):
            self.assertIn(needed, evidence["source_files"])
        runs = evidence["runs"]
        for label, broken_runs in {
            "missing deployed": {
                k: v for k, v in runs.items() if k != "deployed_oidc"
            },
            "failed deployed": {
                **runs,
                "deployed_oidc": {**runs["deployed_oidc"], "exit": 1},
            },
            "no base_url": {
                **runs,
                "deployed_oidc": {**runs["deployed_oidc"], "base_url": ""},
            },
            "no report digest": {
                **runs,
                "playwright": {**runs["playwright"], "report_digest": None},
            },
            "nonzero shell": {
                **runs,
                "shell": {
                    **runs["shell"],
                    "statuses": {"scripts/ci/tests/walk_coverage.sh": 1},
                },
            },
        }.items():
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp) / "GEMBA-WALK-gate.json"
                path.write_text(
                    json.dumps({**evidence, "runs": broken_runs}), encoding="utf-8"
                )
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertEqual(module.check(path, ROOT), 1, label)


class VerifyProjectIntegration(unittest.TestCase):
    """verify-project.py fails/stales/passes the project gate on fixture evidence."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.verify_project = load_module(
            "verify_project_gate_evidence", ROOT / "scripts" / "verify-project.py"
        )
        cls.gates = load_gates()

    def fixture(self, base: Path, command: str) -> tuple[Path, Path]:
        data = base / "data"
        data.mkdir(parents=True)
        (base / "docs").mkdir(parents=True)
        (data / "programme.json").write_text(
            json.dumps(
                {"projects": [{"key": "FIXTURE", "id": "p1", "status": "active", "meta": {}}]}
            ),
            encoding="utf-8",
        )
        for name in ("architecture", "work", "msp", "artefacts"):
            (data / f"{name}.json").write_text("{}", encoding="utf-8")
        (data / "manifest.json").write_text(
            json.dumps(
                {
                    "git_sha": "a" * 40,
                    "generated_at": "2026-12-17T00:00:00+00:00",
                }
            ),
            encoding="utf-8",
        )
        (base / "docs" / "outputs.js").write_text(
            'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
        )
        manifest = base / "FIXTURE.toml"
        manifest.write_text(
            "[project]\n"
            'key = "FIXTURE"\n'
            'name = "gate evidence fixture"\n'
            'gate = "the fixture gate is discharged by content-bound evidence"\n'
            'gate_checks = ["FIXTURE-gate"]\n\n'
            "[[check]]\n"
            'id = "FIXTURE-gate"\n'
            'kind = "command"\n'
            'severity = "P0"\n'
            'description = "the clause gate validates content-bound evidence"\n'
            f"command = {json.dumps(command)}\n",
            encoding="utf-8",
        )
        return data, manifest

    def test_missing_stale_and_valid_evidence_through_verify_project(self) -> None:
        for key, gate in GATES.items():
            module = self.gates[key]
            valid = valid_evidence(key, module)
            with tempfile.TemporaryDirectory() as tmp:
                base = Path(tmp)
                gate_evidence = base / gate["evidence"]
                command = (
                    f"python3 -I scripts/{gate['script'].name} --check "
                    f"--evidence {shlex.quote(str(gate_evidence))}"
                )
                data, manifest = self.fixture(base, command)
                receipt_dir = base / "receipts"

                # Missing evidence -> the check command exits 1 and the gate is red.
                receipt = self.verify_project.run_project(
                    "FIXTURE", data, manifest, receipt_dir, quiet=True
                )
                self.assertEqual(receipt["verdict"], "red", key)
                by_id = {c["id"]: c for c in receipt["checks"]}
                self.assertEqual(by_id["FIXTURE-gate"]["result"], "fail", key)
                self.assertEqual(by_id["gate"]["result"], "fail", key)
                self.assertIn("FIXTURE-gate", " ".join(receipt["failures"]), key)

                # Stale evidence (a changed source digest) -> red.
                source_key = next(iter(valid["source_files"]))
                stale = {
                    **valid,
                    "source_files": {
                        **valid["source_files"],
                        source_key: "sha256:" + "9" * 64,
                    },
                }
                gate_evidence.write_text(json.dumps(stale), encoding="utf-8")
                receipt = self.verify_project.run_project(
                    "FIXTURE", data, manifest, receipt_dir, quiet=True
                )
                self.assertEqual(receipt["verdict"], "red", key + " stale")
                by_id = {c["id"]: c for c in receipt["checks"]}
                self.assertEqual(by_id["FIXTURE-gate"]["result"], "fail", key)

                # Valid content-bound evidence (recorded at an unrelated commit) -> green.
                gate_evidence.write_text(json.dumps(valid), encoding="utf-8")
                receipt = self.verify_project.run_project(
                    "FIXTURE", data, manifest, receipt_dir, quiet=True
                )
                self.assertEqual(receipt["verdict"], "green", key + " valid")
                by_id = {c["id"]: c for c in receipt["checks"]}
                self.assertEqual(by_id["FIXTURE-gate"]["result"], "pass", key)
                self.assertEqual(by_id["gate"]["result"], "pass", key)
                self.assertEqual(receipt["failures"], [], key)


if __name__ == "__main__":
    unittest.main(verbosity=2)
