#!/usr/bin/env python3
"""#2889 — T1 acceptance, output provenance and live status truth.

@verify=T1.1 — the declared gate is discharged by an executable capability check
@verify=T1.2 — every closure output names its real gate and commit
@verify=T1.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; the positive paths run on the repository state and
the negative paths on isolated fixtures that must be refused.
"""

from __future__ import annotations

import copy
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
T1_ID = "01a1d039-0d32-7c81-8365-371217d16ef7"
MANIFEST = ROOT / "acceptance" / "programme" / "T1.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T1.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T1" / "2026-12-16-projects-get.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "T1" / "output-provenance.json"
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


def t1_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[str]]:
    """Every problem on T1's published outputs; commit gaps are returned separately."""
    problems: list[str] = []
    missing_commits: list[str] = []
    t1 = [row for row in outputs if row.get("project_id") == T1_ID]
    if not t1:
        return ["no T1 outputs in the index"], []
    if not any(row.get("category") == "closure-review" for row in t1):
        problems.append("no T1 closure-review output")
    for row in t1:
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
        """@verify=T1.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T1-spine-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T1-spine-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t1-spine-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-t1-spine-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("6 clauses", completed.stdout)
        self.assertIn("10 tests", completed.stdout)
        self.assertIn("2 backing manifest checks", completed.stdout)

        module = load_by_path("check_t1_spine_gate", ROOT / "scripts" / "check-t1-spine-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t1", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T1-spine-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T1-spine-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T1-spine-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T1-spine-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (
                ("crates/actions/tests/programme_close.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "a benefit-map edge names its five levels"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("a benefit-map edge names its five levels" in problem for problem in problems),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            # drop the check from the gate_checks list wherever it sits in the list
            text = re.sub(r',\s*"T1-spine-gate"', "", MANIFEST.read_text(encoding="utf-8"), count=1)
            path = Path(tmp) / "T1.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T1-spine-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # --check validates a content-bound receipt against the snapshot being verified.
        original_evidence = module.EVIDENCE
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            data = Path(tmp) / "data"
            data.mkdir()
            snapshot_sha = "e" * 40
            (data / "manifest.json").write_text(
                json.dumps({"git_sha": snapshot_sha, "generated_at": "2026-12-18T00:00:00Z"}),
                encoding="utf-8",
            )
            os.environ["VERIFY_SNAPSHOT"] = str(data)
            evidence_path = Path(tmp) / "T1.json"
            module.EVIDENCE = evidence_path
            try:
                evidence = json.loads(RECEIPT.read_text(encoding="utf-8"))
                binding = module.gate_evidence.binding_payload(
                    module.ROOT, vars(module), check_id=module.CHECK_ID
                )
                row = next(
                    item for item in evidence["checks"] if item.get("id") == "T1-spine-gate"
                )
                row["result"] = "pass"
                row["exit"] = 0
                row.setdefault("stdout", "")
                row.setdefault("stderr", "")
                evidence["snapshot"] = {"git_sha": snapshot_sha, "path": "fixture"}
                row["content"] = {
                    "schema": "gate-content/v1",
                    "check_id": module.CHECK_ID,
                    "script": "scripts/check-t1-spine-gate.py",
                    "filters": binding["filters"],
                    "test_files": binding["test_files"],
                    "source_files": binding["source_files"],
                    "exit": 0,
                    "tests_passed": binding["filters"],
                    "output_digest": module.gate_evidence.output_digest(
                        str(row.get("stdout") or "") + str(row.get("stderr") or "")
                    ),
                    "snapshot": {"git_sha": snapshot_sha},
                }
                evidence_path.write_text(json.dumps(evidence), encoding="utf-8")
                self.assertEqual(module.check(), 0)
                red = copy.deepcopy(evidence)
                for item in red["checks"]:
                    if item.get("id") == "T1-spine-gate":
                        item["result"] = "fail"
                evidence_path.write_text(json.dumps(red), encoding="utf-8")
                self.assertNotEqual(module.check(), 0)
            finally:
                module.EVIDENCE = original_evidence
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T1 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T1-spine-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T1.2 — every T1 output carries its real gate, commit and owner."""
        # Positive and negative fixtures for the T1 output rule.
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
                    "project_id": T1_ID,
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

            self.assertEqual(t1_output_problems([entry()], root), ([], []))
            self.assertEqual(
                len(t1_output_problems([entry(provenance={"commit": ""})], root)[1]), 1
            )
            self.assertTrue(
                t1_output_problems([entry(provenance={"gate": ""})], root)[0]
            )
            self.assertTrue(
                t1_output_problems([entry(provenance={"owner": "FR Test"})], root)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t1_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t1_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")

        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        self.assertTrue(CHECK_OUTPUTS.is_file(), CHECK_OUTPUTS)
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, missing_commits = t1_output_problems(outputs, PACK)
        self.assertEqual(problems, [], "T1 output provenance problems")

        # The measured provenance record must agree with the materialized pack.
        self.assertTrue(PROVENANCE.is_file(), PROVENANCE)
        measured = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(measured.get("schema"), "t1-output-provenance/v1")
        self.assertEqual(measured.get("issue"), 2889)
        self.assertEqual(measured.get("project_id"), T1_ID)
        rows = measured.get("outputs") or []
        actual = sorted(
            (row for row in outputs if row.get("project_id") == T1_ID),
            key=lambda row: str(row.get("id")),
        )
        self.assertEqual(len(rows), len(actual))
        self.assertEqual(len(rows), 36)
        self.assertEqual(sorted(row["id"] for row in rows), sorted(row.get("id") for row in actual))
        assertions = measured.get("assertions") or {}
        self.assertTrue(assertions.get("every_t1_output_has_gate"))
        self.assertTrue(assertions.get("every_t1_output_has_real_owner"))
        self.assertTrue(assertions.get("every_t1_output_page_exists"))
        self.assertTrue(assertions.get("no_placeholder_or_todo_marker"))
        self.assertEqual(assertions.get("problems"), [])
        # Commit provenance: the live pack must record it; evidence measured before the fresh
        # snapshot honestly records the shared gap (#2918) on all rows.
        if missing_commits:
            self.assertFalse(assertions.get("every_t1_output_has_commit"))
            self.assertEqual(sorted(missing_commits), sorted(assertions["missing_commit_ids"]))
            self.assertIn("2918", json.dumps(measured.get("shared_gap") or {}))
        elif not assertions.get("every_t1_output_has_commit"):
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
        """@verify=T1.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
            and bool(assertions.get("every_t1_output_has_gate"))
            and bool(assertions.get("every_t1_output_has_commit"))
            and bool(assertions.get("every_t1_output_has_real_owner"))
            and bool(assertions.get("no_placeholder_or_todo_marker"))
        )
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T1_ID)
        self.assertEqual(row.get("key"), "T1")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("T1-review", {}).get("result"), "pass")
        if not (p1_pass and p2_pass):
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("T1-review", failures)
            # At the fresh snapshot 0233ef455d the honest reds are the fresh data's WSJF gap
            # and the open project_in_unauthorised_tranche:T1 package (artefact-standard and
            # rework); the served-spec lock carries the new actions, so svc-05.4 passes, and
            # the earlier std-safe-epic-t1 and seed_live_drift packages are no longer recorded.
            self.assertIn("project_in_unauthorised_tranche:T1", failures)
            self.assertIn("T1-wsjf", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
