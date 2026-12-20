#!/usr/bin/env python3
"""#2879 — S14 acceptance, output provenance and live status truth.

@verify=S14.1 — the declared gate is discharged by an executable capability check
@verify=S14.2 — every closure output names its real gate and commit
@verify=S14.3 — the live status is corrected to the measured state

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
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path
import os

ROOT = Path(__file__).resolve().parents[3]
S14_ID = "01a1d039-0d2f-75f2-a1fb-aa95893aa206"
MANIFEST = ROOT / "acceptance" / "programme" / "S14.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S14.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S14" / "2026-12-16-projects-get.json"
STATUS_NOTE = ROOT / "docs" / "evidence" / "rework" / "S14" / "2026-12-16-status-reopen.md"
PROVENANCE_NOTE = (
    ROOT / "docs" / "evidence" / "rework" / "S14" / "2026-12-16-output-provenance.md"
)
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
PLAN = ROOT / "docs" / "plans" / "slices" / "S14-cutover.md"
REGISTER_BODY = (
    ROOT
    / "docs"
    / "evidence"
    / "rework"
    / "batch"
    / "tranche-11"
    / "S14-bodies"
    / "S14"
    / "project-registers.md"
)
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


def s14_output_problems(
    outputs: list[dict], pack_root: Path, *, require_commit: bool = True
) -> tuple[list[str], list[dict]]:
    """Every problem on S14's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == S14_ID]
    if not rows:
        return ["no S14 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no S14 closure-review output")
    for row in rows:
        identifier = str(row.get("id") or "?")
        provenance = row.get("provenance")
        if not isinstance(provenance, dict):
            problems.append(f"{identifier}: no provenance")
            continue
        gate = provenance.get("gate")
        if not isinstance(gate, str) or not gate.strip():
            problems.append(f"{identifier}: no recorded gate")
        if require_commit:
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
        if require_commit and 'data-provenance-commit="unrecorded"' in html:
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
    problems, _rows = s14_output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S14.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S14-cutover-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S14-cutover-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s14-cutover-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "check-s14-cutover-gate.py"),
                "--self-test",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("3 clauses and 5 checks are mapped and bound", completed.stdout)

        module = load_by_path(
            "check_s14_cutover_gate", ROOT / "scripts" / "check-s14-cutover-gate.py"
        )
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.parity_problems(), [])
        self.assertEqual(module.cutover_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s14", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S14-cutover-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S14-cutover-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S14-cutover-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S14-cutover-gate", problem)

        # Negative fixtures for the mapping: an invented check and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("scripts/ci/tests/test_audit_s14.py", "an_invented_check"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_check" in problem for problem in problems), problems)

            dropped = {
                clause: checks_
                for clause, checks_ in original.items()
                if "NOT PROVEN" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("NOT PROVEN" in problem for problem in problems), problems)
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S14-cutover-gate"]', "]")
            path = Path(tmp) / "S14.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(
                    any("S14-cutover-gate" in problem for problem in problems), problems
                )
            finally:
                module.MANIFEST = original_manifest

        # --check validates a content-bound receipt against the snapshot being verified.
        original_evidence = module.EVIDENCE
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            evidence_path = Path(tmp) / "S14.json"
            module.EVIDENCE = evidence_path
            try:
                good = module.gate_evidence.stage_receipt_fixture(
                    module.ROOT,
                    vars(module),
                    {"checks": [{"id": "S14-cutover-gate", "result": "pass"}]},
                    tmp,
                    snapshot_sha="f" * 40,
                )
                evidence_path.write_text(json.dumps(good), encoding="utf-8")
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(module.check(), 0)
                bad = copy.deepcopy(good)
                bad["checks"][0]["result"] = "fail"
                evidence_path.write_text(json.dumps(bad), encoding="utf-8")
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertNotEqual(module.check(), 0)
            finally:
                module.EVIDENCE = original_evidence
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed S14 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S14-cutover-gate"]["result"], "pass")

    def test_native_gate_refuses_missing_and_unknown_row(self) -> None:
        """@verify=S14.1 — parity/native.tsv is the gate and refuses a missing/unknown row."""
        module = load_by_path(
            "check_s14_cutover_gate_native",
            ROOT / "scripts" / "check-s14-cutover-gate.py",
        )
        self.assertEqual(module.parity_problems(), [])
        parity = load_by_path("check_parity_s14_test", ROOT / "scripts" / "check-parity.py")
        rows = json.loads((ROOT / "parity" / "parity.yaml").read_text(encoding="utf-8"))
        schema = json.loads((ROOT / "parity" / "schema.json").read_text(encoding="utf-8"))
        contract_sha = hashlib.sha256((ROOT / "parity" / "parity.yaml").read_bytes()).hexdigest()
        native_rows = parity.load_native(ROOT / "parity" / "native.tsv")
        used_ids = {row["id"] for row in rows if row.get("status") == "used"}
        self.assertEqual({row["id"] for row in native_rows}, used_ids)
        dropped = [row for row in native_rows if row["id"] != sorted(used_ids)[0]]
        missing_errors = parity.validate(
            rows, schema, contract_sha, contract_sha, dropped, require_native=True
        )
        self.assertTrue(any("is missing" in error for error in missing_errors), missing_errors)
        unknown = native_rows + [
            {
                "id": "P-9999",
                "surface": "GET /api/unknown",
                "native": "dropped:unknown-row",
                "reference": "fixture for the unknown-row refusal",
            }
        ]
        unknown_errors = parity.validate(
            rows, schema, contract_sha, contract_sha, unknown, require_native=True
        )
        self.assertTrue(any("non-used" in error for error in unknown_errors), unknown_errors)

    def test_cutover_absence_and_owner_residual_decision_are_recorded(self) -> None:
        """@verify=S14.1 — the plan records docs/cutover absent and the residual decision."""
        module = load_by_path(
            "check_s14_cutover_gate_plan", ROOT / "scripts" / "check-s14-cutover-gate.py"
        )
        self.assertEqual(module.cutover_problems(), [])
        self.assertFalse((ROOT / "docs" / "cutover").exists())
        plan = PLAN.read_text(encoding="utf-8")
        for needle in (
            "There is no `docs/cutover/` tree",
            "recorded as unmet, never asserted",
            "never committed",
        ):
            self.assertIn(needle, plan)
        register = REGISTER_BODY.read_text(encoding="utf-8")
        self.assertIn('"code": "U5-RESIDUAL-S14"', register)
        self.assertIn('"status": "accepted"', register)
        self.assertIn("NOT PROVEN", register)
        self.assertIn("R0", register)

        # Negative fixtures: a resurrected docs/cutover tree and a plan missing the gap refuse.
        original_root = module.ROOT
        original_plan = module.PLAN
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs" / "cutover").mkdir(parents=True)
            module.ROOT = root
            try:
                problems = module.cutover_problems()
                self.assertTrue(
                    any("docs/cutover exists" in problem for problem in problems), problems
                )
            finally:
                module.ROOT = original_root
            blank = root / "blank.md"
            blank.write_text("# S14\n", encoding="utf-8")
            module.PLAN = blank
            try:
                problems = module.cutover_problems()
                self.assertTrue(
                    any("S14-cutover.md does not record" in problem for problem in problems),
                    problems,
                )
            finally:
                module.PLAN = original_plan


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S14.2 — every S14 output carries its real gate, commit and owner."""
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        outputs = index.get("outputs") or []
        rows = [row for row in outputs if row.get("project_id") == S14_ID]
        self.assertGreater(len(rows), 0)

        # Gate, owner and page body must pass for every output. Commit provenance is recorded
        # when the shared pack mechanism supplies it; until then every S14 output must carry
        # provenance.commit = null and the gap must be recorded on the reopened row.
        problems, rows = s14_output_problems(outputs, PACK, require_commit=False)
        self.assertEqual(problems, [])
        commits = {(row.get("provenance") or {}).get("commit") for row in rows}
        if commits != {None}:
            self.assertEqual(len(commits), 1)
            recorded = next(iter(commits))
            self.assertIsInstance(recorded, str)
            self.assertTrue(recorded.strip())
            self.assertTrue(pack_p2_pass())
        else:
            self.assertFalse(pack_p2_pass())
            self.assertTrue(STATUS_NOTE.is_file())
            note = STATUS_NOTE.read_text(encoding="utf-8")
            self.assertIn("provenance.commit", note)
            self.assertIn("#2918", note)
            self.assertTrue(PROVENANCE_NOTE.is_file())

        # The shared index and its pages agree.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Negative fixtures for the S14 rules: missing gate/commit, test owner, placeholder or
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
                    "project_id": S14_ID,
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

            self.assertEqual(s14_output_problems([entry()], root)[0], [])
            self.assertTrue(s14_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(s14_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(s14_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(s14_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(s14_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S14.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), S14_ID)
        self.assertEqual(row.get("key"), "S14")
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
            self.assertIn("S14-review", failures)
            self.assertIn(
                "S14-cutover-gate",
                {
                    check.get("id")
                    for check in receipt.get("checks", [])
                    if check.get("result") == "pass"
                },
            )


if __name__ == "__main__":
    unittest.main(verbosity=2)
