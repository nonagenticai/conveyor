#!/usr/bin/env python3
"""#2906 — T6 acceptance, output provenance and live status truth.

@verify=T6.1 — the declared gate is discharged by an executable capability check
@verify=T6.2 — every closure output names its real gate and commit
@verify=T6.3 — the live status is corrected to the measured state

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
T6_ID = "01a1d039-0d34-7973-8989-0b83246fc888"
MANIFEST = ROOT / "acceptance" / "programme" / "T6.toml"
SCRIPT = ROOT / "scripts" / "check-t6-dev-gate.py"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T6.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "T6" / "output-provenance.json"
STATUS_READBACK = ROOT / "docs" / "evidence" / "rework" / "T6" / "project-status-readback.json"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"FR Test", "conveyor-e2e"}
PLACEHOLDER = re.compile(
    r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON|Gate unrecorded)\b", re.IGNORECASE
)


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


def t6_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on T6's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == T6_ID]
    if not rows:
        return ["no T6 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no T6 closure-review output")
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
    return problems, rows


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T6.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T6-dev-gate", project["gate_checks"])
        self.assertNotIn("NOT built", project["gate"])
        rows = [row for row in manifest["check"] if row.get("id") == "T6-dev-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t6-dev-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("3 clauses and 11 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t6_dev_gate", SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t6", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T6-dev-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T6-dev-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T6-dev-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T6-dev-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (
                ("crates/actions/tests/development_project.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "rollback tested" != clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("rollback tested" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T6-dev-gate"]', "]")
            path = Path(tmp) / "T6.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T6-dev-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T6 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("verdict"), "green")
        self.assertEqual(receipt.get("failures"), [])
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T6-dev-gate"]["result"], "pass")
        self.assertEqual(by_id["T6-review"]["result"], "pass")
        self.assertEqual(by_id["T6-contract"]["result"], "pass")
        self.assertEqual(by_id["gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T6.2 — every T6 output carries its real gate, commit and owner."""
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "t6-output-provenance/v1")
        self.assertEqual(evidence.get("project_id"), T6_ID)
        rows = evidence.get("outputs") or []
        self.assertEqual(len(rows), 36)
        manifest_sha = evidence["pack"]["manifest_git_sha"]
        self.assertRegex(manifest_sha, r"^[0-9a-f]{40}$")
        for entry in rows:
            with self.subTest(output=entry["id"]):
                self.assertTrue(entry["gate"], entry)
                self.assertEqual(entry["commit"], manifest_sha)
                self.assertNotIn(entry["owner"], (None, "", "FR Test", "conveyor-e2e"))
                self.assertTrue(entry["page_exists"])
                self.assertEqual(entry["placeholder_markers"], [])
        for flag in (
            "every_t6_output_has_gate",
            "every_t6_output_has_commit",
            "every_t6_output_has_real_owner",
            "every_t6_output_page_exists",
            "no_placeholder_or_todo_marker",
        ):
            self.assertTrue(evidence["assertions"][flag], flag)
        self.assertEqual(evidence["assertions"]["problems"], [])
        self.assertEqual(evidence["check_outputs"]["exit"], 0)
        self.assertEqual(evidence["check_outputs"]["self_test_exit"], 0)

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": T6_ID,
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

            self.assertEqual(t6_output_problems([entry()], root)[0], [])
            self.assertTrue(t6_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(t6_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(t6_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t6_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t6_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")

        # On a materialized pack, the T6 pages carry no placeholder and the index agrees.
        if OUTPUTS_JS.is_file():
            index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
            self.assertIsInstance(index, dict)
            pack_rows = [
                row for row in index.get("outputs") or [] if row.get("project_id") == T6_ID
            ]
            self.assertGreater(len(pack_rows), 0)
            for row in pack_rows:
                self.assertTrue(row["provenance"]["gate"], row["id"])
                rel = row.get("path")
                page = PACK / rel if isinstance(rel, str) and rel else None
                self.assertIsNotNone(page)
                self.assertTrue(page.is_file(), rel)
                html = page.read_text(encoding="utf-8")
                self.assertNotIn("Gate unrecorded", html)
                body = visible_text(html)
                if "rendered svg" not in str(row.get("title") or "").lower():
                    self.assertFalse(PLACEHOLDER.search(body), row["id"])
            if CHECK_OUTPUTS.is_file():
                self_test = subprocess.run(
                    ["node", str(CHECK_OUTPUTS), "--self-test"],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
                real = subprocess.run(
                    ["node", str(CHECK_OUTPUTS)],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(real.returncode, 0, real.stdout + real.stderr)
                self.assertIn("page(s) and the index agree", real.stdout)


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T6.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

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
            and bool(provenance.get("assertions", {}).get("every_t6_output_has_gate"))
            and bool(provenance.get("assertions", {}).get("every_t6_output_has_commit"))
            and bool(provenance.get("assertions", {}).get("every_t6_output_has_real_owner"))
            and bool(provenance.get("assertions", {}).get("every_t6_output_page_exists"))
            and bool(provenance.get("assertions", {}).get("no_placeholder_or_todo_marker"))
        )
        self.assertTrue(p1_pass)
        self.assertTrue(p2_pass)
        self.assertTrue(STATUS_READBACK.is_file(), "the live status read-back is missing")
        readback = json.loads(STATUS_READBACK.read_text(encoding="utf-8"))
        self.assertEqual(readback.get("project_id"), T6_ID)
        self.assertEqual(readback.get("project"), "T6")
        row = readback.get("project_row") or {}
        self.assertEqual(row.get("id"), T6_ID)
        self.assertEqual(row.get("key"), "T6")
        self.assertEqual(row.get("status"), "closed")
        self.assertTrue(status_rule(str(row.get("status")), p1_pass, p2_pass, True))
        self.assertIn("P1 and P2", str(readback.get("decision")))

        # Negative fixture: a red verifier with a closed row must not satisfy the rule.
        self.assertFalse(status_rule("closed", False, p2_pass, True))


if __name__ == "__main__":
    unittest.main(verbosity=2)
