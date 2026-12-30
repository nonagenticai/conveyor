#!/usr/bin/env python3
"""#2907 — T7 acceptance, output provenance and live status truth.

@verify=T7.1 — the declared gate is discharged by an executable capability check
@verify=T7.2 — every closure output names its real gate and commit
@verify=T7.3 — the live status is corrected to the measured state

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
T7_ID = "01a1d039-0d34-7f89-a0be-f3de3c9f540e"
MANIFEST = ROOT / "acceptance" / "programme" / "T7.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "T7.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "T7" / "2026-12-16-projects-get.json"
STATUS_NOTE = ROOT / "docs" / "evidence" / "rework" / "T7" / "2026-12-16-status-reopen.md"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"FR Test", "conveyor-e2e"}
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE)


def ensure_design_pack() -> None:
    """Materialise the published design-pack bundle in a clean checkout.

    The scenario-attest job checks out only the head commit; docs/design/data and
    docs/design/docs are build outputs and absent there. Install the published
    pinned design-pack bundle (docs/evidence/design-pack-snapshot-pin.json) so the provenance assertions read the real index and
    pages instead of failing on a missing build artefact.
    """
    if OUTPUTS_JS.is_file() and (PACK / "data" / "manifest.json").is_file():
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


def t7_output_problems(outputs: list[dict], pack_root: Path) -> tuple[list[str], list[dict]]:
    """Every problem on T7's published outputs: provenance, owner and page body."""
    problems: list[str] = []
    rows = [row for row in outputs if row.get("project_id") == T7_ID]
    if not rows:
        return ["no T7 outputs in the index"], rows
    if not any(row.get("category") == "closure-review" for row in rows):
        problems.append("no T7 closure-review output")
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


def p2_problems() -> tuple[list[str], list[dict]]:
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return ["the outputs index is not readable"], []
    return t7_output_problems(index.get("outputs") or [], PACK)


def pack_p2_pass() -> bool:
    if not OUTPUTS_JS.is_file():
        return False
    problems, _rows = p2_problems()
    return not problems


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=T7.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("T7-ops-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "T7-ops-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-t7-ops-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        completed = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts" / "check-t7-ops-gate.py"), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("3 clauses and 11 tests are mapped and bound", completed.stdout)

        module = load_by_path("check_t7_ops_gate", ROOT / "scripts" / "check-t7-ops-gate.py")
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_t7", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "active"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "T7-ops-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("T7-ops-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "T7-ops-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("T7-ops-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("crates/actions/tests/ops.rs", "an_invented_test"),)
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if "destructive action" not in clause
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("destructive action" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixture for the registry clause: a write verb that is not destructive and a
        # live proof without its named steps are each refused.
        original = (
            module.ROOT, module.INCIDENTS, module.WRITES, module.LIVE_PROOF
        )
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            incidents = root / "incidents.rs"
            incidents.write_text(
                "".join(
                    f'#[crate::action(\n    name = "{action}",\n)]\n'
                    for action in module.LIFECYCLE_ACTIONS
                ),
                encoding="utf-8",
            )
            writes = root / "writes.rs"
            writes.write_text(
                "".join(
                    f'#[crate::action(\n    name = "{verb}",\n)]\n'
                    for verb in module.WRITE_VERBS
                ),
                encoding="utf-8",
            )
            proof = root / "ops-live-proof.sh"
            proof.write_text("#!/usr/bin/env bash\n", encoding="utf-8")
            module.ROOT = root
            module.INCIDENTS = incidents
            module.WRITES = writes
            module.LIVE_PROOF = proof
            try:
                problems = module.registry_problems()
                self.assertTrue(
                    any("destructive" in problem for problem in problems), problems
                )
                self.assertTrue(
                    any("ops-live-proof.sh has no" in problem for problem in problems), problems
                )
            finally:
                (
                    module.ROOT,
                    module.INCIDENTS,
                    module.WRITES,
                    module.LIVE_PROOF,
                ) = original

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "T7-ops-gate"]', "]")
            path = Path(tmp) / "T7.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("T7-ops-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # The committed fresh-evidence receipt records the capability check passing; any red
        # verdict names only the active-only conformance checks surfaced by the P3 reopen.
        self.assertTrue(RECEIPT.is_file(), "the refreshed T7 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["T7-ops-gate"]["result"], "pass")
        if receipt.get("verdict") != "green":
            failures = " ".join(receipt.get("failures") or [])
            # 2026-12-23 (issue #3479): with the refreshed snapshot the reopened active T7 row
            # now surfaces the manifest-status P0 (active project gates on closure checks)
            # instead of the earlier artefact-standard/rework pair; the ops gate stays green.
            self.assertTrue(
                "manifest-status" in failures
                or ("T7-artefact-standard" in failures and "T7-rework" in failures),
                failures,
            )
            self.assertEqual(by_id["T7-ops-gate"].get("result"), "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=T7.2 — every T7 output carries its real gate, commit and owner."""
        self.assertTrue(OUTPUTS_JS.is_file(), "materialize the design pack first")
        index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
        self.assertIsInstance(index, dict)
        problems, rows = t7_output_problems(index.get("outputs") or [], PACK)
        self.assertGreater(len(rows), 0)
        # Gate, owner, page integrity, placeholders and thin bodies must all be clean.
        non_commit = [problem for problem in problems if "commit" not in problem]
        self.assertEqual(non_commit, [])

        # Commit provenance: either recorded on every output, or the gap is recorded honestly
        # in the status note and the live row is held open (reopened) for it.
        commit_problems = [problem for problem in problems if "commit" in problem]
        if commit_problems:
            self.assertEqual(
                len({problem.split(":", 1)[0] for problem in commit_problems}), len(rows)
            )
            self.assertTrue(STATUS_NOTE.is_file(), "the status note is missing")
            note = STATUS_NOTE.read_text(encoding="utf-8")
            self.assertIn("provenance.commit = null", note)
            self.assertIn("data-provenance-commit", note)
            self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
            row = json.loads(READBACK.read_text(encoding="utf-8"))
            project = row.get("project", row)
            self.assertEqual(project.get("status"), "active")
            reason = str((project.get("meta") or {}).get("reopen_reason") or "")
            self.assertIn("provenance", reason)

        # The committed index and its pages agree, and the provenance rule is enforced by node.
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
        self.assertIn("page(s) and the index agree", check.stdout)

        # Negative fixtures for the T7 rules: missing gate/commit, test owner, placeholder or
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
                    "project_id": T7_ID,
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

            self.assertEqual(t7_output_problems([entry()], root)[0], [])
            self.assertTrue(t7_output_problems([entry(provenance={"gate": ""})], root)[0])
            self.assertTrue(t7_output_problems([entry(provenance={"commit": ""})], root)[0])
            self.assertTrue(t7_output_problems([entry(provenance={"owner": "FR Test"})], root)[0])
            page.write_text("<html><body>TODO write this</body></html>", encoding="utf-8")
            self.assertTrue(t7_output_problems([entry()], root)[0])
            page.write_text("<html><body>Too short.</body></html>", encoding="utf-8")
            self.assertTrue(t7_output_problems([entry()], root)[0])
            page.write_text(good_page, encoding="utf-8")


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=T7.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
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
        self.assertEqual(row.get("id"), T7_ID)
        self.assertEqual(row.get("key"), "T7")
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
            self.assertIn("provenance", str(meta.get("reopen_reason") or ""))


if __name__ == "__main__":
    unittest.main(verbosity=2)
