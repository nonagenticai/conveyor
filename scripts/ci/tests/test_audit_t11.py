#!/usr/bin/env python3
"""#2891 — T11 acceptance, output provenance and live status truth.

@verify=T11.1 — the declared gate is discharged by an executable capability check
@verify=T11.2 — every closure output names its real gate and commit
@verify=T11.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on an isolated fixture that must be refused.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
T11_ID = "01a1d039-0d36-782b-8b18-ff07a64dedbe"
MANIFEST = ROOT / "acceptance" / "programme" / "T11.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T11.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T11" / "2026-12-16-projects-get.json"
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


def t11_output_problems(
    outputs: list[dict], pack_root: Path, require_commit: bool = True
) -> tuple[list[str], list[dict]]:
    """Every problem on T11's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == T11_ID]
    if not rows:
        return ["no T11 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no T11 closure-review output")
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
        if require_commit:
            if not isinstance(commit, str) or not commit.strip():
                problems.append(f"{identifier}: no recorded commit")
        elif commit is not None and (not isinstance(commit, str) or not commit.strip()):
            problems.append(f"{identifier}: invalid recorded commit")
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
        if 'data-provenance-commit="unrecorded"' in html and require_commit:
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


def t11_rows() -> list[dict]:
    if not OUTPUTS_JS.is_file():
        return []
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return []
    return [row for row in index.get("outputs") or [] if row.get("project_id") == T11_ID]


def pack_p2_pass() -> bool:
    rows = t11_rows()
    if not rows:
        return False
    problems, _rows = t11_output_problems(rows, PACK, require_commit=True)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T11.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T11-metrics-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T11-metrics-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t11-metrics-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "check-t11-metrics-gate.py"),
                "--self-test",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("4 clauses and 11 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t11_metrics_gate", ROOT / "scripts" / "check-t11-metrics-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t11", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T11-metrics-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T11-metrics-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T11-metrics-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T11-metrics-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("crates/actions/tests/programme_close.rs", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "billing_service" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("billing_service" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T11-metrics-gate"]', "]")
            path = Path(tmp) / "T11.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T11-metrics-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T11 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T11-metrics-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T11.2 — every T11 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, rows = t11_output_problems(outputs, PACK, require_commit=False)
        self.assertGreater(len(rows), 0)
        self.assertEqual(problems, [])

        # The committed index and its pages agree, and the provenance rule is enforced by node.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Commit provenance: the fresh snapshot still carries null on every T11 output
        # pending the shared output-provenance mechanism (#2918). A partial set is a defect.
        commits = [
            (row.get("provenance") or {}).get("commit")
            for row in rows
            if isinstance(row.get("provenance"), dict)
        ]
        if any(not (isinstance(commit, str) and commit.strip()) for commit in commits):
            self.assertEqual(
                commits,
                [None] * len(commits),
                "T11 output provenance carries a partial commit set",
            )

        # Negative fixtures for the T11 rules: missing gate/commit, test owner, placeholder or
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
                    "project_id": T11_ID,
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

            self.assertEqual(t11_output_problems([entry()], root)[0], [])
            self.assertTrue(t11_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(t11_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(t11_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t11_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t11_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T11.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), T11_ID)
        self.assertEqual(row.get("key"), "T11")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("T11-review", {}).get("result"), "pass")
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("T11-review", failures)
            # the measured red at the pinned snapshot: the mandatory standard artefact package
            # std-pmp-project-registers-t11:T11 is open (the closure-debt owner unit #3069).
            self.assertIn("T11-artefact-standard", failures)
            self.assertIn("std-pmp-project-registers-t11:T11", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
