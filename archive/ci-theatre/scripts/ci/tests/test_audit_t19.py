#!/usr/bin/env python3
"""#2899 — T19 acceptance, output provenance and live status truth.

@verify=T19.1 — the declared gate is discharged by an executable capability check
@verify=T19.2 — every closure output names its real gate and commit
@verify=T19.3 — the live status is corrected to the measured state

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
import os

ROOT = Path(__file__).resolve().parents[3]
T19_ID = "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1"
MANIFEST = ROOT / "acceptance" / "programme" / "T19.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T19.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T19" / "2026-12-16-projects-get.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "T19" / "output-provenance.json"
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


def t19_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on T19's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    t19 = [row for row in outputs if row.get("project_id") == T19_ID]
    if not t19:
        return ["no T19 outputs in the index"], t19
    if not any(row.get("category") == "closure-review" for row in t19):
        problems.append("no T19 closure-review output")
    for row in t19:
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
    return problems, t19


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
    problems, _rows = t19_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T19.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T19-meeting-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T19-meeting-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t19-meeting-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-t19-meeting-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("10 clauses and 22 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t19_meeting_gate", ROOT / "scripts" / "check-t19-meeting-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.structural_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t19", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T19-meeting-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T19-meeting-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T19-meeting-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T19-meeting-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (
                ("crates/api/tests/meetings_policy.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "requested the gate" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("requested the gate" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the P4 structural invariant: removing the requester exclusion
        # from close_item's source is refused.
        original_root = module.ROOT
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            store = root / "crates" / "store" / "src"
            store.mkdir(parents=True)
            (store / "meetings.rs").write_text(
                "record_meeting_decisions_tx ty.evidence_minimum evidence_count(&gate.meta) "
                '"outcome_required" "agenda item(s) have no outcome" let self_approval_allowed = false;',
                encoding="utf-8",
            )
            module.ROOT = root
            try:
                problems = module.store_problems()
                self.assertTrue(any("P4" in problem for problem in problems), problems)
            finally:
                module.ROOT = original_root

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T19-meeting-gate"]', "]")
            path = Path(tmp) / "T19.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T19-meeting-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # --check validates a content-bound receipt against the snapshot being verified.
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            module = load_by_path(
                "check_t19_meeting_gate_check",
                ROOT / "scripts" / "check-t19-meeting-gate.py",
            )
            good = module.gate_evidence.stage_receipt_fixture(
                module.ROOT,
                vars(module),
                json.loads(RECEIPT.read_text(encoding="utf-8")),
                tmp,
                snapshot_sha="f" * 40,
            )
            evidence_path = Path(tmp) / "T19.json"
            evidence_path.write_text(json.dumps(good), encoding="utf-8")
            try:
                check = subprocess.run(
                    [
                        sys.executable,
                        "-I",
                        str(ROOT / "scripts" / "check-t19-meeting-gate.py"),
                        "--check",
                        "--evidence",
                        str(evidence_path),
                    ],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(check.returncode, 0, check.stderr)
            finally:
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot
        self.assertTrue(RECEIPT.is_file(), "the refreshed T19 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {item.get("id"): item for item in receipt.get("checks", [])}
        self.assertEqual(by_id["T19-meeting-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T19.2 — every T19 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, t19 = t19_output_problems(outputs, PACK)
        self.assertGreater(len(t19), 0)
        # Content clauses hold on the real pack: gate, owner, page body, no placeholder and no
        # thin page. The raw snapshot commit is the shared-mechanism gap tracked below.
        commit_markers = (": no recorded commit", ": page commit unrecorded")
        content_gaps = [
            problem for problem in problems if not problem.endswith(commit_markers)
        ]
        self.assertEqual(content_gaps, [])
        commit_gaps = [problem for problem in problems if problem.endswith(commit_markers)]

        # The committed index and its pages agree, and the provenance rule is enforced by node.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # The provenance evidence records the measured state; a missing commit is the shared
        # output-provenance gap (#2918) recorded on the reopened live row, never hidden.
        self.assertTrue(PROVENANCE.is_file(), "the T19 output-provenance evidence is missing")
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        assertions = evidence.get("assertions") or {}
        self.assertTrue(assertions.get("every_t19_output_has_gate"))
        self.assertTrue(assertions.get("every_t19_output_has_real_owner"))
        self.assertTrue(assertions.get("every_t19_output_page_exists"))
        self.assertTrue(assertions.get("no_gate_unrecorded_page"))
        self.assertTrue(assertions.get("no_placeholder_or_todo_marker"))
        self.assertTrue(assertions.get("no_thin_body"))
        self.assertTrue(assertions.get("every_t19_output_has_commit_after_manifest_normalisation"))
        if commit_gaps:
            self.assertFalse(assertions.get("raw_snapshot_every_t19_output_has_commit"))
            readback = json.loads(READBACK.read_text(encoding="utf-8"))
            row = readback.get("project", readback)
            meta = row.get("meta") or {}
            self.assertEqual(row.get("status"), "active")
            self.assertIn("provenance.commit=null", meta.get("reopen_reason", ""))
        elif not assertions.get("raw_snapshot_every_t19_output_has_commit"):
            # The committed evidence measured the earlier snapshot's raw gap; the fresh
            # snapshot now records commit provenance on every T19 output.
            self.assertEqual(
                sorted(evidence.get("raw_outputs_without_commit") or []),
                sorted(row.get("id") for row in t19),
            )

        # Negative fixtures for the T19 rules: missing gate/commit, test owner, placeholder or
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
                    "project_id": T19_ID,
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

            self.assertEqual(t19_output_problems([entry()], root)[0], [])
            self.assertTrue(t19_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(t19_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(t19_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t19_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t19_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T19.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), T19_ID)
        self.assertEqual(row.get("key"), "T19")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("T19-review", {}).get("result"), "pass")
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("T19-review", failures)
            self.assertIn("std-safe-epic-t19:T19", failures)
            self.assertIn("seed_live_drift:T19", failures)
        if not p2_pass:
            self.assertIn("provenance.commit", meta.get("reopen_reason", ""))


if __name__ == "__main__":
    unittest.main(verbosity=2)
