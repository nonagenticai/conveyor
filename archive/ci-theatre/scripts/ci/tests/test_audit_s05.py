#!/usr/bin/env python3
"""#2867 — S05 acceptance, output provenance and live status truth.

@verify=S05.1 — the declared gate is discharged by an executable capability check
@verify=S05.2 — every closure output names its real gate and commit
@verify=S05.3 — the live status is corrected to the measured state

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
S05_ID = "01a1d039-0d29-796d-967b-1e819a4dd40a"
MANIFEST = ROOT / "acceptance" / "programme" / "S05.toml"
CHECKER = ROOT / "scripts" / "check-s05-board-gate.py"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S05.json"
READBACK = (
    ROOT / "docs" / "evidence" / "rework" / "S05" / "2026-12-16-projects-get.json"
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


def shared_provenance() -> bool:
    """Whether the shared pack/provenance mechanism (#2918 / batch d2427cf) is present."""
    if (ROOT / "scripts" / "normalize-outputs-provenance.py").is_file():
        return True
    try:
        return "--require-provenance" in CHECK_OUTPUTS.read_text(encoding="utf-8")
    except OSError:
        return False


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


def s05_output_problems(
    outputs: list[dict], pack_root: Path, require_commit: bool = True
) -> tuple[list[str], list[dict]]:
    """Every problem on S05's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    s05 = [row for row in outputs if row.get("project_id") == S05_ID]
    if not s05:
        return ["no S05 outputs in the index"], s05
    if not any(row.get("category") == "closure-review" for row in s05):
        problems.append("no S05 closure-review output")
    for row in s05:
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
        if require_commit and 'data-provenance-commit="unrecorded"' in html:
            problems.append(f"{identifier}: page commit unrecorded")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        # A rendered-SVG page is a figure: its text is short by construction, not a placeholder.
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, s05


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
    problems, _rows = s05_output_problems(index.get("outputs") or [], PACK, True)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S05.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S05-board-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S05-board-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s05-board-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests/checks.
        completed = subprocess.run(
            [sys.executable, "-I", str(CHECKER), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn(
            "7 clauses, 10 tests and 5 executable checks are mapped and bound",
            completed.stdout,
        )

        module = load_by_path("check_s05_board_gate", CHECKER)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s05", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S05-board-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S05-board-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S05-board-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S05-board-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = copy.deepcopy(original)
            invented["and no second store"] = {
                "tests": (("crates/api/tests/board_rls.rs", "an_invented_test"),),
                "checks": (),
            }
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(
                any("an_invented_test" in problem for problem in problems), problems
            )

            dropped = {
                clause: entry
                for clause, entry in original.items()
                if clause != "the exact webhook shape"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("the exact webhook shape" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixtures for the executable checks: a wrong card count and a broken load
        # harness are both refused.
        original_fixture = module.FIXTURE_1000
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "v1-1000.json"
            document = json.loads(original_fixture.read_text(encoding="utf-8"))
            document["boards"][0]["cards"] = document["boards"][0]["cards"][:999]
            bad.write_text(json.dumps(document), encoding="utf-8")
            module.FIXTURE_1000 = bad
            try:
                problems = module.check_replay_fixtures()
                self.assertTrue(
                    any("expected 1000" in problem for problem in problems), problems
                )
            finally:
                module.FIXTURE_1000 = original_fixture

        original_harness = module.LOAD_HARNESS
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "board.js"
            bad.write_text("export default function () {}\n", encoding="utf-8")
            module.LOAD_HARNESS = bad
            try:
                problems = module.check_load_harness()
                self.assertTrue(any("p(95)<=120" in problem for problem in problems), problems)
            finally:
                module.LOAD_HARNESS = original_harness

        # Negative fixture for the manifest binding: dropping the check reds binding_problems.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S05-board-gate"]', "]")
            path = Path(tmp) / "S05.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S05-board-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The fresh acceptance record is green: the review, the artefact standard (the published
        # S05 epic), the rework resolution and the capability check all pass.
        self.assertTrue(RECEIPT.is_file(), "the refreshed S05 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(receipt.get("verdict"), "green", receipt.get("failures"))
        self.assertEqual(receipt.get("failures"), [])
        self.assertEqual(by_id["S05-board-gate"]["result"], "pass")
        self.assertEqual(by_id.get("S05-review", {}).get("result"), "pass")
        self.assertEqual(by_id.get("S05-artefact-standard", {}).get("result"), "pass")
        self.assertEqual(by_id.get("S05-rework", {}).get("result"), "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S05.2 — every S05 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        strict = shared_provenance()
        problems, s05 = s05_output_problems(outputs, PACK, strict)
        self.assertEqual(len(s05), 35)
        self.assertEqual(problems, [])

        # The committed index and its pages agree, and the provenance rule is enforced by node
        # once the shared mechanism is present (its strict mode lands with #2918).
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)
        if strict:
            self.check_outputs_fixture({"gate": "g-1", "commit": "abc123"}, expect_ok=True)
            self.check_outputs_fixture({"gate": "", "commit": "abc123"}, expect_ok=False)
            self.check_outputs_fixture({"gate": "g-1", "commit": ""}, expect_ok=False)

        # Negative fixtures for the S05 rules: missing gate/commit, test owner, placeholder or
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
                    "project_id": S05_ID,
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

            self.assertEqual(s05_output_problems([entry()], root, True)[0], [])
            self.assertTrue(s05_output_problems([entry(provenance={"gate": ""})], root, True)[0])
            self.assertTrue(
                s05_output_problems([entry(provenance={"commit": ""})], root, True)[0]
            )
            self.assertTrue(
                s05_output_problems([entry(provenance={"owner": "FR Test"})], root, True)[0]
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s05_output_problems([entry()], root, True)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s05_output_problems([entry()], root, True)[0])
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
        """@verify=S05.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), S05_ID)
        self.assertEqual(row.get("key"), "S05")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("S05-review", failures)
            self.assertIn("std-safe-epic-s05:S05", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
