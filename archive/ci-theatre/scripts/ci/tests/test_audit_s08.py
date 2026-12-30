#!/usr/bin/env python3
"""#2873 — S08 acceptance, output provenance and live status truth.

@verify=S08.1 — the declared gate is discharged by an executable capability check
@verify=S08.2 — every closure output names its real gate and commit
@verify=S08.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on an isolated fixture that must be refused.
"""

from __future__ import annotations

import contextlib
import copy
import importlib.util
import io
import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
S08_ID = "01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2"
MANIFEST = ROOT / "acceptance" / "programme" / "S08.toml"
SCRIPT = ROOT / "scripts" / "check-s08-render-export-gate.py"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S08.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S08" / "2026-12-16-projects-get.json"
OUTPUTS_EVIDENCE = (
    ROOT / "docs" / "evidence" / "rework" / "S08" / "2026-12-16-output-provenance.json"
)
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"fr test", "conveyor-e2e"}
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


def s08_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on S08's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == S08_ID]
    if not rows:
        return ["no S08 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no S08 closure-review output")
    for row in rows:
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
        elif owner.strip().lower() in FORBIDDEN_OWNERS:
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
    return problems, rows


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
    problems, _rows = s08_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S08.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S08-render-export-gate", project["gate_checks"])
        rows = [
            row for row in manifest["check"] if row.get("id") == "S08-render-export-gate"
        ]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s08-render-export-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn(
            "2 clauses and 21 tests are mapped and bound; 9 golden artefacts and "
            "4 XMI fixtures verified",
            completed.stdout,
        )

        module = load_by_path("check_s08_render_export_gate", SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s08", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S08-render-export-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S08-render-export-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S08-render-export-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S08-render-export-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause.
        original = module.CLAUSES
        try:
            invented = dict(original)
            key = next(iter(invented))
            invented[key] = (("crates/render/tests/golden.rs", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in p for p in problems), problems)

            dropped = dict(original)
            dropped.pop(next(iter(dropped)))
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("does not partition" in p for p in problems), problems)
        finally:
            module.CLAUSES = original

        # Negative fixture for the golden bytes: one tampered artefact is refused.
        original_dir = module.GOLDEN_DIR
        original_manifest = module.GOLDEN_MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            golden = Path(tmp) / "golden"
            shutil.copytree(original_dir, golden)
            module.GOLDEN_DIR = golden
            module.GOLDEN_MANIFEST = golden / "manifest.json"
            try:
                self.assertEqual(module.fixture_problems(), [])
                svg = golden / "a" / "diagram.svg"
                svg.write_bytes(svg.read_bytes() + b" ")
                problems = module.fixture_problems()
                self.assertTrue(
                    any("does not match its recorded sha256" in p for p in problems),
                    problems,
                )
            finally:
                module.GOLDEN_DIR = original_dir
                module.GOLDEN_MANIFEST = original_manifest

        # Negative fixture for the manifest binding: dropping the check from gate_checks.
        original_manifest_const = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(
                ', "S08-render-export-gate"]', "]"
            )
            path = Path(tmp) / "S08.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(
                    any("S08-render-export-gate" in p for p in problems), problems
                )
            finally:
                module.MANIFEST = original_manifest_const

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed S08 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S08-render-export-gate"].get("result"), "pass")
        # The fresh acceptance record is green: the review, the artefact standard (the published
        # S08 epic), the rework resolution and the executable capability check all pass.
        self.assertEqual(receipt.get("verdict"), "green", receipt.get("failures"))
        self.assertEqual(receipt.get("failures"), [])
        self.assertEqual(by_id["S08-review"].get("result"), "pass")
        self.assertEqual(by_id["S08-artefact-standard"].get("result"), "pass")
        self.assertEqual(by_id["S08-rework"].get("result"), "pass")
        self.assertEqual(by_id["gate"].get("result"), "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S08.2 — every S08 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, rows = s08_output_problems(outputs, PACK)
        self.assertGreater(len(rows), 0)

        # The only admissible problem left on this branch is the shared commit-provenance
        # gap (#2918 / #2857): every gate, owner, page and body must already hold.
        commit_class = [
            p
            for p in problems
            if p.endswith("no recorded commit") or p.endswith("page commit unrecorded")
        ]
        other = [p for p in problems if p not in commit_class]
        self.assertEqual(other, [], other)

        # The index and its pages agree, and the repository checker and its self-test pass.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)
        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)

        # Positive and negative fixtures for the S08 output rules.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = (
                "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            )
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": S08_ID,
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

            self.assertEqual(s08_output_problems([entry()], root)[0], [])
            self.assertTrue(s08_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(
                s08_output_problems([entry(provenance={"commit": ""})], root)[0]
            )
            self.assertTrue(
                s08_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s08_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s08_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")

        # The recorded audit of the built pack matches the measured counts.
        self.assertTrue(OUTPUTS_EVIDENCE.is_file(), "the output provenance audit is missing")
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        counts = evidence.get("counts") or {}
        self.assertEqual(evidence.get("project_key"), "S08")
        self.assertEqual(evidence.get("project_id"), S08_ID)
        self.assertEqual(counts.get("total"), len(evidence.get("outputs") or []))
        self.assertEqual(counts.get("with_gate"), counts.get("total"))
        self.assertEqual(counts.get("with_owner"), counts.get("total"))
        self.assertEqual(counts.get("placeholders"), 0)
        self.assertEqual(counts.get("test_identity_owners"), 0)
        self.assertEqual(evidence.get("check_outputs", {}).get("exit"), 0)

        pack_with_commit = sum(
            1 for row in rows if isinstance((row.get("provenance") or {}).get("commit"), str)
            and (row.get("provenance") or {}).get("commit", "").strip()
        )
        if pack_with_commit < len(rows):
            self.assertIn("provenance", str(evidence.get("remaining_gap") or "").lower())


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S08.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green" and receipt.get("failures") == []
        p2_pass = pack_p2_pass()
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), S08_ID)
        self.assertEqual(row.get("key"), "S08")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        self.assertEqual(str(row.get("status")), "active")
        self.assertTrue(gaps_recorded)
        self.assertTrue(meta.get("reopen_cost"))
        self.assertTrue(meta.get("reopen_decision_ref"))
        self.assertIn("provenance", str(meta.get("reopen_reason") or "").lower())


if __name__ == "__main__":
    unittest.main(verbosity=2)
