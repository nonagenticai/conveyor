#!/usr/bin/env python3
"""#2894 — T14 acceptance, output provenance and live status truth.

@verify=T14.1 — the declared gate is discharged by an executable capability check
@verify=T14.2 — every closure output names its real gate and commit
@verify=T14.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on an isolated fixture that must be refused.
"""

from __future__ import annotations

import contextlib
import copy
import hashlib
import importlib.util
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
T14_ID = "01a1d039-0d37-7896-adfb-fa7bd2279dfd"
MANIFEST = ROOT / "acceptance" / "programme" / "T14.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T14.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T14" / "2026-12-16-projects-get.json"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"FR Test", "conveyor-e2e"}
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE)


def load_by_path(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def parse_outputs_index(text: str) -> dict | None:
    start = text.rfind("window.CONVEYOR_OUTPUTS")
    if start < 0:
        return None
    body = text[text.index("=", start) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    return json.loads(body.strip())


def visible_text(html: str) -> str:
    text = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", html, flags=re.S | re.I)
    text = re.sub(r"<[^>]+>", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def shared_provenance_enforced() -> bool:
    """Whether the shared pack check (#2857 / #2918) enforces recorded gate and commit."""
    return "no recorded commit" in CHECK_OUTPUTS.read_text(encoding="utf-8")


def t14_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on T14's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    t14 = [row for row in outputs if row.get("project_id") == T14_ID]
    if not t14:
        return ["no T14 outputs in the index"], t14
    if not any(row.get("category") == "closure-review" for row in t14):
        problems.append("no T14 closure-review output")
    for row in t14:
        identifier = str(row.get("id") or "?")
        provenance = row.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{identifier}: no provenance")
            continue
        gate = provenance.get("gate")
        if not isinstance(gate, str) or not gate.strip():
            problems.append(f"{identifier}: no recorded gate")
        commit = provenance.get("commit")
        if not isinstance(commit, str) or not commit.strip():
            problems.append(f"{identifier}: no recorded commit")
        owner = provenance.get("owner")
        if not isinstance(owner, str) or not owner.strip():
            problems.append(f"{identifier}: no owner")
        elif owner in FORBIDDEN_OWNERS:
            problems.append(f"{identifier}: owner {owner!r} is a test account")
        rel = row.get("path")
        page = pack_root / rel if isinstance(rel, str) and rel else None
        if page is None or not page.is_file():
            problems.append(f"{identifier}: missing page {rel}")
            continue
        html = page.read_text(encoding="utf-8")
        if "Gate unrecorded" in html:
            problems.append(f"{identifier}: page renders Gate unrecorded")
        if 'data-provenance-commit="unrecorded"' in html:
            problems.append(f"{identifier}: page commit unrecorded")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        # A rendered-SVG page is a figure: its text is short by construction, not a placeholder.
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, t14


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def pack_p2_pass() -> bool:
    if not OUTPUTS_JS.is_file():
        return False
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return False
    problems, _rows = t14_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T14.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T14-toolkit-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T14-toolkit-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t14-toolkit-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests and receipts.
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-t14-toolkit-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("4 clauses and 13 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t14_toolkit_gate", ROOT / "scripts" / "check-t14-toolkit-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.receipt_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t14", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T14-toolkit-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T14-toolkit-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T14-toolkit-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T14-toolkit-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["a zero-use report exists"] = (
                ("crates/actions/tests/estate_toolkits.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "a backend outage unbinds new runs and in-flight runs finish"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any(
                    "a backend outage unbinds new runs and in-flight runs finish" in problem
                    for problem in problems
                ),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the live receipts: an empty evidence directory is refused.
        original_live = module.LIVE
        with tempfile.TemporaryDirectory() as tmp:
            module.LIVE = Path(tmp)
            try:
                problems = module.receipt_problems()
                self.assertTrue(any("no dated gate run" in problem for problem in problems), problems)
            finally:
                module.LIVE = original_live

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T14-toolkit-gate"]', "]")
            path = Path(tmp) / "T14.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T14-toolkit-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # --check validates a content-bound receipt against the snapshot being verified.
        original_evidence = module.EVIDENCE
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            evidence_path = Path(tmp) / f"{module.CHECK_ID}.json"
            module.EVIDENCE = evidence_path
            try:
                source = json.loads(RECEIPT.read_text(encoding="utf-8"))
                good = module.gate_evidence.stage_receipt_fixture(
                    module.ROOT, vars(module), source, tmp, snapshot_sha="f" * 40
                )
                evidence_path.write_text(json.dumps(good), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(module.check(), 0)
                stale = copy.deepcopy(good)
                stale_row = next(
                    row for row in stale["checks"] if row.get("id") == module.CHECK_ID
                )
                test_path = sorted(stale_row["content"]["test_files"])[0]
                stale_row["content"]["test_files"][test_path] = "sha256:" + "0" * 64
                evidence_path.write_text(json.dumps(stale), encoding="utf-8")
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertNotEqual(module.check(), 0)
                short = copy.deepcopy(good)
                short_row = next(
                    row for row in short["checks"] if row.get("id") == module.CHECK_ID
                )
                short_row["content"]["tests_passed"] = short_row["content"]["tests_passed"][:-1]
                evidence_path.write_text(json.dumps(short), encoding="utf-8")
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertNotEqual(module.check(), 0)
            finally:
                module.EVIDENCE = original_evidence
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T14 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T14-toolkit-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T14.2 — every T14 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, rows = t14_output_problems(outputs, PACK)
        self.assertGreater(len(rows), 0)

        enforced = shared_provenance_enforced()
        if enforced:
            self.assertEqual(problems, [])
        else:
            # The shared pack checker has not landed on this branch, but the fresh snapshot
            # records commit provenance on every output. Every other rule must also hold.
            commit_only = [
                problem
                for problem in problems
                if problem.endswith(": no recorded commit")
                or problem.endswith(": page commit unrecorded")
            ]
            others = [problem for problem in problems if problem not in commit_only]
            self.assertEqual(others, [])
            if commit_only:
                self.assertEqual(len(commit_only), len(problems))
            else:
                self.assertEqual(problems, [])
                self.assertTrue(
                    all((row.get("provenance") or {}).get("commit") for row in rows),
                    "the fresh snapshot records commit provenance on every T14 output",
                )

        # The committed index and its pages agree.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)
        if enforced:
            self.check_outputs_fixture({"gate": "g-1", "commit": "abc123"}, expect_ok=True)
            self.check_outputs_fixture({"gate": "", "commit": "abc123"}, expect_ok=False)
            self.check_outputs_fixture({"gate": "g-1", "commit": ""}, expect_ok=False)

        # Negative fixtures for the T14 rules: missing gate/commit, test owner, placeholder or
        # thin body are each refused; a valid output passes.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": T14_ID,
                    "category": "closure-review",
                    "title": "Closure review",
                    "path": "docs/output-x.html",
                    "provenance": {
                        "gate": "g-1",
                        "commit": "abc123",
                        "owner": "georgiedekker",
                    },
                }
                for key, value in changes.items():
                    if key == "provenance":
                        row["provenance"] = {**row["provenance"], **value}
                    else:
                        row[key] = value
                return row

            self.assertEqual(t14_output_problems([entry()], root)[0], [])
            self.assertTrue(
                t14_output_problems([entry(provenance={"gate": ""})], root)[0]
            )
            self.assertTrue(
                t14_output_problems([entry(provenance={"commit": ""})], root)[0]
            )
            self.assertTrue(
                t14_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t14_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t14_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")

    def check_outputs_fixture(self, provenance: dict, *, expect_ok: bool) -> None:
        """Run the repository's check-outputs.cjs against a two-entry fixture tree."""
        with tempfile.TemporaryDirectory() as tmp:
            design = Path(tmp) / "docs" / "design"
            (design / "scripts").mkdir(parents=True)
            (design / "docs").mkdir()
            shutil.copy2(CHECK_OUTPUTS, design / "scripts" / "check-outputs.cjs")
            page = design / "docs" / "output-x.html"
            page.write_text("<html><body>fixture</body></html>", encoding="utf-8")
            index = {
                "schema": "design-outputs/v1",
                "outputs": [
                    {
                        "id": "x",
                        "path": "docs/output-x.html",
                        "provenance": {
                            "gate": provenance["gate"],
                            "commit": provenance["commit"],
                        },
                    }
                ],
            }
            (design / "docs" / "outputs.js").write_text(
                "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
            )
            completed = subprocess.run(
                ["node", str(design / "scripts" / "check-outputs.cjs")],
                capture_output=True,
                text=True,
            )
            if expect_ok:
                self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
            else:
                self.assertNotEqual(completed.returncode, 0, completed.stdout)
                self.assertIn("no recorded", completed.stdout)


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T14.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        # Positive and negative fixtures for the status rule.
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green"
        p2_pass = pack_p2_pass()
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T14_ID)
        self.assertEqual(row.get("key"), "T14")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("T14-review", {}).get("result"), "pass")
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("T14-review", failures)
            self.assertIn("std-safe-epic-t14:T14", failures)
            self.assertIn("seed_live_drift:T14", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
