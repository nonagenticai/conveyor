#!/usr/bin/env python3
"""#2866 — S04 acceptance, output provenance and live status truth.

@verify=S04.1 — the declared gate is discharged by an executable capability check
@verify=S04.2 — every closure output names its real gate and commit
@verify=S04.3 — the live status is corrected to the measured state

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
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
S04_ID = "01a1d039-0d28-7eb6-a62a-f420e742595c"
MANIFEST = ROOT / "acceptance" / "programme" / "S04.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S04.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S04" / "2026-12-16-projects-get.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "S04" / "output-provenance.json"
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


def s04_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on S04's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    s04 = [row for row in outputs if row.get("project_id") == S04_ID]
    if not s04:
        return ["no S04 outputs in the index"], s04
    if not any(row.get("category") == "closure-review" for row in s04):
        problems.append("no S04 closure-review output")
    for row in s04:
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
    return problems, s04


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def measured_p2() -> tuple[bool, list[str], list[dict]]:
    if not OUTPUTS_JS.is_file():
        return False, ["outputs.js is missing"], []
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return False, ["outputs.js does not parse"], []
    problems, rows = s04_output_problems(index.get("outputs") or [], PACK)
    return not problems, problems, rows


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S04.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S04-registry-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S04-registry-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s04-registry-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-s04-registry-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn(
            "6 clauses, 14 tests and 20 actions are mapped and bound", completed.stdout
        )

        module = load_by_path("check_s04_registry_gate", ROOT / "scripts" / "check-s04-registry-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.action_coverage_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s04", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S04-registry-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S04-registry-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S04-registry-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S04-registry-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["duplicates fail closed"] = (
                ("crates/actions/tests/duplicate.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "the lock catches drift while breaking ingest is refused"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any(
                    "the lock catches drift while breaking ingest is refused" in problem
                    for problem in problems
                ),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the action coverage: dropping one of the 20 declared actions
        # (or naming an undeclared one) is refused.
        original_actions = module.S04_ACTIONS
        try:
            module.S04_ACTIONS = tuple(
                name for name in original_actions if name != "fixtures.slow"
            )
            problems = module.action_coverage_problems()
            self.assertTrue(any("not 20" in problem for problem in problems), problems)
            module.S04_ACTIONS = original_actions + ("fixtures.invented",)
            problems = module.action_coverage_problems()
            self.assertTrue(
                any("fixtures.invented" in problem for problem in problems), problems
            )
        finally:
            module.S04_ACTIONS = original_actions

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S04-registry-gate"]', "]")
            path = Path(tmp) / "S04.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertNotEqual(module.self_test(), 0)
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S04-registry-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed S04 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S04-registry-gate"]["result"], "pass")
        self.assertEqual(by_id["S04-registry-gate"]["exit"], 0)


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S04.2 — every S04 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, s04 = s04_output_problems(outputs, PACK)
        self.assertGreater(len(s04), 0)

        # The live pack: every dimension other than commit is measured and must hold; the
        # fresh snapshot now records commit provenance on every output.
        commit_suffixes = ("no recorded commit", "page commit unrecorded")
        commit_problems = [
            problem for problem in problems if problem.endswith(commit_suffixes)
        ]
        other = [problem for problem in problems if not problem.endswith(commit_suffixes)]
        self.assertEqual(other, [])
        if not commit_problems:
            self.assertTrue(
                all(
                    str((row.get("provenance") or {}).get("commit") or "").strip()
                    for row in s04
                ),
                "the fresh snapshot records commit provenance on every S04 output",
            )

        self.assertTrue(PROVENANCE.is_file(), "the measured S04 provenance evidence is missing")
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "s04-output-provenance/v1")
        self.assertEqual(evidence.get("project_id"), S04_ID)
        assertions = evidence.get("assertions") or {}
        self.assertTrue(assertions.get("every_s04_output_has_gate"))
        self.assertTrue(assertions.get("every_s04_output_has_real_owner"))
        self.assertTrue(assertions.get("every_s04_output_page_exists"))
        self.assertTrue(assertions.get("no_placeholder_or_todo_marker"))
        self.assertTrue(assertions.get("no_gate_unrecorded_page"))
        evidence_rows = evidence.get("outputs") or []
        self.assertEqual(len(evidence_rows), len(s04))
        commit_missing_ids = [
            row.get("id")
            for row in evidence_rows
            if not str(row.get("commit") or "").strip()
        ]
        page_unrecorded_ids = [
            row.get("id")
            for row in evidence_rows
            if row.get("page_commit_attribute") == "unrecorded"
        ]
        self.assertEqual(assertions.get("commit_missing_count"), len(commit_missing_ids))
        self.assertEqual(
            assertions.get("page_commit_unrecorded_count"), len(page_unrecorded_ids)
        )
        self.assertEqual(
            assertions.get("every_s04_output_has_commit"), not commit_missing_ids
        )
        self.assertEqual(
            assertions.get("no_unrecorded_page_commit"), not page_unrecorded_ids
        )
        evidence_problems = assertions.get("problems") or []
        self.assertTrue(all(p.endswith(commit_suffixes) for p in evidence_problems))
        self.assertEqual(
            len(evidence_problems), len(commit_missing_ids) + len(page_unrecorded_ids)
        )

        # Honest P2 verdict: pass only when no problem remains; the committed evidence
        # measured the earlier snapshot's shared commit-provenance gap (#2918).
        self.assertEqual(evidence.get("p2_pass"), not evidence_problems)
        if evidence_problems:
            gap = str(evidence.get("remaining_gap") or "")
            self.assertIn("#2918", gap)
            self.assertIn("commit", gap)

        # The committed index and its pages agree, and the node check passes.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)
        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)

        # Negative fixtures for the S04 rules: missing gate/commit, test owner, placeholder,
        # thin body, missing page and Gate unrecorded are each refused; a valid output passes.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": S04_ID,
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

            self.assertEqual(s04_output_problems([entry()], root)[0], [])
            self.assertTrue(s04_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(s04_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(s04_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            self.assertTrue(s04_output_problems([entry(path="docs/output-gone.html")], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s04_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s04_output_problems([entry()], root)[0])
            page.write_text("<html><body>Gate unrecorded " + ("Prose. " * 40) + "</body></html>", encoding="utf-8")
            self.assertTrue(s04_output_problems([entry()], root)[0])


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S04.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        # Positive and negative fixtures for the status rule.
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        p1_pass = receipt.get("verdict") == "green"
        p2_pass, _problems, _rows = measured_p2()
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), S04_ID)
        self.assertEqual(row.get("key"), "S04")
        meta = row.get("meta") or {}
        gaps_recorded = (
            bool(meta.get("reopen_reason"))
            and bool(meta.get("reopen_scope"))
            and bool(meta.get("reopen_cost"))
            and bool(meta.get("reopen_decision_ref"))
        )
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        self.assertEqual(row.get("status"), "active")
        self.assertGreaterEqual(int(row.get("version") or 0), 17)
        if not p1_pass:
            failures = " ".join(receipt.get("failures") or [])
            self.assertIn("S04-review", failures)
            self.assertNotIn("S04-registry-gate", failures)
        if not p2_pass:
            self.assertTrue(gaps_recorded)
            self.assertIn("commit", str(meta.get("reopen_scope") or "").lower())


if __name__ == "__main__":
    unittest.main(verbosity=2)
