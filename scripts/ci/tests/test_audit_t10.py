#!/usr/bin/env python3
"""#2890 — T10 acceptance, output provenance and live status truth.

@verify=T10.1 — the declared gate is discharged by an executable capability check
@verify=T10.2 — every closure output carries recorded provenance (shared commit gap recorded)
@verify=T10.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on an isolated fixture that must be refused.
"""

from __future__ import annotations

import contextlib
import copy
import html
import importlib.util
import io
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
T10_ID = "01a1d039-0d36-70c1-a5e8-f50956c5e3f9"
MANIFEST = ROOT / "acceptance" / "programme" / "T10.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T10.json"
GATE_SCRIPT = ROOT / "scripts" / "check-t10-cadence-gate.py"
EVIDENCE_DIR = ROOT / "docs" / "evidence" / "rework" / "T10"
OUTPUTS_EVIDENCE = EVIDENCE_DIR / "2026-12-16-output-provenance.json"
READBACK = EVIDENCE_DIR / "2026-12-16-projects-get.json"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"fr test", "conveyor-e2e"}
PLACEHOLDER = re.compile(
    r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON|lorem ipsum|"
    r"to be (?:written|completed|filled|authored))\b",
    re.I,
)


def load_by_path(name: str, path: pathlib.Path):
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


def plain_text(page: str) -> str:
    stripped = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", page, flags=re.S | re.I)
    text = html.unescape(re.sub(r"<[^>]+>", " ", stripped))
    return re.sub(r"\s+", " ", text).strip()


def page_provenance(page: str, field: str) -> str | None:
    match = re.search(rf'data-provenance-{field}="([^"]*)"', page)
    return match.group(1).strip() if match else None


def evaluate_output(entry: dict, page: str | None, *, require_commit: bool = True) -> list[str]:
    """Every problem with one output's provenance, owner or body."""
    problems: list[str] = []
    provenance = entry.get("provenance")
    if not isinstance(provenance, dict):
        return ["an output carries no provenance"]
    gate = provenance.get("gate")
    commit = provenance.get("commit")
    if not isinstance(gate, str) or not gate.strip() or gate.strip() == "unrecorded":
        problems.append("an output carries no recorded gate")
    if require_commit and (
        not isinstance(commit, str) or not commit.strip() or commit.strip() in ("unrecorded", "unknown")
    ):
        problems.append("an output carries no recorded commit")
    owner = provenance.get("owner") or entry.get("author")
    if not isinstance(owner, str) or not owner.strip():
        problems.append("an output names no owner")
    elif owner.strip().lower() in FORBIDDEN_OWNERS:
        problems.append(f"the owner is a test identity: {owner!r}")
    author = entry.get("author")
    if author is not None:
        if not isinstance(author, str) or not author.strip():
            problems.append("an output names no author")
        elif author.strip().lower() in FORBIDDEN_OWNERS:
            problems.append(f"the author is a test identity: {author!r}")
    if page is not None:
        if "Gate unrecorded" in page:
            problems.append("the page renders Gate unrecorded")
        page_gate = page_provenance(page, "gate")
        if page_gate == "unrecorded":
            problems.append("the page renders an unrecorded gate")
        elif (
            page_gate
            and isinstance(gate, str)
            and gate.strip()
            and page_gate != gate.strip()
        ):
            problems.append("the page gate disagrees with the index")
        if require_commit and page_provenance(page, "commit") in ("unrecorded", "unknown", None):
            problems.append("the page renders an unrecorded commit")
        text = plain_text(page)
        hits = PLACEHOLDER.findall(text)
        if hits:
            problems.append("placeholder text in the body: " + ", ".join(sorted({h.lower() for h in hits})))
        words = len(text.split())
        rendered_svg = "<svg" in page.lower() or "attachment-" in page
        if words < 120 and not rendered_svg:
            problems.append(f"thin placeholder body ({words} words)")
    return problems


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T10.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T10-cadence-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T10-cadence-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t10-cadence-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))
        self.assertEqual(rows[0].get("severity"), "P0")
        self.assertIn("T10-live-governance", project["gate_checks"])
        live_rows = [row for row in manifest["check"] if row.get("id") == "T10-live-governance"]
        self.assertEqual(len(live_rows), 1)
        self.assertEqual(live_rows[0].get("kind"), "command")
        self.assertIn("t10_live_governance.sh", live_rows[0].get("command", ""))
        self.assertEqual(live_rows[0].get("severity"), "P0")

        # Positive: the capability check exits 0 against the repository's named tests.
        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("5 clauses and 18 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t10_cadence_gate", GATE_SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the gate is discharged when every gate_check passes;
        # negative: losing or failing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t10", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T10-cadence-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T10-cadence-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T10-cadence-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T10-cadence-gate", problem)

        # Negative fixtures for the mapping: an invented test, an unmapped clause, a hollow
        # test and a silently ignored test are each refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["PI planning materialises cards from the backlog by WSJF within WIP"] = (
                ("crates/store/tests/programme_cadence.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "retro produces lessons"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(any("retro produces lessons" in problem for problem in problems), problems)

            with tempfile.TemporaryDirectory() as tmp:
                fixture = pathlib.Path(tmp) / "fixture.rs"
                fixture.write_text(
                    "#[tokio::test]\nasync fn hollow() {\n    let _ = 1;\n}\n",
                    encoding="utf-8",
                )
                hollow = dict(original)
                hollow["retro produces lessons"] = (("crates/store/tests/programme_cadence.rs", "materialisation_respects_wip_slots"), (str(fixture), "hollow"))
                module.CLAUSES = hollow
                problems = module.mapping_problems()
                self.assertTrue(any("carries no assertion" in problem for problem in problems), problems)

                fixture.write_text(
                    "#[ignore]\n#[tokio::test]\nasync fn ignored() {\n    assert!(true);\n}\n",
                    encoding="utf-8",
                )
                ignored = dict(original)
                ignored["retro produces lessons"] = (("crates/store/tests/programme_cadence.rs", "materialisation_respects_wip_slots"), (str(fixture), "ignored"))
                module.CLAUSES = ignored
                problems = module.mapping_problems()
                self.assertTrue(any("is ignored" in problem for problem in problems), problems)
        finally:
            module.CLAUSES = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T10-cadence-gate"', "")
            path = pathlib.Path(tmp) / "T10.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T10-cadence-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt shows the capability check passed and records
        # the remaining governance red honestly.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T10 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T10-cadence-gate"]["result"], "pass")
        self.assertEqual(by_id["T10-charter"]["result"], "pass")
        self.assertEqual(by_id["T10-review"]["result"], "pass")
        self.assertEqual(by_id["T10-product"]["result"], "pass")
        self.assertEqual(receipt.get("verdict"), "green", receipt.get("failures"))
        self.assertEqual(receipt.get("failures"), [])
        self.assertEqual(by_id["T10-artefact-standard"]["result"], "pass")
        self.assertEqual(by_id["T10-rework"]["result"], "pass")
        self.assertTrue(receipt["snapshot"].get("git_sha"))


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_carries_recorded_provenance(self) -> None:
        """@verify=T10.2 — every T10 output carries its gate, commit (or shared gap) and owner."""
        body = " ".join(["The cadence records one WSJF-ordered backlog within the WIP slots."] * 20)
        positive = {
            "id": "x",
            "provenance": {"gate": "g-1", "commit": "abc123", "owner": "georgiedekker"},
            "author": "georgiedekker",
            "title": "Closure review — T10",
        }
        good_page = (
            '<html><body data-provenance-gate="g-1" data-provenance-commit="abc123">'
            f"{body}</body></html>"
        )
        self.assertEqual(evaluate_output(positive, good_page), [])

        negatives = {
            "no provenance": ({"author": "georgiedekker"}, good_page),
            "no gate": (
                {"provenance": {"commit": "abc123", "owner": "georgiedekker"}, "author": "georgiedekker"},
                good_page,
            ),
            "no commit": (
                {"provenance": {"gate": "g-1", "owner": "georgiedekker"}, "author": "georgiedekker"},
                good_page,
            ),
            "test owner": (
                {"provenance": {"gate": "g-1", "commit": "abc123", "owner": "FR Test"}, "author": "FR Test"},
                good_page,
            ),
            "todo body": (positive, f"<html><body>{body} TODO: author this section</body></html>"),
            "thin body": (positive, "<html><body>short</body></html>"),
            "unrecorded page commit": (
                positive,
                f'<html><body data-provenance-gate="g-1" data-provenance-commit="unrecorded">{body}</body></html>',
            ),
            "Gate unrecorded": (
                positive,
                f'<html><body data-provenance-gate="g-1" data-provenance-commit="abc123">Gate unrecorded {body}</body></html>',
            ),
        }
        for label, (entry, page) in negatives.items():
            self.assertTrue(evaluate_output(entry, page), label)

        node = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(node.returncode, 0, node.stdout + node.stderr)

        self.assertTrue(OUTPUTS_EVIDENCE.is_file(), OUTPUTS_EVIDENCE)
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "t10-output-provenance/v1")
        self.assertEqual(evidence.get("issue"), 2890)
        self.assertEqual(evidence.get("project"), "T10")
        self.assertEqual(evidence.get("project_id"), T10_ID)
        counts = evidence.get("counts") or {}
        rows = evidence.get("outputs") or []
        self.assertEqual(counts.get("total"), len(rows))
        self.assertEqual(len(rows), 44)
        self.assertEqual(counts.get("with_gate"), len(rows))
        self.assertEqual(counts.get("missing_gate"), 0)
        self.assertEqual(counts.get("missing_page"), 0)
        self.assertEqual(counts.get("placeholders"), 0)
        self.assertEqual(counts.get("thin_bodies"), 0)
        self.assertEqual(counts.get("test_identity_owners"), 0)
        self.assertEqual(counts.get("retrospective_titles"), 11)

        p2_closed = counts.get("with_commit") == len(rows)
        if p2_closed:
            self.assertEqual(counts.get("missing_commit"), 0)
            self.assertEqual(counts.get("page_commit_unrecorded"), 0)
        else:
            # The only open P2 item is the shared provenance.commit mechanism (#2918).
            self.assertEqual(counts.get("with_commit"), 0)
            self.assertEqual(counts.get("missing_commit"), len(rows))
            self.assertEqual(counts.get("page_commit_unrecorded"), len(rows))
            gaps = evidence.get("remaining_gaps") or []
            self.assertEqual(len(gaps), 1)
            self.assertEqual(gaps[0].get("part"), "P2")
            self.assertEqual(gaps[0].get("status"), "open_shared")
            self.assertIn("provenance.commit", gaps[0].get("gap", ""))
            self.assertIn("#2918", gaps[0].get("cause", ""))
        for row in rows:
            self.assertTrue(row.get("page_exists"), row.get("id"))
            self.assertEqual(row.get("placeholder_hits"), [], row.get("id"))
            self.assertEqual(evaluate_output(row, None, require_commit=p2_closed), [], row.get("id"))
            if not row.get("page_is_rendered_svg"):
                self.assertGreaterEqual(row.get("page_words", 0), 120, row.get("id"))

        # When the design pack is materialised, re-measure every T10 page against the real index.
        if OUTPUTS_JS.is_file():
            check = subprocess.run(
                ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
            )
            self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
            self.assertIn("page(s) and the index agree", check.stdout)
            index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
            self.assertIsInstance(index, dict)
            entries = {
                entry["id"]: entry
                for entry in (index.get("outputs") or [])
                if entry.get("project_id") == T10_ID
            }
            self.assertEqual(set(entries), {row["id"] for row in rows})
            for entry_id, entry in entries.items():
                page_path = PACK / entry["path"]
                self.assertTrue(page_path.is_file(), entry_id)
                page = page_path.read_text(encoding="utf-8", errors="replace")
                self.assertEqual(
                    evaluate_output(entry, page, require_commit=p2_closed), [], entry_id
                )


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T10.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        p1_pass = (
            receipt.get("verdict") == "green"
            and receipt.get("failures") == []
            and by_id.get("gate", {}).get("result") == "pass"
            and by_id.get("T10-cadence-gate", {}).get("result") == "pass"
        )
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        counts = evidence.get("counts") or {}
        total = counts.get("total") or 0
        p2_pass = (
            total > 0
            and counts.get("with_gate") == total
            and counts.get("with_commit") == total
            and counts.get("missing_page") == 0
            and counts.get("placeholders") == 0
            and counts.get("thin_bodies") == 0
            and counts.get("test_identity_owners") == 0
        )
        self.assertTrue(p1_pass, f"T10 receipt must be green on the fresh snapshot: {receipt.get('failures')}")
        self.assertTrue(p2_pass, "every T10 output must carry gate, commit and owner")

        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), T10_ID)
        self.assertEqual(row.get("key"), "T10")
        meta = row.get("meta") or {}
        gaps_recorded = bool(meta.get("reopen_reason")) and bool(meta.get("reopen_scope"))
        self.assertTrue(
            status_rule(str(row.get("status")), p1_pass, p2_pass, gaps_recorded),
            f"status {row.get('status')!r} contradicts P1={p1_pass} P2={p2_pass} "
            f"gaps={gaps_recorded}",
        )
        self.assertEqual(row.get("status"), "active")
        self.assertTrue(gaps_recorded)
        self.assertTrue(meta.get("reopen_cost"))
        self.assertTrue(meta.get("reopen_decision_ref"))
        reason_gaps = (meta.get("reopen_reason") or "") + " " + (meta.get("reopen_scope") or "")
        self.assertIn("T10-review", reason_gaps)
        self.assertIn("T10-product", reason_gaps)
        self.assertIn("provenance", reason_gaps)


if __name__ == "__main__":
    unittest.main(verbosity=2)
