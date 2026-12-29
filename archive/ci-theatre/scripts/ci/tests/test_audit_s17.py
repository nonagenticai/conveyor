#!/usr/bin/env python3
"""#2882 — S17 acceptance, output provenance and live status truth.

@verify=S17.1 — the declared gate is discharged by an executable capability check
@verify=S17.2 — every closure output names its real gate and commit
@verify=S17.3 — the live status is corrected to the measured state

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
S17_ID = "01a1d039-0d30-794f-bd53-c72986b18e60"
MANIFEST = ROOT / "acceptance" / "programme" / "S17.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S17.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S17" / "2026-12-16-projects-get.json"
PROVENANCE_NOTE = (
    ROOT / "docs" / "evidence" / "rework" / "S17" / "2026-12-16-output-provenance.md"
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


def s17_output_problems(
    outputs: list[dict], pack_root: Path
) -> tuple[list[str], list[str], list[dict]]:
    """S17's published outputs: gate/owner/body problems, and missing-commit gaps."""
    problems: list[str] = []
    commit_gaps: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == S17_ID]
    if not rows:
        return ["no S17 outputs in the index"], [], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no S17 closure-review output")
    for row in rows:
        identifier = str(row.get("id") or "?")
        provenance = row.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{identifier}: no provenance")
            continue
        gate = provenance.get("gate")
        if not isinstance(gate, str) or not gate.strip():
            problems.append(f"{identifier}: no recorded gate")
        owner = provenance.get("owner")
        if not isinstance(owner, str) or not owner.strip():
            problems.append(f"{identifier}: no owner")
        elif owner in FORBIDDEN_OWNERS:
            problems.append(f"{identifier}: owner {owner!r} is a test account")
        commit = provenance.get("commit")
        if not isinstance(commit, str) or not commit.strip():
            commit_gaps.append(identifier)
        rel = row.get("path")
        page = pack_root / rel if isinstance(rel, str) and rel else None
        if page is None or not page.is_file():
            problems.append(f"{identifier}: missing page {rel}")
            continue
        html = page.read_text(encoding="utf-8")
        if "Gate unrecorded" in html:
            problems.append(f"{identifier}: page renders Gate unrecorded")
        if isinstance(gate, str) and gate and f'data-provenance-gate="{gate}"' not in html:
            problems.append(f"{identifier}: page gate disagrees with the index")
        if 'data-provenance-commit="unrecorded"' in html and isinstance(commit, str) and commit:
            problems.append(f"{identifier}: page commit disagrees with the index")
        body = visible_text(html)
        if PLACEHOLDER.search(body):
            problems.append(f"{identifier}: placeholder text in body")
        # A rendered-SVG page is a figure: its text is short by construction, not a placeholder.
        if "rendered svg" not in str(row.get("title") or "").lower() and len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, commit_gaps, rows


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
    problems, commit_gaps, _rows = s17_output_problems(index.get("outputs") or [], PACK)
    return not problems and not commit_gaps


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S17.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S17-benchmark-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S17-benchmark-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s17-benchmark-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # The deployment-gated live sandbox test is #[ignore]d and stays out of the mapping
        # (#4494): the gate is bound to the hermetic tests and its self-test exits 0.
        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-s17-benchmark-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("clauses and", completed.stdout)

        module = load_by_path("check_s17_benchmark_gate", ROOT / "scripts" / "check-s17-benchmark-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.implementation_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        mapped = " ".join(
            f"{path}::{name}" for entries in module.CLAUSES.values() for path, name in entries
        )
        self.assertNotIn("sandbox_live.rs", mapped)
        self.assertIn("benchmark_jobs.rs::the_manifest_carries_the_isolation_contract", mapped)
        self.assertIn("benchmark_jobs.rs::the_runner_script_keeps_swebench_order_and_markers", mapped)

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s17", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S17-benchmark-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S17-benchmark-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S17-benchmark-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S17-benchmark-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("crates/api/tests/benchmark_arm.rs", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "compare runs" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("compare runs" in problem for problem in problems), problems)

            # Re-mapping the #[ignore]d live sandbox test is refused by name.
            remapped = dict(original)
            remapped[first] = original[first] + (
                (
                    "apps/server/tests/sandbox_live.rs",
                    "the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes",
                ),
            )
            module.CLAUSES = remapped
            problems = module.mapping_problems()
            self.assertTrue(
                any(
                    "the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes" in problem
                    for problem in problems
                ),
                problems,
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the implementation anchors: a seed short of 50 instances is refused.
        original_seed = module.SEED
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "seed.json"
            path.write_text(
                json.dumps({"dataset": "SWE-bench/SWE-bench_Verified", "instances": [{"instance_id": "x"}]}),
                encoding="utf-8",
            )
            module.SEED = path
            try:
                problems = module.implementation_problems()
                self.assertTrue(any("expected 50" in problem for problem in problems), problems)
            finally:
                module.SEED = original_seed

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S17-benchmark-gate"]', "]")
            path = Path(tmp) / "S17.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S17-benchmark-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt records the capability check passing, bound to
        # the hermetic mapping (no sandbox_live filter); the receipt stays red on its remaining
        # checks (wsjf, artefact-standard, rework at the pinned snapshot).
        self.assertTrue(RECEIPT.is_file(), "the refreshed S17 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        gate_row = by_id["S17-benchmark-gate"]
        self.assertEqual(gate_row.get("result"), "pass", gate_row.get("detail"))
        self.assertEqual(gate_row.get("exit"), 0)
        content = gate_row.get("content") or {}
        self.assertEqual(content.get("exit"), 0)
        self.assertEqual(content.get("tests_passed"), content.get("filters"))
        self.assertTrue(content.get("filters"))
        self.assertNotIn("sandbox_live.rs", " ".join(content.get("filters") or []))
        failures = " ".join(receipt.get("failures") or [])
        self.assertNotIn("S17-benchmark-gate", failures)
        if (ROOT / "docs" / "design" / "data" / "manifest.json").is_file():
            completed_check = subprocess.run(
                [sys.executable, "-I", str(ROOT / "scripts" / "check-s17-benchmark-gate.py"), "--check"],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertEqual(
                completed_check.returncode,
                0,
                completed_check.stdout + completed_check.stderr,
            )


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S17.2 — gate, owner and body provenance; the commit gap is recorded, not hidden."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        problems, commit_gaps, rows = s17_output_problems(outputs, PACK)
        self.assertGreater(len(rows), 0)
        self.assertEqual(problems, [])
        if commit_gaps:
            # The shared output-provenance mechanism (#2918 / batch branch) has not populated
            # provenance.commit on the published data ref yet; every row must carry the same
            # measured gap and the evidence note must record it, so P2 is not claimed as passed.
            self.assertEqual(len(commit_gaps), len(rows))
            self.assertTrue(PROVENANCE_NOTE.is_file())
            self.assertIn("#2918", PROVENANCE_NOTE.read_text(encoding="utf-8"))
            self.assertFalse(pack_p2_pass())

        # The committed index and its pages agree, and provenance is enforced by node.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Negative fixtures for the S17 rules: missing gate, test owner, placeholder or thin body
        # are each refused; a missing commit is reported as a gap; a valid output passes.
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
                    "project_id": S17_ID,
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

            problems, gaps, _rows = s17_output_problems([entry()], root)
            self.assertEqual(problems, [])
            self.assertEqual(gaps, [])
            self.assertTrue(s17_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(s17_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            problems, gaps, _rows = s17_output_problems([entry(provenance={"commit": None})], root)
            self.assertEqual(gaps, ["x"])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s17_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s17_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S17.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), S17_ID)
        self.assertEqual(row.get("key"), "S17")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(checks.get("S17-review", {}).get("result"), "pass")
        if not p1_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertTrue(meta.get("reopen_cost"))
            self.assertTrue(meta.get("reopen_decision_ref"))
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("S17-review", failures)
            # the benchmark gate is bound to the hermetic proofs and passes; the measured red at
            # the pinned snapshot is the WSJF, artefact-standard and rework checks.
            self.assertEqual(checks.get("S17-benchmark-gate", {}).get("result"), "pass")
            self.assertNotIn("S17-benchmark-gate", failures)
            self.assertIn("S17-wsjf", failures)


if __name__ == "__main__":
    unittest.main(verbosity=2)
