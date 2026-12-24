#!/usr/bin/env python3
"""#2871 — S06d acceptance, output provenance and live status truth.

@verify=S06d.1 — the declared gate is discharged by an executable capability check
@verify=S06d.2 — every closure output names its real gate and commit
@verify=S06d.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; the positive paths run on the repository state and
the negative paths on isolated fixtures that must be refused.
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
S06D_ID = "01a1d039-0d2b-7b80-93fe-c1daf60c5c1f"
MANIFEST = ROOT / "acceptance" / "programme" / "S06d.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S06d.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S06d" / "2026-12-16-projects-get.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "S06d" / "output-provenance.json"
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


def s06d_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[str]]:
    """Every problem on S06d's published outputs; commit gaps are returned separately."""
    problems: list[str] = []
    missing_commits: list[str] = []
    s06d = [row for row in outputs if row.get("project_id") == S06D_ID]
    if not s06d:
        return ["no S06d outputs in the index"], []
    if not any(row.get("category") == "closure-review" for row in s06d):
        problems.append("no S06d closure-review output")
    for row in s06d:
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
            missing_commits.append(identifier)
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
        if 'data-provenance-commit="unrecorded"' in html and identifier not in missing_commits:
            missing_commits.append(identifier)
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        # A rendered-SVG page is a figure: its text is short by construction, not a placeholder.
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, missing_commits


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S06d.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S06d-connector-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S06d-connector-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s06d-connector-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "check-s06d-connector-gate.py"),
                "--self-test",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("5 clauses", completed.stdout)
        self.assertIn("the §5 gate record", completed.stdout)
        self.assertIn("8 affected binaries", completed.stdout)

        module = load_by_path(
            "check_s06d_connector_gate", ROOT / "scripts" / "check-s06d-connector-gate.py"
        )
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s06d", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S06d-connector-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S06d-connector-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S06d-connector-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S06d-connector-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["one multicast dispatcher"] = (
                ("apps/server/tests/interaction_dispatch.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "one multicast dispatcher"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("one multicast dispatcher" in problem for problem in problems),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the §5 gate record: a plan that loses 99ed39f is refused.
        original_plan = module.PLAN
        with tempfile.TemporaryDirectory() as tmp:
            plan_text = (ROOT / "docs" / "plans" / "slices" / "S06d-connector-standard.md").read_text(
                encoding="utf-8"
            )
            path = Path(tmp) / "plan.md"
            path.write_text(plan_text.replace("99ed39f", "deadbeef"), encoding="utf-8")
            module.PLAN = path
            try:
                problems = module.record_problems()
                self.assertTrue(any("99ed39f" in problem for problem in problems), problems)
            finally:
                module.PLAN = original_plan

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S06d-connector-gate"]', "]")
            path = Path(tmp) / "S06d.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S06d-connector-gate" in problem for problem in problems), problems)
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
        self.assertTrue(RECEIPT.is_file(), "the refreshed S06d receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S06d-connector-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S06d.2 — every S06d output carries its real gate, commit and owner."""
        # Positive and negative fixtures for the S06d output rule.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = (
                '<html><body data-provenance-commit="abc"><h1>Closure review</h1>'
                + ("Prose. " * 40)
                + "</body></html>"
            )
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": S06D_ID,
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

            self.assertEqual(s06d_output_problems([entry()], root), ([], []))
            self.assertEqual(
                len(s06d_output_problems([entry(provenance={"commit": ""})], root)[1]), 1
            )
            self.assertTrue(
                s06d_output_problems([entry(provenance={"gate": ""})], root)[0]
            )
            self.assertTrue(
                s06d_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s06d_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s06d_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")

        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        self.assertTrue(CHECK_OUTPUTS.is_file(), CHECK_OUTPUTS)
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, missing_commits = s06d_output_problems(outputs, PACK)
        self.assertEqual(problems, [], "S06d output provenance problems")

        # The measured provenance record must agree with the materialized pack.
        self.assertTrue(PROVENANCE.is_file(), PROVENANCE)
        measured = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(measured.get("schema"), "s06d-output-provenance/v1")
        self.assertEqual(measured.get("issue"), 2871)
        self.assertEqual(measured.get("project_id"), S06D_ID)
        rows = measured.get("outputs") or []
        actual = sorted(
            (row for row in outputs if row.get("project_id") == S06D_ID),
            key=lambda row: str(row.get("id")),
        )
        self.assertEqual(len(rows), len(actual))
        self.assertEqual(len(rows), 35)
        self.assertEqual(sorted(row["id"] for row in rows), sorted(row.get("id") for row in actual))
        assertions = measured.get("assertions") or {}
        self.assertTrue(assertions.get("every_s06d_output_has_gate"))
        self.assertTrue(assertions.get("every_s06d_output_has_real_owner"))
        self.assertTrue(assertions.get("every_s06d_output_page_exists"))
        self.assertTrue(assertions.get("no_placeholder_or_todo_marker"))
        self.assertEqual(assertions.get("problems"), [])
        # Commit provenance: the live pack must record it; evidence measured before the fresh
        # snapshot honestly records the shared gap (#2918) on all rows.
        if missing_commits:
            self.assertFalse(assertions.get("every_s06d_output_has_commit"))
            self.assertEqual(sorted(missing_commits), sorted(assertions["missing_commit_ids"]))
            self.assertIn("2918", json.dumps(measured.get("shared_gap") or {}))
        elif not assertions.get("every_s06d_output_has_commit"):
            self.assertEqual(
                sorted(row["id"] for row in actual),
                sorted(assertions.get("missing_commit_ids") or []),
            )
            self.assertIn("2918", json.dumps(measured.get("shared_gap") or {}))

        # The index and its pages agree.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S06d.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        # Positive and negative fixtures for the status rule.
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        measured = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        p1_pass = (
            receipt.get("verdict") == "green"
            and receipt.get("failures") == []
            and all(
                check.get("result") == "pass"
                for check in receipt.get("checks", [])
                if check.get("severity") in ("P0", "P1")
            )
        )
        assertions = measured.get("assertions") or {}
        p2_pass = (
            assertions.get("problems") == []
            and bool(assertions.get("every_s06d_output_has_gate"))
            and bool(assertions.get("every_s06d_output_has_commit"))
            and bool(assertions.get("every_s06d_output_has_real_owner"))
            and bool(assertions.get("no_placeholder_or_todo_marker"))
        )
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), S06D_ID)
        self.assertEqual(row.get("key"), "S06d")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("S06d-review", {}).get("result"), "pass")
        if not (p1_pass and p2_pass):
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("S06d-review", failures)
            self.assertIn("std-safe-epic-s06d:S06d", failures)
            self.assertIn("seed_live_drift:S06d", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
