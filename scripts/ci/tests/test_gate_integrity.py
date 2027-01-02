#!/usr/bin/env python3
# @verify=T0-GATE.1 @verify=T0-GATE.2 @verify=T0-GATE.3
"""Acceptance gates certify only executable proof (issue #3130, T0-GATE.1–3).

T0-GATE.1 — a gate refuses an ignored mapped test (Rust ``#[ignore]`` and JS/TS skips).
T0-GATE.2 — a receipt is bound to the tested content and snapshot.
T0-GATE.3 — the T0, T1 and T11 manifests carry the SPEC_V2 §12 criterion and map every
            clause to existing named tests.

Run: python3 -I scripts/ci/tests/test_gate_integrity.py
Route one scenario: python3 -I scripts/ci/tests/test_gate_integrity.py T0-GATE.1
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EVIDENCE_LIB = ROOT / "scripts" / "ci" / "gate_evidence.py"
SPEC = ROOT / "docs" / "SPEC_V2.md"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


def sha256(path: Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def spec_criteria() -> dict[str, str]:
    """The SPEC_V2 §12 criterion cell for T0, T1 and T11."""
    rows: dict[str, str] = {}
    for line in SPEC.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| **"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 3:
            continue
        key = cells[0].strip("*").strip()
        if key in {"T0", "T1", "T11"}:
            rows[key] = cells[2]
    return rows


class IgnoredMappedTests(unittest.TestCase):
    SCENARIOS = ("T0-GATE.1",)

    def test_rust_ignored_mapped_test_is_refused(self) -> None:
        lib = load_module("gate_evidence_ignored_rust", EVIDENCE_LIB)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / "crates" / "actions" / "tests" / "fixture.rs"
            path.parent.mkdir(parents=True)
            path.write_text(
                "#[tokio::test]\n"
                '#[ignore = "needs a real endpoint"]\n'
                "async fn an_ignored_case() {}\n\n"
                "#[ignore]\n"
                "#[test]\n"
                "fn attribute_order_case() {}\n\n"
                "#[test]\n"
                '#[ignore = "between"]\n'
                "async fn between_attributes_case() {}\n\n"
                '#[test] #[ignore = "same line"] fn same_line_case() {}\n\n'
                '#[test] #[ignore] fn inline_case() {}\n\n'
                "#[test]\n"
                "fn live_case() {}\n",
                encoding="utf-8",
            )
            ignored = {
                "crates/actions/tests/fixture.rs::an_ignored_case",
                "crates/actions/tests/fixture.rs::attribute_order_case",
                "crates/actions/tests/fixture.rs::between_attributes_case",
                "crates/actions/tests/fixture.rs::same_line_case",
                "crates/actions/tests/fixture.rs::inline_case",
            }
            problems = lib.ignored_test_problems(root, sorted(ignored))
            joined = "\n".join(problems)
            for ref in sorted(ignored):
                path_part, name = ref.split("::", 1)
                self.assertIn(path_part, joined)
                self.assertIn(name, joined)
            self.assertFalse(
                any("live_case" in problem for problem in problems),
                problems,
            )

    def test_js_skipped_mapped_test_is_refused(self) -> None:
        lib = load_module("gate_evidence_ignored_js", EVIDENCE_LIB)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / "apps" / "web" / "e2e" / "example.spec.ts"
            path.parent.mkdir(parents=True)
            path.write_text(
                "test('live case', async () => {});\n"
                "test.skip('skipped case', async () => {});\n"
                'it.skip("it skipped", async () => {});\n'
                "describe.skip('describe skipped', () => {});\n"
                "xit('xit case', async () => {});\n"
                "fit('fit case', async () => {});\n"
                "test.only('only case', async () => {});\n"
                "it.only('it only case', async () => {});\n",
                encoding="utf-8",
            )
            skipped = {
                "test.skip": "skipped case",
                "it.skip": "it skipped",
                "describe.skip": "describe skipped",
                "xit": "xit case",
                "fit": "fit case",
                "test.only": "only case",
                "it.only": "it only case",
            }
            refs = [f"apps/web/e2e/example.spec.ts::{title}" for title in skipped.values()]
            refs.append("apps/web/e2e/example.spec.ts::live case")
            problems = lib.ignored_test_problems(root, refs)
            joined = "\n".join(problems)
            for title in skipped.values():
                self.assertIn("apps/web/e2e/example.spec.ts", joined)
                self.assertIn(title, joined)
            self.assertFalse(any("live case" in problem for problem in problems), problems)

    def test_real_gates_refuse_their_ignored_mapped_tests(self) -> None:
        # T13's wire tests are un-ignored by #3133, S16's live inference test is bound
        # hermetically (#3133) and S17's deployment-gated live sandbox test is bound to its
        # hermetic proofs (#4494), so no real gate maps an #[ignore]d test. The refusal is
        # proven directly on the sandbox_live ref and on an S17 gate that re-maps it.
        lib = load_module("gate_evidence_sandbox_refusal", EVIDENCE_LIB)
        ref = (
            "apps/server/tests/sandbox_live.rs::"
            "the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes"
        )
        problems = lib.ignored_test_problems(ROOT, [ref])
        self.assertTrue(problems, "an ignored mapped test must be refused")
        self.assertIn("apps/server/tests/sandbox_live.rs", problems[0])
        self.assertIn("the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes", problems[0])

        # S16 and S17 no longer map an #[ignore]d live test; their hermetic mappings pass.
        for key, script in (
            ("S16", ROOT / "scripts" / "check-s16-ledger-gate.py"),
            ("S17", ROOT / "scripts" / "check-s17-benchmark-gate.py"),
        ):
            completed = subprocess.run(
                [sys.executable, "-I", str(script), "--self-test"],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertEqual(
                completed.returncode, 0, f"{key} hermetic mapping: {completed.stdout}{completed.stderr}"
            )

        # Negative fixture: re-mapping the ignored live test into the S17 gate is refused by name.
        module = load_module(
            "check_s17_gate_ignored", ROOT / "scripts" / "check-s17-benchmark-gate.py"
        )
        original = module.CLAUSES
        try:
            clause = next(iter(original))
            module.CLAUSES = {
                **original,
                clause: original[clause]
                + (("apps/server/tests/sandbox_live.rs", "the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes"),),
            }
            problems = module.mapping_problems()
            self.assertTrue(
                any(
                    "the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes" in problem
                    for problem in problems
                ),
                problems,
            )
        finally:
            module.CLAUSES = original


class ReceiptBinding(unittest.TestCase):
    SCENARIOS = (
        "T0-GATE.2",
        "gate-digest-req.1",
        "gate-digest-req.2",
        "gate-digest-req.3",
    )

    def setUp(self) -> None:
        self.lib = load_module("gate_evidence_receipt", EVIDENCE_LIB)
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        test_file = self.root / "tests" / "case.rs"
        source_file = self.root / "src" / "lib.rs"
        test_file.parent.mkdir(parents=True)
        source_file.parent.mkdir(parents=True)
        test_file.write_text("fn case() {}\n", encoding="utf-8")
        source_file.write_text("pub fn value() {}\n", encoding="utf-8")
        self.test_files = {"tests/case.rs": sha256(test_file)}
        self.source_files = {"src/lib.rs": sha256(source_file)}
        self.filters = ["tests/case.rs::case"]
        self.snapshot_sha = "a" * 40

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def valid_row(self, **overrides) -> dict:
        stdout = overrides.pop("stdout", "ok\n")
        stderr = overrides.pop("stderr", "")
        content = overrides.pop("content", None)
        if content is None:
            content = {
                "schema": "gate-content/v1",
                "check_id": "FIXTURE-gate",
                "script": "scripts/check-fixture-gate.py",
                "filters": list(self.filters),
                "test_files": dict(self.test_files),
                "source_files": dict(self.source_files),
                "exit": 0,
                "tests_passed": list(self.filters),
                "output_digest": self.lib.output_digest(stdout + stderr),
                "snapshot": {"git_sha": self.snapshot_sha, "generated_at": "2026-12-18T00:00:00Z"},
            }
            for key, value in overrides.items():
                if key in content:
                    content[key] = value
                else:
                    content[key] = value
        row = {
            "id": "FIXTURE-gate",
            "kind": "command",
            "result": "pass",
            "exit": 0,
            "stdout": stdout,
            "stderr": stderr,
            "content": content,
        }
        row.update(overrides)
        return row

    def check_row(self, row: dict, snapshot_sha: str | None = None) -> list[str]:
        return self.lib.content_block_problems(
            row,
            filters=self.filters,
            test_files=self.test_files,
            source_files=self.source_files,
            expected_snapshot_sha=snapshot_sha if snapshot_sha is not None else self.snapshot_sha,
        )

    def test_content_binding_refuses_changed_digests_and_wrong_fields(self) -> None:
        self.assertEqual(self.check_row(self.valid_row()), [])

        test_path = "tests/case.rs"
        source_path = "src/lib.rs"
        negatives = {
            "test file": self.valid_row(
                content={
                    **self.valid_row()["content"],
                    "test_files": {test_path: "sha256:" + "0" * 64},
                }
            ),
            "source file": self.valid_row(
                content={
                    **self.valid_row()["content"],
                    "source_files": {source_path: "sha256:" + "1" * 64},
                }
            ),
            "filters": self.valid_row(
                content={**self.valid_row()["content"], "filters": self.filters[:-1]}
            ),
            "exit": self.valid_row(
                content={**self.valid_row()["content"], "exit": 1}
            ),
            "tests_passed": self.valid_row(
                content={**self.valid_row()["content"], "tests_passed": []}
            ),
            "output_digest": self.valid_row(
                content={**self.valid_row()["content"], "output_digest": "sha256:" + "2" * 64}
            ),
            "missing content": self.valid_row(content=None, _missing=True),
            "snapshot": self.valid_row(
                content={
                    **self.valid_row()["content"],
                    "snapshot": {"git_sha": "c" * 40},
                }
            ),
        }
        # A row without a content block at all must be refused.
        row_without_content = self.valid_row()
        row_without_content.pop("content")
        for label, broken in negatives.items():
            if label == "missing content":
                broken = row_without_content
            problems = self.check_row(broken)
            self.assertTrue(problems, f"{label} was not refused")
        # Messages are clear about the mutated field for the digest cases.
        self.assertTrue(any("test file" in p.lower() for p in self.check_row(negatives["test file"])))
        self.assertTrue(any("source" in p.lower() for p in self.check_row(negatives["source file"])))

    def test_missing_fields_are_refused(self) -> None:
        content = self.valid_row()["content"]
        for field in (
            "filters",
            "test_files",
            "source_files",
            "exit",
            "tests_passed",
            "output_digest",
            "snapshot",
        ):
            broken = {**content}
            broken.pop(field)
            row = self.valid_row()
            row["content"] = broken
            self.assertTrue(self.check_row(row), f"missing {field} was not refused")

    def test_gate_digest_req_1_row_without_recorded_output_is_refused(self) -> None:
        """@verify=gate-digest-req.1 — a digest no output was recorded for cannot be falsified."""
        fabricated = "sha256:" + "a" * 64
        row = self.valid_row(
            content={**self.valid_row()["content"], "output_digest": fabricated}
        )
        del row["stdout"]
        del row["stderr"]
        problems = self.check_row(row)
        self.assertTrue(
            problems, "a fabricated digest on a row with no recorded output was accepted"
        )
        self.assertTrue(
            any("stdout/stderr" in problem for problem in problems),
            f"the refusal does not name the missing recorded output: {problems}",
        )

    def test_gate_digest_req_2_recorded_output_is_compared_not_excused(self) -> None:
        """@verify=gate-digest-req.2 — the mismatch refusal survives the new absence rule."""
        fabricated = "sha256:" + "a" * 64
        row = self.valid_row(
            stdout="recorded output\n",
            content={**self.valid_row()["content"], "output_digest": fabricated},
        )
        problems = self.check_row(row)
        self.assertTrue(problems, "a fabricated digest was accepted")
        self.assertTrue(
            any("does not match the recorded command output" in problem for problem in problems),
            f"the refusal names a mismatch, not a missing output: {problems}",
        )
        self.assertFalse(
            any("stdout/stderr" in problem for problem in problems),
            f"recorded output was reported as missing: {problems}",
        )

    def test_gate_digest_req_3_a_genuinely_recorded_row_still_validates(self) -> None:
        """@verify=gate-digest-req.3 — the strengthened check breaks no genuine receipt."""
        self.assertEqual(self.check_row(self.valid_row()), [])
        self.assertEqual(
            self.check_row(self.valid_row(stdout="", stderr="")),
            [],
            "a genuinely silent command (both keys present, digest of the empty output) was refused",
        )

    def test_snapshot_freshness_refuses_older_or_different_snapshot(self) -> None:
        snapshot_dir = self.root / "snapshot" / "data"
        snapshot_dir.mkdir(parents=True)
        current = "b" * 40
        (snapshot_dir / "manifest.json").write_text(
            json.dumps({"git_sha": current, "generated_at": "2026-12-18T00:00:00Z"}),
            encoding="utf-8",
        )
        receipt = {
            "snapshot": {"git_sha": self.snapshot_sha, "generated_at": "2026-12-16T00:00:00Z"},
            "checks": [self.valid_row()],
        }
        previous = os.environ.get("VERIFY_SNAPSHOT")
        os.environ["VERIFY_SNAPSHOT"] = str(snapshot_dir)
        try:
            problems = self.lib.snapshot_freshness_problems(receipt, self.root)
            self.assertTrue(problems)
            joined = "\n".join(problems)
            self.assertIn(self.snapshot_sha, joined)
            self.assertIn(current, joined)
            fresh = {"snapshot": {"git_sha": current}, "checks": receipt["checks"]}
            self.assertEqual(self.lib.snapshot_freshness_problems(fresh, self.root), [])
        finally:
            if previous is None:
                os.environ.pop("VERIFY_SNAPSHOT", None)
            else:
                os.environ["VERIFY_SNAPSHOT"] = previous

    def test_gate_check_refuses_stale_and_rewritten_content(self) -> None:
        gate = ROOT / "scripts" / "check-t1-spine-gate.py"
        binding_done = subprocess.run(
            [sys.executable, "-I", str(gate), "--binding"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(binding_done.returncode, 0, binding_done.stderr)
        binding = json.loads(binding_done.stdout)
        self.assertTrue(binding.get("filters"))
        self.assertTrue(binding.get("test_files"))

        snapshot_dir = self.root / "snapshot" / "data"
        snapshot_dir.mkdir(parents=True)
        current = "b" * 40
        (snapshot_dir / "manifest.json").write_text(
            json.dumps({"git_sha": current, "generated_at": "2026-12-18T00:00:00Z"}),
            encoding="utf-8",
        )

        def receipt(snapshot_sha: str, test_files: dict, stdout: str = "ok\n") -> dict:
            content = {
                "schema": "gate-content/v1",
                "check_id": "T1-spine-gate",
                "script": "scripts/check-t1-spine-gate.py",
                "filters": list(binding["filters"]),
                "test_files": dict(test_files),
                "source_files": dict(binding.get("source_files") or {}),
                "exit": 0,
                "tests_passed": list(binding["filters"]),
                "output_digest": self.lib.output_digest(stdout),
                "snapshot": {"git_sha": snapshot_sha},
            }
            return {
                "schema": "project-acceptance/v1",
                "project": "T1",
                "snapshot": {"git_sha": snapshot_sha, "path": "fixture"},
                "checks": [
                    {
                        "id": "T1-spine-gate",
                        "kind": "command",
                        "result": "pass",
                        "exit": 0,
                        "stdout": stdout,
                        "stderr": "",
                        "content": content,
                    }
                ],
                "failures": [],
                "verdict": "green",
            }

        previous = os.environ.get("VERIFY_SNAPSHOT")
        os.environ["VERIFY_SNAPSHOT"] = str(snapshot_dir)
        try:
            stale_path = self.root / "stale.json"
            stale_path.write_text(
                json.dumps(receipt(self.snapshot_sha, binding["test_files"])),
                encoding="utf-8",
            )
            stale = subprocess.run(
                [
                    sys.executable,
                    "-I",
                    str(gate),
                    "--check",
                    "--evidence",
                    str(stale_path),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(stale.returncode, 0)
            self.assertIn("snapshot", (stale.stdout + stale.stderr).lower())

            tampered_files = dict(binding["test_files"])
            first_path = sorted(tampered_files)[0]
            tampered_files[first_path] = "sha256:" + "0" * 64
            tampered_path = self.root / "tampered.json"
            tampered_path.write_text(
                json.dumps(receipt(current, tampered_files)), encoding="utf-8"
            )
            tampered = subprocess.run(
                [
                    sys.executable,
                    "-I",
                    str(gate),
                    "--check",
                    "--evidence",
                    str(tampered_path),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(tampered.returncode, 0)
            self.assertIn("test file", (tampered.stdout + tampered.stderr).lower())

            fresh_path = self.root / "fresh.json"
            fresh_path.write_text(
                json.dumps(receipt(current, binding["test_files"])), encoding="utf-8"
            )
            fresh = subprocess.run(
                [
                    sys.executable,
                    "-I",
                    str(gate),
                    "--check",
                    "--evidence",
                    str(fresh_path),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertEqual(fresh.returncode, 0, fresh.stdout + fresh.stderr)
        finally:
            if previous is None:
                os.environ.pop("VERIFY_SNAPSHOT", None)
            else:
                os.environ["VERIFY_SNAPSHOT"] = previous

    def test_verify_project_records_the_content_block(self) -> None:
        verify_project = load_module(
            "verify_project_gate_content", ROOT / "scripts" / "verify-project.py"
        )
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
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
            snapshot_sha = "d" * 40
            (data / "manifest.json").write_text(
                json.dumps({"git_sha": snapshot_sha, "generated_at": "2026-12-18T00:00:00Z"}),
                encoding="utf-8",
            )
            (base / "docs" / "outputs.js").write_text(
                'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
            )
            manifest = base / "FIXTURE.toml"
            manifest.write_text(
                "[project]\n"
                'key = "FIXTURE"\n'
                'evidence_class = "document"\n'
                'name = "content binding fixture"\n'
                'gate = "the fixture gate is discharged by content-bound evidence"\n'
                'gate_checks = ["FIXTURE-gate"]\n\n'
                "[[check]]\n"
                'id = "FIXTURE-gate"\n'
                'kind = "command"\n'
                'severity = "P0"\n'
                'description = "the clause gate validates content-bound evidence"\n'
                'command = "python3 -I scripts/check-t1-spine-gate.py --self-test"\n',
                encoding="utf-8",
            )
            receipt = verify_project.run_project(
                "FIXTURE", data, manifest, base / "receipts", quiet=True
            )
            self.assertEqual(receipt["verdict"], "green", receipt.get("failures"))
            row = next(c for c in receipt["checks"] if c["id"] == "FIXTURE-gate")
            self.assertIn("content", row)
            content = row["content"]
            self.assertEqual(content["schema"], "gate-content/v1")
            self.assertTrue(content["filters"])
            self.assertTrue(content["test_files"])
            self.assertEqual(content["exit"], 0)
            self.assertEqual(content["tests_passed"], content["filters"])
            self.assertEqual(content["snapshot"]["git_sha"], snapshot_sha)
            self.assertRegex(content["output_digest"], r"^sha256:[0-9a-f]{64}$")


class AcceptanceBinding(unittest.TestCase):
    SCENARIOS = ("T0-GATE.3",)

    def test_platform_pin_refuses_mismatch(self) -> None:
        pins_path = ROOT / "docs" / "evidence" / "rework" / "PLATFORM" / "test-pins.json"
        pins = json.loads(pins_path.read_text(encoding="utf-8"))
        gate_sha = hashlib.sha256(
            (ROOT / "scripts" / "ci" / "tests" / "gate_text.sh").read_bytes()
        ).hexdigest()
        self.assertEqual(pins["files"]["scripts/ci/tests/gate_text.sh"], gate_sha)
        module = load_module(
            "platform_pin_integrity", ROOT / "scripts" / "check-platform-standing-gate.py"
        )
        original_pins = module.PINS
        with tempfile.TemporaryDirectory() as tmp:
            mutated = json.loads(json.dumps(pins))
            mutated["files"]["scripts/ci/tests/gate_text.sh"] = "0" * 64
            path = Path(tmp) / "pins.json"
            path.write_text(json.dumps(mutated), encoding="utf-8")
            module.PINS = path
            try:
                problems = module.pin_problems()
            finally:
                module.PINS = original_pins
        self.assertTrue(any("gate_text.sh" in problem for problem in problems), problems)

    def test_t0_t1_t11_manifests_equal_spec_and_map_every_clause(self) -> None:
        criteria = spec_criteria()
        self.assertEqual(set(criteria), {"T0", "T1", "T11"})
        gates = {
            "T0": (
                ROOT / "acceptance" / "programme" / "T0.toml",
                ROOT / "scripts" / "check-t0-ad-gate.py",
            ),
            "T1": (
                ROOT / "acceptance" / "programme" / "T1.toml",
                ROOT / "scripts" / "check-t1-spine-gate.py",
            ),
            "T11": (
                ROOT / "acceptance" / "programme" / "T11.toml",
                ROOT / "scripts" / "check-t11-metrics-gate.py",
            ),
        }
        for key, (manifest_path, script) in gates.items():
            manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
            gate_text = manifest["project"]["gate"]
            self.assertEqual(gate_text, criteria[key], f"{key} gate must equal SPEC_V2 §12")
            clauses = [part.strip() for part in gate_text.split(";") if part.strip()]
            module = load_module(f"binding_{key.lower()}", script)
            self.assertEqual(
                module.manifest_clauses(),
                clauses,
                f"{key} manifest_clauses() must equal the SPEC gate's split clauses",
            )
            self.assertEqual(
                list(module.CLAUSES),
                clauses,
                f"{key} CLAUSES keys must equal the SPEC gate's split clauses",
            )
            self.assertEqual(module.mapping_problems(), [], f"{key} mapping must be whole")
            for clause, entries in module.CLAUSES.items():
                self.assertTrue(entries, f"{key} clause {clause!r} maps to no test")
                for path, name in entries:
                    file_path = ROOT / path
                    self.assertTrue(file_path.is_file(), f"{key}: {path} is missing")
                    self.assertRegex(
                        file_path.read_text(encoding="utf-8"),
                        rf"\bfn\s+{re.escape(name)}\s*\(",
                        f"{key}: {path} defines no test {name}",
                    )


def main(argv: list[str]) -> int:
    classes = (IgnoredMappedTests, ReceiptBinding, AcceptanceBinding)
    if not argv:
        unittest.main(argv=[sys.argv[0]], verbosity=2)
        return 0
    known = {scenario for cls in classes for scenario in cls.SCENARIOS}
    requested = set(argv)
    unknown = sorted(requested - known)
    if unknown:
        print(
            "test_gate_integrity: unknown scenario id(s): " + ", ".join(unknown),
            file=sys.stderr,
        )
        return 2
    loader = unittest.TestLoader()
    suite = unittest.TestSuite()
    for cls in classes:
        if requested & set(cls.SCENARIOS):
            suite.addTests(loader.loadTestsFromTestCase(cls))
    if suite.countTestCases() == 0:
        print("test_gate_integrity: no test selected", file=sys.stderr)
        return 2
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
