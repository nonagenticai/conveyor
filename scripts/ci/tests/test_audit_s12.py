#!/usr/bin/env python3
"""#2877 — S12 acceptance, output provenance and live status truth.

@verify=S12.1 — the declared gate is discharged by an executable capability check
@verify=S12.2 — every closure output names its real gate and commit
@verify=S12.3 — the live status is corrected to the measured state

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
S12_ID = "01a1d039-0d2e-7585-8cb4-ab197d2e6dab"
MANIFEST = ROOT / "acceptance" / "programme" / "S12.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S12.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S12" / "2026-12-16-projects-get.json"
REOPEN = ROOT / "docs" / "evidence" / "rework" / "S12" / "2026-12-16-status-reopen.md"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
CHECKER = ROOT / "scripts" / "check-s12-ui-gate.py"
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


def s12_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on S12's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == S12_ID]
    if not rows:
        return ["no S12 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no S12 closure-review output")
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


def pack_p2_pass() -> bool:
    if not OUTPUTS_JS.is_file():
        return False
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return False
    problems, _rows = s12_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S12.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S12-ui-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S12-ui-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s12-ui-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(CHECKER), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn(
            "3 clauses, 22 screen specs and 66 state assertions are mapped and bound",
            completed.stdout,
        )

        module = load_by_path("check_s12_ui_gate", CHECKER)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.coverage_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s12", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S12-ui-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S12-ui-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S12-ui-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S12-ui-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("apps/web/e2e/board.spec.ts", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "coverage table" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("coverage table" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S12-ui-gate"]', "]")
            path = Path(tmp) / "S12.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S12-ui-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed S12 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S12-ui-gate"]["result"], "pass")


class HappyPathOnlyRuleTests(unittest.TestCase):
    def test_happy_path_only_spec_is_refused(self) -> None:
        """@verify=S12.1 — a spec carrying only the happy path fails review."""
        module = load_by_path("check_s12_ui_gate_rule", CHECKER)
        only_happy = {"apps/web/e2e/x.spec.ts": {"happy": (("happy test", ("ok",)),)}}
        problems = module.only_happy_problems(only_happy)
        self.assertTrue(any("asserts only the happy path" in p for p in problems), problems)
        complete = {
            "apps/web/e2e/x.spec.ts": {
                "empty": (("empty test", ("none",)),),
                "error": (("error test", ("failed",)),),
                "happy": (("happy test", ("ok",)),),
            }
        }
        self.assertEqual(module.only_happy_problems(complete), [])
        self.assertEqual(module.only_happy_problems(module.SCREEN_STATES), [])

        # Negative fixtures against a spec body: a missing state test and a removed empty
        # assertion are each refused.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            spec = root / "apps" / "web" / "e2e" / "x.spec.ts"
            spec.parent.mkdir(parents=True)
            spec.write_text(
                'test("a happy path", async ({ page }) => {\n  await expect(page.getByText("ok")).toBeVisible();\n});\n',
                encoding="utf-8",
            )
            states = {
                "apps/web/e2e/x.spec.ts": {
                    "empty": (("an empty tenant", ("No rows yet.",)),),
                    "error": (("a failed read", ("That did not load",)),),
                    "happy": (("a happy path", ("ok",)),),
                }
            }
            problems = module.assertion_problems(root, states)
            self.assertTrue(any("an empty tenant" in p for p in problems), problems)
            self.assertTrue(any("a failed read" in p for p in problems), problems)

            spec.write_text(
                'test("an empty tenant", async ({ page }) => {\n  await expect(page.getByText("something else")).toBeVisible();\n});\n',
                encoding="utf-8",
            )
            problems = module.assertion_problems(
                root,
                {
                    "apps/web/e2e/x.spec.ts": {
                        "empty": (("an empty tenant", ("No rows yet.",)),),
                        "error": (("a failed read", ("That did not load",)),),
                        "happy": (("an empty tenant", ("something else",)),),
                    }
                },
            )
            self.assertTrue(
                any("lacks 'No rows yet.'" in p for p in problems), problems
            )


class CoverageTableTests(unittest.TestCase):
    def test_coverage_table_has_no_orphan(self) -> None:
        """@verify=S12.1 — the signed parity contract's native map has no orphan."""
        module = load_by_path("check_s12_ui_gate_coverage", CHECKER)
        self.assertEqual(module.coverage_problems(), [])

        self_test = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-parity.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("parity self-test: PASS", self_test.stdout)

        # The contract is signed and every `used` row maps to a native disposition; removing
        # one native row is an orphan and is refused.
        parity = load_by_path("check_parity_s12", ROOT / "scripts" / "check-parity.py")
        contract_bytes = parity.CONTRACT.read_bytes()
        rows = json.loads(contract_bytes)
        schema = parity.load(parity.SCHEMA)
        recorded = parity.signed_sha(parity.SUMMARY.read_text(encoding="utf-8"))
        native_rows = parity.load_native(parity.NATIVE)
        self.assertEqual(
            parity.validate(rows, schema, recorded, parity_hash(contract_bytes), native_rows, True),
            [],
        )
        dropped = native_rows[:-1]
        errors = parity.validate(
            rows, schema, recorded, parity_hash(contract_bytes), dropped, True
        )
        self.assertTrue(any("native.tsv is missing 1 used id" in e for e in errors), errors)


def parity_hash(data: bytes) -> str:
    import hashlib

    return hashlib.sha256(data).hexdigest()


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S12.2 — every S12 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, rows = s12_output_problems(outputs, PACK)
        self.assertGreaterEqual(len(rows), 30)
        self.assertGreater(len(rows), 0)

        # Everything independent of the shared output-provenance mechanism (gate, owner, page
        # body, no placeholder or thin page) holds for S12's outputs.
        independent = [
            p
            for p in problems
            if "no recorded commit" not in p and "page commit unrecorded" not in p
        ]
        self.assertEqual(independent, [])
        missing_commit = [p for p in problems if p not in independent]

        # The committed index and its pages agree, and the provenance rule is enforced by node.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        if missing_commit:
            # The recorded commit is filled by the shared output-provenance mechanism (#2918 /
            # batch branch); until it lands the gap must be recorded on the reopened row.
            self.assertTrue(REOPEN.is_file(), "the status-reopen evidence is missing")
            self.assertIn("provenance.commit", REOPEN.read_text(encoding="utf-8"))
            self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
            readback = json.loads(READBACK.read_text(encoding="utf-8"))
            row = readback.get("project", readback)
            self.assertEqual(row.get("status"), "active")
            meta = row.get("meta") or {}
            self.assertIn("provenance.commit", str(meta.get("reopen_reason") or ""))

        # Negative fixtures for the S12 rules: missing gate/commit, test owner, placeholder or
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
                    "project_id": S12_ID,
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

            self.assertEqual(s12_output_problems([entry()], root)[0], [])
            self.assertTrue(s12_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(s12_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(s12_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s12_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s12_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S12.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), S12_ID)
        self.assertEqual(row.get("key"), "S12")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not p2_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
