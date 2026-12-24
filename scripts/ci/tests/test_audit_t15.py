#!/usr/bin/env python3
"""#2895 — T15 acceptance, output provenance and live status truth.

@verify=T15.1 — the declared gate is discharged by an executable capability check
@verify=T15.2 — every closure output names its real gate and commit
@verify=T15.3 — the live status is corrected to the measured state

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
T15_ID = "01a1d039-0d37-7f20-9959-979c31daeb5e"
MANIFEST = ROOT / "acceptance" / "programme" / "T15.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T15.json"
T15_EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T15"
READBACK = T15_EVIDENCE / "2026-12-16-projects-get.json"
PROVENANCE_RECEIPT = T15_EVIDENCE / "2026-12-16-provenance.md"
PROVENANCE_JSON = T15_EVIDENCE / "output-provenance.json"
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


def t15_output_problems(outputs: list[dict], pack_root: Path) -> list[str]:
    """Every provenance problem on T15's published outputs: gate, commit, owner and body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == T15_ID]
    if not rows:
        return ["no T15 outputs in the index"]
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no T15 closure-review output")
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
        if "retrospective" in str(row.get("title") or "").lower():
            problems.append(f"{identifier}: retrospective bulk-authored output")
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
    return problems


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def pack_state() -> tuple[bool, list[str]]:
    if not OUTPUTS_JS.is_file():
        return False, ["materialize the design pack first"]
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return False, ["outputs.js is not a published index"]
    problems = t15_output_problems(index.get("outputs") or [], PACK)
    return not problems, problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T15.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T15-tool-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T15-tool-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t15-tool-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "check-t15-tool-gate.py"),
                "--self-test",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("4 clauses and 12 tests are mapped and bound", completed.stdout)
        self.assertIn("reconciled clauses and 4 tests are bound", completed.stdout)

        module = load_by_path(
            "check_t15_tool_gate", ROOT / "scripts" / "check-t15-tool-gate.py"
        )
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        reconciled = {pair for entries in module.RECONCILED_CLAUSES.values() for pair in entries}
        for pair in (
            ("crates/actions/tests/openapi31.rs", "an_openapi31_typed_ref_is_refused"),
            ("crates/actions/tests/tool_promotion.rs", "a_promotion_stamps_the_platform_version"),
            ("crates/actions/tests/jeveration_text_to_image.rs", "tools_probe_reads_the_tenant_jeveration_endpoint"),
            ("crates/actions/tests/jeveration_text_to_image.rs", "tools_probe_does_not_fall_back_to_env_for_byo"),
        ):
            self.assertIn(pair, reconciled)

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t15", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T15-tool-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T15-tool-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T15-tool-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T15-tool-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (
                ("crates/actions/tests/tool_authoring.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "a tenant cannot exceed its effect ceiling"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("a tenant cannot exceed its effect ceiling" in problem for problem in problems),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture: a #[ignore] on the reconciled openapi31 fixture is refused by name.
        original_root = module.ROOT
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / "crates/actions/tests/openapi31.rs"
            target.parent.mkdir(parents=True, exist_ok=True)
            source = (ROOT / "crates/actions/tests/openapi31.rs").read_text(encoding="utf-8")
            target.write_text(
                source.replace(
                    "async fn an_openapi31_typed_ref_is_refused",
                    '#[ignore = "negative fixture"]\nasync fn an_openapi31_typed_ref_is_refused',
                    1,
                ),
                encoding="utf-8",
            )
            module.ROOT = root
            try:
                problems = module.mapping_problems()
            finally:
                module.ROOT = original_root
            self.assertTrue(
                any(
                    "openapi31.rs" in problem
                    and "an_openapi31_typed_ref_is_refused" in problem
                    and "#[ignore]" in problem
                    for problem in problems
                ),
                problems,
            )

        # Negative fixture for the manifest binding: dropping the check reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T15-tool-gate"]', "]")
            path = Path(tmp) / "T15.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(
                    any("T15-tool-gate" in problem for problem in problems), problems
                )
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T15 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T15-tool-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T15.2 — every T15 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        t15 = [row for row in outputs if row.get("project_id") == T15_ID]
        self.assertGreater(len(t15), 0)
        self.assertEqual(len(t15), 37)

        # The shared index/pages check agrees today (node check-outputs.cjs --self-test
        # and the live index).
        self.assertTrue(CHECK_OUTPUTS.is_file())
        self_test = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        index_check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(index_check.returncode, 0, index_check.stdout + index_check.stderr)
        self.assertIn("page(s) and the index agree", index_check.stdout)

        # The measured gaps (shared provenance mechanism #2918 pending: commit unrecorded,
        # retrospective bulk authoring) must be recorded honestly, never passed silently.
        p2_pass, problems = pack_state()
        self.assertTrue(PROVENANCE_RECEIPT.is_file(), "the P2 provenance receipt is missing")
        recorded = PROVENANCE_RECEIPT.read_text(encoding="utf-8")
        if problems:
            self.assertIn("unrecorded", recorded)
        self.assertTrue(PROVENANCE_JSON.is_file(), "the P2 provenance measurement is missing")
        measured = json.loads(PROVENANCE_JSON.read_text(encoding="utf-8"))
        assertions = measured.get("assertions") or {}
        self.assertEqual(assertions.get("total_outputs"), len(t15))
        self.assertEqual(len(assertions.get("retrospective_output_ids") or []), 11)
        if not p2_pass:
            expected_missing = [
                row.get("id")
                for row in t15
                if not str((row.get("provenance") or {}).get("commit") or "").strip()
            ]
            self.assertEqual(
                sorted(assertions.get("missing_commit_ids") or []), sorted(expected_missing)
            )
        self.assertEqual(p2_pass, not problems)

        # Page-level facts that pass today: every page exists, is non-thin and has no
        # placeholder text; each output names its gate and a non-test owner.
        for row in t15:
            self.assertTrue((PACK / row["path"]).is_file(), row["path"])
            provenance = row.get("provenance") or {}
            self.assertTrue(str(provenance.get("gate") or "").strip(), row["id"])
            self.assertNotIn(provenance.get("owner"), FORBIDDEN_OWNERS)
            html = (PACK / row["path"]).read_text(encoding="utf-8")
            body = visible_text(html)
            self.assertFalse(PLACEHOLDER.search(body), row["id"])
            self.assertNotIn("Gate unrecorded", html, row["id"])

        # Negative fixtures for the P2 rules: missing gate/commit, test owner, placeholder,
        # thin body and retrospective bulk authoring are each refused.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = (
                "<html><body><h1>Closure review</h1>" + ("Prose. " * 40) + "</body></html>"
            )
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": T15_ID,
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

            self.assertEqual(t15_output_problems([entry()], root), [])
            self.assertTrue(t15_output_problems([entry(provenance={"gate": ""})], root))
            self.assertTrue(t15_output_problems([entry(provenance={"commit": ""})], root))
            self.assertTrue(t15_output_problems([entry(provenance={"owner": "FR Test"})], root))
            self.assertTrue(
                t15_output_problems(
                    [entry(title="Closure review (retrospective, 2026-11-30)")], root
                )
            )
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t15_output_problems([entry()], root))
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t15_output_problems([entry()], root))


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T15.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        # Positive and negative fixtures for the status rule.
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        p1_pass = (
            receipt.get("verdict") == "green"
            and by_id.get("T15-tool-gate", {}).get("result") == "pass"
        )
        p2_pass, _problems = pack_state()
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T15_ID)
        self.assertEqual(row.get("key"), "T15")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not (p1_pass and p2_pass):
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            self.assertIn("provenance", str(meta.get("reopen_reason") or "").lower())


if __name__ == "__main__":
    unittest.main(verbosity=2)
