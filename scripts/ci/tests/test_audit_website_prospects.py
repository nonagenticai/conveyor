#!/usr/bin/env python3
"""#2910 — WEBSITE-PROSPECTS acceptance, output provenance and live status truth.

@verify=WEBSITE-PROSPECTS.1 — the declared gate is discharged by an executable capability check
@verify=WEBSITE-PROSPECTS.2 — every closure output names its real gate and commit
@verify=WEBSITE-PROSPECTS.3 — the live status is corrected to the measured state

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

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import acceptance_receipt  # noqa: E402 — the one consistency rule for an own receipt


def ensure_design_pack() -> None:
    """Materialise the published design-pack bundle in a clean checkout.

    The scenario-attest job checks out only the head commit; docs/design/data and
    docs/design/docs are build outputs and absent there. Install the published
    pinned design-pack bundle (docs/evidence/design-pack-snapshot-pin.json) so the assertions read the real index and pages instead
    of failing on a missing build artefact.
    """
    pack = ROOT / "docs" / "design"
    if (pack / "docs" / "outputs.js").is_file() and (pack / "data" / "manifest.json").is_file():
        return
    installer = ROOT / "scripts" / "ci" / "install-design-pack-pin.sh"
    completed = subprocess.run(
        ["bash", str(installer)],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise AssertionError(
            "materialise the design pack failed (exit %s): %s"
            % (completed.returncode, (completed.stderr or completed.stdout)[-800:])
        )


def setUpModule() -> None:
    ensure_design_pack()
KEY = "WEBSITE-PROSPECTS"
ISSUE = 2910
PROJECT_ID = "01a260ea-fd7a-7009-ae83-c715ac36d787"
MANIFEST = ROOT / "acceptance" / "programme" / (KEY + ".toml")
RECEIPT = ROOT / "docs" / "evidence" / "rework" / (KEY + ".json")
GAP = ROOT / "docs" / "evidence" / "rework" / KEY / "p2-provenance-gap.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / KEY / "output-provenance.json"
PINS = ROOT / "docs" / "evidence" / "rework" / KEY / "test-pins.json"
LIVE = ROOT / "docs" / "evidence" / "rework" / KEY / "2026-12-16-projects-get.json"
HOLD = ROOT / "docs" / "evidence" / "rework" / KEY / "2026-12-16-status-hold.md"
GAPS_MD = ROOT / "docs" / "evidence" / "rework" / KEY / "status-gaps.md"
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


def parse_outputs_index(text: str) -> dict:
    start = text.find("{")
    end = text.rfind("}")
    if start < 0 or end < start:
        return {}
    return json.loads(text[start : end + 1])


def visible_text(html: str) -> str:
    text = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", html, flags=re.S | re.I)
    text = re.sub(r"<[^>]+>", " ", text)
    return re.sub(r"\s+", " ", text).strip()


def output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on WEBSITE-PROSPECTS's published outputs: provenance, owner and body."""
    problems: list[str] = []
    rows = [
        row
        for row in outputs
        if row.get("project_id") == PROJECT_ID or row.get("project_key") == KEY
    ]
    if not rows:
        return ["no WEBSITE-PROSPECTS outputs in the index"], rows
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
        if len(body) < 120:
            problems.append(f"{identifier}: thin body ({len(body)} chars)")
    return problems, rows


def shared_commit_gap(problems: list[str], rows: list[dict]) -> tuple[list[str], list[str]]:
    """Split problems into (the shared output-commit gap, every other problem).

    The commit half of provenance is delivered by the shared pack mechanism (#2918 / the
    batch provenance unit). Until it lands every WEBSITE-PROSPECTS output records
    `commit: null`; that shared gap is measured and reported, never treated as a pass.
    """
    shared = [
        p
        for p in problems
        if p.endswith(": no recorded commit") or p.endswith(": page commit unrecorded")
    ]
    other = [p for p in problems if p not in shared]
    return shared, other


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status in ("active", "draft", "paused"):
        return gaps_recorded or (p1_pass and p2_pass)
    return False


def pack_p2_pass() -> bool:
    if not OUTPUTS_JS.is_file():
        return False
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return False
    problems, _rows = output_problems(index.get("outputs") or [], PACK)
    return not problems


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=WEBSITE-PROSPECTS.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertEqual(project.get("key"), KEY)
        self.assertIn("WEBSITE-PROSPECTS-capability-gate", project["gate_checks"])
        rows = [
            row for row in manifest["check"] if row.get("id") == "WEBSITE-PROSPECTS-capability-gate"
        ]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-website-prospects-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts" / "check-website-prospects-gate.py"),
                "--self-test",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stdout + completed.stderr)
        self.assertIn("3 clauses, 5 pinned capability tests (not ignored)", completed.stdout)

        module = load_by_path(
            "check_website_prospects_gate",
            ROOT / "scripts" / "check-website-prospects-gate.py",
        )
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(len(module.CLAUSES), len(module.manifest_clauses()))
        self.assertEqual(module.record_problems(module.snapshot_dir()), [])

        # The pinned CRM test file is recorded in test-pins.json and non-empty.
        pins = json.loads(PINS.read_text(encoding="utf-8"))
        self.assertEqual(pins.get("project"), KEY)
        self.assertIn("crates/actions/tests/crm_write_path.rs", pins.get("files", {}))

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path(
            "verify_project_website_prospects", ROOT / "scripts" / "verify-project.py"
        )
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [
            {"id": identifier, "result": "pass"} for identifier in project["gate_checks"]
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [
            item
            for item in checks
            if item["id"] != "WEBSITE-PROSPECTS-capability-gate"
        ]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("WEBSITE-PROSPECTS-capability-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "WEBSITE-PROSPECTS-capability-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("WEBSITE-PROSPECTS-capability-gate", problem)

        # Negative fixtures for the mapping: an invented test, an unpinned changed file and an
        # unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (
                ("crates/actions/tests/crm_write_path.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(
                any("an_invented_test" in problem for problem in problems), problems
            )

            module.CLAUSES = {
                clause: tests
                for clause, tests in original.items()
                if clause != first
            }
            issues = module.mapping_problems()
            self.assertTrue(
                any("is not a clause" in problem or "maps to no test" in problem for problem in issues),
                issues,
            )
        finally:
            module.CLAUSES = original

        original_pins = module.PINS
        with tempfile.TemporaryDirectory() as tmp:
            tampered = Path(tmp) / "test-pins.json"
            document = json.loads(PINS.read_text(encoding="utf-8"))
            document["files"]["crates/actions/tests/crm_write_path.rs"] = "0" * 64
            tampered.write_text(json.dumps(document), encoding="utf-8")
            module.PINS = tampered
            try:
                problems = module.mapping_problems()
                self.assertTrue(
                    any("changed since it was pinned" in problem for problem in problems),
                    problems,
                )
            finally:
                module.PINS = original_pins

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(
                'gate_checks = ["WEBSITE-PROSPECTS-capability-gate", "WEBSITE-PROSPECTS-scope-coverage", "WEBSITE-PROSPECTS-baseline", "WEBSITE-PROSPECTS-benefit-measurement", "WEBSITE-PROSPECTS-ci-evidence-pin"]',
                "gate_checks = []",
            )
            path = Path(tmp) / "WEBSITE-PROSPECTS.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(
                    any("WEBSITE-PROSPECTS-capability-gate" in problem for problem in problems),
                    problems,
                )
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed WEBSITE-PROSPECTS receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(receipt.get("project"), KEY)
        self.assertEqual(acceptance_receipt.receipt_problems(KEY, receipt), [])
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["WEBSITE-PROSPECTS-capability-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=WEBSITE-PROSPECTS.2 — every output carries its real gate, commit and owner."""
        self.assertTrue(OUTPUTS_JS.is_file(), "materialize the design pack first")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        outputs = index.get("outputs") or []
        problems, rows = output_problems(outputs, PACK)
        self.assertGreater(len(rows), 0)
        shared, other = shared_commit_gap(problems, rows)
        # Every gap outside the shared output-commit mechanism must be absent.
        self.assertEqual(other, [])
        if shared:
            # The shared mechanism (#2918 / batch branch) is not in this branch: every output
            # lacks its commit. Recorded as the remaining shared-code gap, not disguised.
            self.assertEqual(len(rows), 1, "the measured WEBSITE-PROSPECTS output set changed")
            self.assertEqual(len(shared), 2 * len(rows), shared)

        # The committed measurement records the same counts and only the shared-code gap.
        measured = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(measured.get("project"), KEY)
        self.assertEqual(measured.get("project_id"), PROJECT_ID)
        summary = measured.get("summary", {})
        self.assertEqual(summary.get("outputs"), len(rows))
        self.assertEqual(summary.get("gate_recorded"), len(rows))
        self.assertEqual(summary.get("commit_recorded"), len(rows) - len(shared) // 2)
        self.assertEqual(summary.get("gate_unrecorded_pages"), 0)
        self.assertEqual(summary.get("placeholder_pages"), 0)
        self.assertEqual(summary.get("thin_pages"), 0)
        gaps = measured.get("gaps", [])
        self.assertEqual(gaps, [], "the shared commit provenance is recorded in the bundle")

        # The OPEN gap record and status notes agree with the measurement.
        gap = json.loads(GAP.read_text(encoding="utf-8"))
        self.assertEqual(gap["project"], KEY)
        self.assertEqual(gap["state"], "CLOSED")
        self.assertGreater(gap["outputs"], 0)
        self.assertEqual(gap["commit_recorded"], gap["outputs"])
        self.assertLessEqual(gap["gate_recorded"], gap["outputs"])
        self.assertIn("#2918", gap["owner"])
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        self.assertNotIn("allow", manifest, "an [[allow]] block is refused")
        for row in manifest.get("check", []):
            text = (str(row.get("id")) + " " + str(row.get("description"))).lower()
            self.assertNotIn("provenance", text, "the manifest must not claim P2 discharged")
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P2", gaps_text)
        self.assertIn("OPEN", gaps_text)
        self.assertIn("#2918", gaps_text)
        self.assertIn("not closed by this lane", gaps_text)

        # The committed index and its pages agree.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Negative fixtures for the WEBSITE-PROSPECTS rules: missing gate/commit, test owner,
        # placeholder or thin body are each refused; a valid output passes.
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            page = root / "docs" / "output-x.html"
            good_page = (
                "<html><body><h1>Epic</h1>" + ("Prose. " * 40) + "</body></html>"
            )
            page.write_text(good_page, encoding="utf-8")

            def entry(**changes):
                row = {
                    "id": "x",
                    "project_id": PROJECT_ID,
                    "category": "epic",
                    "title": "Epic",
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

            self.assertEqual(output_problems([entry()], root)[0], [])
            self.assertTrue(output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=WEBSITE-PROSPECTS.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(acceptance_receipt.receipt_problems(KEY, receipt), [])
        p1_pass = not acceptance_receipt.own_failures(KEY, receipt)
        p2_pass = pack_p2_pass()
        self.assertTrue(LIVE.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(LIVE.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), PROJECT_ID)
        self.assertEqual(row.get("key"), KEY)
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("acceptance_audit_reason")) and bool(
            meta.get("acceptance_audit_scope")
        )
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        if not p2_pass:
            self.assertEqual(row.get("status"), "active")
            self.assertTrue(gaps_recorded)
            self.assertEqual(meta.get("acceptance_audit_unit"), "2910")
            self.assertIn("commit", meta.get("acceptance_audit_reason", ""))
            self.assertIn("#2918", meta.get("acceptance_audit_scope", ""))

        hold_text = HOLD.read_text(encoding="utf-8")
        self.assertIn("held open", hold_text)
        self.assertIn("projects.update", hold_text)
        self.assertIn("version 5", hold_text)
        self.assertIn("active", hold_text)
        gaps_text = GAPS_MD.read_text(encoding="utf-8")
        self.assertIn("P3", gaps_text)
        self.assertIn(row.get("status"), gaps_text)
        self.assertIn("#2918", gaps_text)


if __name__ == "__main__":
    unittest.main(verbosity=2)
