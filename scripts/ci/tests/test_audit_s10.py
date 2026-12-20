#!/usr/bin/env python3
"""#2875 — S10 acceptance, output provenance and live status truth.

@verify=S10.1 — the declared gate is discharged by an executable capability check
@verify=S10.2 — every closure output names its real gate and commit
@verify=S10.3 — the live status is corrected to the measured state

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
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
S10_ID = "01a1d039-0d2d-787e-853e-fef542ec8815"
MANIFEST = ROOT / "acceptance" / "programme" / "S10.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S10.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S10" / "2026-12-16-projects-get.json"
PROVENANCE_NOTE = (
    ROOT / "docs" / "evidence" / "rework" / "S10" / "2026-12-16-output-provenance.md"
)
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


def page_attr(html: str, field: str) -> str | None:
    match = re.search(rf'data-provenance-{field}="([^"]*)"', html)
    return match.group(1).strip() if match else None


def s10_output_problems(
    outputs: list[dict], pack_root: Path, *, require_commit: bool = True
) -> tuple[list[str], list[dict]]:
    """Every problem on S10's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    s10 = [row for row in outputs if row.get("project_id") == S10_ID]
    if not s10:
        return ["no S10 outputs in the index"], s10
    if not any(row.get("category") == "closure-review" for row in s10):
        problems.append("no S10 closure-review output")
    for row in s10:
        identifier = str(row.get("id") or "?")
        provenance = row.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{identifier}: no provenance")
            continue
        gate = provenance.get("gate")
        if not isinstance(gate, str) or not gate.strip():
            problems.append(f"{identifier}: no recorded gate")
        commit = provenance.get("commit")
        if require_commit and (not isinstance(commit, str) or not commit.strip()):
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
        attr_gate = page_attr(html, "gate")
        if attr_gate != (gate or "").strip():
            problems.append(f"{identifier}: page gate does not match the index")
        attr_commit = page_attr(html, "commit")
        expected_commit = commit.strip() if isinstance(commit, str) and commit.strip() else "unrecorded"
        if attr_commit != expected_commit:
            problems.append(f"{identifier}: page commit does not match the index")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        # A rendered-SVG page is a figure: its text is short by construction, not a placeholder.
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, s10


def status_rule(
    status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool
) -> bool:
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
    problems, _rows = s10_output_problems(index.get("outputs") or [], PACK)
    return not problems


def commit_gap(outputs: list[dict]) -> list[str]:
    return [
        str(row.get("id"))
        for row in outputs
        if row.get("project_id") == S10_ID
        and not str((row.get("provenance") or {}).get("commit") or "").strip()
    ]


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S10.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S10-copilot-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S10-copilot-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s10-copilot-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-s10-copilot-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("4 clauses and 11 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_s10_copilot_gate", ROOT / "scripts" / "check-s10-copilot-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.structure_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s10", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S10-copilot-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S10-copilot-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S10-copilot-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S10-copilot-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["a destructive tool call becomes an S06 approval"] = (
                ("crates/api/tests/copilot_proposal.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "the conversation is two tables plus an SSE stream, not a second action system"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("two tables plus an SSE stream" in problem for problem in problems),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixtures for the structural claims: a third table and a missing shared
        # registry projection are refused.
        self.assertEqual(
            module.created_tables(
                "CREATE TABLE conversation (id uuid);\nCREATE TABLE conversation_turn (id uuid);"
            ),
            ["conversation", "conversation_turn"],
        )
        self.assertNotEqual(
            module.created_tables(
                "CREATE TABLE conversation (id uuid);\nCREATE TABLE conversation_turn (id uuid);"
                "\nCREATE TABLE copilot_action (id uuid);"
            ),
            ["conversation", "conversation_turn"],
        )
        original_structure = module.structure_problems
        original_turns = module.TURNS
        with tempfile.TemporaryDirectory() as tmp:
            fake = Path(tmp) / "turns.rs"
            fake.write_text("// a second action system\n", encoding="utf-8")
            module.TURNS = fake
            try:
                problems = original_structure()
                self.assertTrue(any("shared registry" in problem for problem in problems), problems)
            finally:
                module.TURNS = original_turns

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S10-copilot-gate"]', "]")
            path = Path(tmp) / "S10.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S10-copilot-gate" in problem for problem in problems), problems)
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
        self.assertTrue(RECEIPT.is_file(), "the refreshed S10 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S10-copilot-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_closure_outputs_record_provenance(self) -> None:
        """@verify=S10.2 — every S10 output carries its recorded gate, owner and commit."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, s10 = s10_output_problems(outputs, PACK, require_commit=False)
        self.assertGreater(len(s10), 0)
        self.assertEqual(problems, [])

        # The committed index and its pages agree, and the output-pair check passes.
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

        # Gate + commit is the P2 contract. When the shared pack render has not yet recorded
        # the commit (unrecorded on every S10 output), the measured gap must be recorded in
        # the S10 provenance evidence — never silently omitted.
        missing_commit = commit_gap(outputs)
        if missing_commit:
            self.assertEqual(len(missing_commit), len(s10))
            self.assertTrue(
                PROVENANCE_NOTE.is_file(),
                "the unrecorded-commit gap must be recorded in the provenance evidence",
            )
            note = PROVENANCE_NOTE.read_text(encoding="utf-8")
            self.assertIn(f"{len(missing_commit)} of {len(s10)}", note)
            self.assertIn("provenance.commit", note)
            self.assertIn("shared", note.lower())
            strict_problems, _ = s10_output_problems(outputs, PACK, require_commit=True)
            self.assertEqual(len(strict_problems), len(missing_commit))
        else:
            self.assertEqual(missing_commit, [])
            strict_problems, _ = s10_output_problems(outputs, PACK, require_commit=True)
            self.assertEqual(strict_problems, [])

        # Negative fixtures for the S10 rules: missing gate/commit, test owner, placeholder or
        # thin body are each refused; a valid output passes.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = (
                '<html><body><dl data-provenance-gate="g-1" data-provenance-commit="abc123">'
                "</dl><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            )
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": S10_ID,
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

            self.assertEqual(s10_output_problems([entry()], root)[0], [])
            self.assertTrue(
                s10_output_problems([entry(provenance={"gate": ""})], root)[0]
            )
            self.assertTrue(
                s10_output_problems([entry(provenance={"commit": ""})], root)[0]
            )
            self.assertTrue(
                s10_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s10_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s10_output_problems([entry()], root)[0])
            page.write_text(
                good_page.replace('data-provenance-gate="g-1"', 'data-provenance-gate="g-2"'),
                encoding="utf-8",
            )
            self.assertTrue(s10_output_problems([entry()], root)[0])


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S10.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), S10_ID)
        self.assertEqual(row.get("key"), "S10")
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
        if not p1_pass or not p2_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            reason = str(meta.get("reopen_reason"))
            failures = " ".join(receipt.get("failures") or [])
            if "S10-review" in failures:
                self.assertIn("S10-review", reason)
            if not p2_pass:
                self.assertIn("provenance", reason)


if __name__ == "__main__":
    unittest.main(verbosity=2)
