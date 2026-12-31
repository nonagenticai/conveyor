#!/usr/bin/env python3
"""#2892 — T12 acceptance, output provenance and live status truth.

@verify=T12.1 — the declared gate is discharged by an executable capability check
@verify=T12.2 — every closure output names its real gate and commit
@verify=T12.3 — the live status is corrected to the measured state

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
import os

ROOT = Path(__file__).resolve().parents[3]
T12_ID = "01a1d039-0d36-7de8-891c-4d3dcf110cf5"
MANIFEST = ROOT / "acceptance" / "programme" / "T12.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T12.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "T12" / "output-provenance.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T12" / "2026-12-20-closure" / "projects-get.json"
STATUS_NOTE = ROOT / "docs" / "evidence" / "rework" / "T12" / "2026-12-20-closure" / "evidence.md"
REVIEW_REPAIR = ROOT / "docs" / "evidence" / "rework" / "T12" / "review-repair.md"
GATE_SCRIPT = ROOT / "scripts" / "check-t12-loop-gate.py"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"FR Test", "conveyor-e2e"}
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON|lorem ipsum)\b", re.I)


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


def output_problems(outputs: list[dict], pages: dict[str, str]) -> list[str]:
    """P2's pure rule: recorded gate + commit, real owner and substantive page content."""
    problems: list[str] = []
    for entry in outputs:
        identifier = str(entry.get("id") or "?")
        provenance = entry.get("provenance") or {}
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
        html = pages.get(identifier)
        if html is None:
            problems.append(f"{identifier}: missing page")
            continue
        if "Gate unrecorded" in html:
            problems.append(f"{identifier}: page renders Gate unrecorded")
        if 'data-provenance-commit="unrecorded"' in html:
            problems.append(f"{identifier}: page commit unrecorded")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        if "rendered svg" not in str(entry.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems


def closure_allowed(p1_pass: bool, p2_pass: bool) -> bool:
    """P3's rule: a project may read closed only when P1 and P2 both pass."""
    return bool(p1_pass and p2_pass)


class DeclaredGateTests(unittest.TestCase):
    def test_t12_1_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T12.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T12-loop-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T12-loop-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t12-loop-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn(
            "3 clauses, 12 tests mapped and bound, 2 open acceptance items recorded",
            completed.stdout,
        )

        module = load_by_path("check_t12_loop_gate", GATE_SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        manifest_now = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        self.assertEqual(manifest_now["project"]["acceptance_open"], list(module.OPEN_ITEMS))
        self.assertEqual(len(module.OPEN_ITEMS), 2)
        self.assertTrue(
            all("#3136" not in item and "#3134" not in item for item in module.OPEN_ITEMS),
            module.OPEN_ITEMS,
        )

        # Positive verify-project fixture: the gate is discharged when every gate_check passes;
        # negative: losing or failing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t12", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T12-loop-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T12-loop-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T12-loop-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T12-loop-gate", problem)

        # Negative fixtures for the mapping: an invented test and a dropped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("apps/server/tests/organisation_loop.rs", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "baselined" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("baselined" in problem for problem in problems), problems)
        finally:
            module.CLAUSES = original

        # Negative fixture for the recorded open acceptance: dropping or rewriting a residual is
        # refused, and so is a gate that no longer records the measured residual.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            manifest_text = MANIFEST.read_text(encoding="utf-8")
            path = Path(tmp) / "T12.toml"
            path.write_text(
                manifest_text.replace("withdrawn 10.0 h baseline", "corrected baseline"),
                encoding="utf-8",
            )
            module.MANIFEST = path
            try:
                problems = module.mapping_problems()
                self.assertTrue(any("acceptance_open" in problem for problem in problems), problems)
                self.assertFalse(
                    any("#3134" in problem for problem in problems),
                    "the residual fixture must not depend on a closed carrier",
                )
            finally:
                module.MANIFEST = original_manifest
            path.write_text(
                manifest_text.replace(
                    "the delivered rollback receipt docs/evidence/t6/production-deploy-rollback.json exercises",
                    "the rollback exercise is discharged; the receipt exercises",
                ),
                encoding="utf-8",
            )
            module.MANIFEST = path
            try:
                problems = module.mapping_problems()
                self.assertTrue(any("missing from the gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T12-loop-gate"]', "]")
            path = Path(tmp) / "T12.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T12-loop-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # --check validates a content-bound receipt against the snapshot being verified.
        original_evidence = module.EVIDENCE
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            evidence_path = Path(tmp) / "T12.json"
            module.EVIDENCE = evidence_path
            try:
                good = module.gate_evidence.stage_receipt_fixture(
                    module.ROOT,
                    vars(module),
                    {"checks": [{"id": "T12-loop-gate", "result": "pass"}]},
                    tmp,
                    snapshot_sha="f" * 40,
                )
                evidence_path.write_text(json.dumps(good), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(module.check(), 0)
                bad = copy.deepcopy(good)
                bad["checks"][0]["result"] = "fail"
                evidence_path.write_text(json.dumps(bad), encoding="utf-8")
                self.assertNotEqual(module.check(), 0)
            finally:
                module.EVIDENCE = original_evidence
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        # The committed receipt is honestly red: the manifest declares open acceptance items
        # while the capability check (T12-loop-gate) itself still passes.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T12 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("verdict"), "red")
        self.assertTrue(
            any("acceptance-open" in str(failure) for failure in receipt.get("failures", [])),
            receipt.get("failures"),
        )
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T12-loop-gate"]["result"], "pass")
        # T12 was reopened active on 2026-12-20 (issue #3132): the project check passes on the
        # active row, while the open acceptance and the 2026-12-30 record's WSJF, product,
        # artefact-standard and rework gaps keep the gate red.
        self.assertEqual(by_id["T12-project"]["result"], "pass")
        self.assertEqual(by_id["gate"]["result"], "fail")
        failures = " ".join(receipt.get("failures") or [])
        self.assertIn("T12-wsjf", failures)
        self.assertFalse(
            any("closed-on-red" in str(failure) for failure in receipt.get("failures", [])),
            receipt.get("failures"),
        )
        self.assertTrue(REVIEW_REPAIR.is_file(), "the Phase-G review repair receipt is missing")


class OutputProvenanceTests(unittest.TestCase):
    def test_t12_2_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T12.2 — every T12 output carries its real gate, commit and owner."""
        self.assertTrue(PROVENANCE.is_file(), "the T12 output provenance evidence is missing")
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "t12-output-provenance/v1")
        rows = evidence.get("outputs") or []
        # The pack grows when a superseding closure review is published; the committed set
        # carries at least the 35 outputs measured at the 2026-12-20 decision.
        self.assertGreaterEqual(len(rows), 35)
        manifest_sha = evidence["pack"]["manifest_git_sha"]
        self.assertRegex(manifest_sha, r"^[0-9a-f]{40}$")
        for entry in rows:
            with self.subTest(output=entry["id"]):
                self.assertTrue(entry["gate"], entry)
                self.assertRegex(entry["commit"], r"^[0-9a-f]{40}$")
                self.assertEqual(entry["commit"], manifest_sha)
                self.assertNotIn(entry["owner"], (None, "", "FR Test", "conveyor-e2e"))
                self.assertTrue(entry["page_exists"])
                self.assertEqual(entry["placeholder_markers"], [])
        for flag in (
            "every_t12_output_has_gate",
            "every_t12_output_has_commit",
            "every_t12_output_has_real_owner",
            "every_t12_output_page_exists",
            "no_placeholder_or_todo_marker",
        ):
            self.assertTrue(evidence["assertions"][flag], flag)
        self.assertEqual(evidence["assertions"]["problems"], [])
        self.assertEqual(evidence["check_outputs"]["exit"], 0)
        self.assertEqual(evidence["check_outputs"]["self_test_exit"], 0)

        # P2's pure rule: positive accepted; missing gate/commit, test owner, placeholder or
        # thin body refused.
        fixtures = [
            {
                "id": "o1",
                "title": "Closure review",
                "provenance": {"gate": "g-1", "commit": "a" * 40, "owner": "georgiedekker"},
            }
        ]
        good = "<main><h1>Closure review</h1>" + ("Prose. " * 40) + "</main>"
        self.assertEqual(output_problems(fixtures, {"o1": good}), [])
        bad_gate = copy.deepcopy(fixtures)
        bad_gate[0]["provenance"]["gate"] = ""
        self.assertTrue(output_problems(bad_gate, {"o1": good}))
        bad_commit = copy.deepcopy(fixtures)
        bad_commit[0]["provenance"]["commit"] = ""
        self.assertTrue(output_problems(bad_commit, {"o1": good}))
        bad_owner = copy.deepcopy(fixtures)
        bad_owner[0]["provenance"]["owner"] = "FR Test"
        self.assertTrue(output_problems(bad_owner, {"o1": good}))
        self.assertTrue(output_problems(fixtures, {"o1": "<main>TODO placeholder</main>"}))
        self.assertTrue(output_problems(fixtures, {"o1": "<main>Too short.</main>"}))

        # The repository's output-index check passes and its self-test passes.
        self.assertTrue(CHECK_OUTPUTS.is_file())
        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)

        # On the materialized pack, re-run the real check and the T12 scan independently.
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        t12 = [entry for entry in index.get("outputs", []) if entry.get("project_id") == T12_ID]
        self.assertEqual(sorted(entry["id"] for entry in t12), sorted(entry["id"] for entry in rows))
        pages = {}
        for entry in t12:
            page = PACK / entry["path"]
            self.assertTrue(page.is_file(), page)
            pages[entry["id"]] = page.read_text(encoding="utf-8", errors="replace")
        self.assertEqual(output_problems(t12, pages), [])
        manifest = json.loads((PACK / "data" / "manifest.json").read_text(encoding="utf-8"))
        index_sha = manifest.get("git_sha")
        self.assertEqual({entry["provenance"]["commit"] for entry in t12}, {index_sha})
        real = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(real.returncode, 0, real.stdout + real.stderr)
        self.assertIn("page(s) and the index agree", real.stdout)


class StatusTruthTests(unittest.TestCase):
    def test_t12_3_live_status_matches_measured_delivery(self) -> None:
        """@verify=T12.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(closure_allowed(True, True))
        self.assertFalse(closure_allowed(False, True))
        self.assertFalse(closure_allowed(True, False))
        self.assertFalse(closure_allowed(False, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        provenance = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        p1_pass = (
            receipt.get("verdict") == "green"
            and receipt.get("failures") == []
            and all(
                check.get("result") == "pass"
                for check in receipt.get("checks", [])
                if check.get("severity") in ("P0", "P1")
            )
        )
        p2_pass = (
            provenance.get("assertions", {}).get("problems") == []
            and bool(provenance.get("assertions", {}).get("every_t12_output_has_gate"))
            and bool(provenance.get("assertions", {}).get("every_t12_output_has_commit"))
            and bool(provenance.get("assertions", {}).get("every_t12_output_has_real_owner"))
            and bool(provenance.get("assertions", {}).get("every_t12_output_page_exists"))
            and bool(provenance.get("assertions", {}).get("no_placeholder_or_todo_marker"))
        )
        # T12's acceptance remains open on two measured residuals after the 2026-12-23 re-measure
        # (issue #3479) of the closed-carrier evidence (issue #3132 reopened it active): the
        # project stays active, the receipt is honestly red on the open acceptance, and the
        # closed state is not claimed.
        self.assertFalse(p1_pass)
        self.assertTrue(p2_pass)
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T12_ID)
        self.assertEqual(row.get("key"), "T12")
        self.assertEqual(row.get("status"), "active")
        self.assertFalse(closure_allowed(p1_pass, p2_pass))
        self.assertTrue(STATUS_NOTE.is_file(), "the status reconciliation note is missing")
        self.assertTrue(
            (ROOT / "docs/evidence/rework/T12/2026-12-23-acceptance/evidence.md").is_file(),
            "the 2026-12-23 acceptance re-measure evidence is missing",
        )
        self.assertTrue(
            (ROOT / "docs/evidence/rework/T12/2026-12-23-acceptance/closure-review.md").is_file(),
            "the superseding closure review is missing",
        )

        # Negative fixture: a red verifier with a closed row must not satisfy the rule.
        self.assertFalse(closure_allowed(False, p2_pass))
        self.assertFalse(closure_allowed(p1_pass, False))


if __name__ == "__main__":
    unittest.main(verbosity=2)
