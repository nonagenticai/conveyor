#!/usr/bin/env python3
"""#2878 — S13 acceptance, output provenance and live status truth.

@verify=S13.1 — the declared gate is discharged by an executable capability check
@verify=S13.2 — every closure output names its real gate and commit
@verify=S13.3 — the live status is corrected to the measured state

The tags are the PR contract's bindings; each test runs the scenario positively on the
repository state and negatively on isolated fixtures that must be refused.

    python3 scripts/ci/tests/test_audit_s13.py
"""

from __future__ import annotations

import contextlib
import copy
import html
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
S13_ID = "01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e"
MANIFEST = ROOT / "acceptance" / "programme" / "S13.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S13.json"
READBACK = ROOT / "docs" / "evidence" / "rework" / "S13" / "2026-12-16-projects-get.json"
OUTPUTS_EVIDENCE = (
    ROOT / "docs" / "evidence" / "rework" / "S13" / "2026-12-16-outputs-provenance.json"
)
GATE_SCRIPT = ROOT / "scripts" / "check-s13-process-gate.py"
PACK = ROOT / "docs" / "design"
OUTPUTS_JS = PACK / "docs" / "outputs.js"
CHECK_OUTPUTS = PACK / "scripts" / "check-outputs.cjs"
FORBIDDEN_OWNERS = {"fr test", "conveyor-e2e"}
PLACEHOLDER = re.compile(
    r"\b(?:TODO|TBD|FIXME|COMING SOON|lorem ipsum)\b|PLACEHOLDER|to be (?:written|completed|filled|authored)",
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


def visible_text(page: str) -> str:
    stripped = re.sub(r"<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>", " ", page, flags=re.S | re.I)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", stripped))).strip()


def evaluate_output(entry: dict, page: str | None) -> list[str]:
    """Every problem with one output's provenance, owner or body."""
    problems: list[str] = []
    provenance = entry.get("provenance")
    if not isinstance(provenance, dict):
        return ["an output carries no provenance"]
    gate = provenance.get("gate")
    if not isinstance(gate, str) or not gate.strip():
        problems.append("an output carries no recorded gate")
    commit = provenance.get("commit")
    if not isinstance(commit, str) or not commit.strip():
        problems.append("an output carries no recorded commit")
    owner = provenance.get("owner") or entry.get("author")
    if not isinstance(owner, str) or not owner.strip():
        problems.append("an output carries no owner")
    elif owner.strip().lower() in FORBIDDEN_OWNERS:
        problems.append(f"an output owner {owner!r} is a test identity")
    if page is None:
        problems.append("the output page is missing")
        return problems
    if "Gate unrecorded" in page:
        problems.append("the page renders Gate unrecorded")
    if 'data-provenance-gate="unrecorded"' in page:
        problems.append("the page renders an unrecorded gate")
    if 'data-provenance-commit="unrecorded"' in page:
        problems.append("the page renders an unrecorded commit")
    text = visible_text(page)
    if PLACEHOLDER.search(text):
        problems.append(f"the output body carries a placeholder marker: {PLACEHOLDER.findall(text)}")
    if "rendered svg" not in str(entry.get("title") or "").lower() and len(text.split()) < 120:
        problems.append(f"the output body is thin ({len(text.split())} words)")
    return problems


def measure_pack_problems() -> dict:
    """Measure the materialised pack's S13 outputs against the provenance rule."""
    if not OUTPUTS_JS.is_file():
        return {"materialised": False}
    index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
    if not isinstance(index, dict):
        return {"materialised": True, "index_parse": False}
    outputs = index.get("outputs") or []
    s13 = [row for row in outputs if row.get("project_id") == S13_ID]
    rows: list[dict] = []
    counts = {
        "total": len(s13),
        "with_gate": 0,
        "with_commit": 0,
        "placeholders": 0,
        "test_identity_owners": 0,
        "thin": 0,
        "retrospective": 0,
    }
    for entry in s13:
        provenance = entry.get("provenance") or {}
        gate = isinstance(provenance.get("gate"), str) and provenance["gate"].strip()
        commit = isinstance(provenance.get("commit"), str) and provenance["commit"].strip()
        if gate:
            counts["with_gate"] += 1
        if commit:
            counts["with_commit"] += 1
        rel = entry.get("path")
        page_path = (PACK / rel) if isinstance(rel, str) and rel else None
        page_exists = bool(page_path and page_path.is_file())
        page = page_path.read_text(encoding="utf-8", errors="replace") if page_exists else ""
        owner = str(provenance.get("owner") or entry.get("author") or "")
        if owner.strip().lower() in FORBIDDEN_OWNERS:
            counts["test_identity_owners"] += 1
        hits = sorted(set(PLACEHOLDER.findall(visible_text(page))))
        if hits:
            counts["placeholders"] += 1
        words = len(visible_text(page).split())
        rendered_svg = "rendered svg" in str(entry.get("title") or "").lower()
        is_thin = page_exists and words < 120 and not rendered_svg
        if is_thin:
            counts["thin"] += 1
        if "retrospective" in str(entry.get("title") or "").lower():
            counts["retrospective"] += 1
        rows.append(
            {
                "id": entry.get("id"),
                "category": entry.get("category"),
                "title": entry.get("title"),
                "path": rel,
                "author": entry.get("author"),
                "page_exists": page_exists,
                "page_words": words,
                "page_is_rendered_svg": rendered_svg,
                "placeholder_hits": hits,
                "provenance": provenance,
            }
        )
    return {"materialised": True, "rows": rows, "counts": counts}


def status_rule(status: str, p1_pass: bool, p2_pass: bool, gaps_recorded: bool) -> bool:
    """Closed only when P1 and P2 pass; otherwise active with the gaps recorded."""
    if status == "closed":
        return p1_pass and p2_pass
    if status == "active":
        return gaps_recorded or (p1_pass and p2_pass)
    return False


class DeclaredGateTests(unittest.TestCase):
    def test_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """@verify=S13.1 — the manifest binds a clause-bound check that exits 0."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        project = manifest["project"]
        self.assertIn("S13-process-gate", project["gate_checks"])
        rows = [row for row in manifest["check"] if row.get("id") == "S13-process-gate"]
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0].get("kind"), "command")
        self.assertIn("check-s13-process-gate.py", rows[0].get("command", ""))
        self.assertIn("--self-test", rows[0].get("command", ""))

        # Positive: the capability check exits 0 against the repository's named tests and data.
        completed = subprocess.run(
            [sys.executable, "-I", str(GATE_SCRIPT), "--self-test"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        self.assertIn("6 clauses and 21 tests are mapped and bound", completed.stdout)
        self.assertIn("ledger 348 rows (280 matrix targets, 0 delta)", completed.stdout)
        self.assertIn("Postgres-only limb without REDIS_URL", completed.stdout)

        module = load_by_path("check_s13_process_gate", GATE_SCRIPT)
        self.assertEqual(module.mapping_problems(), [])
        self.assertEqual(module.binding_problems(), [])
        self.assertEqual(module.data_problems(), [])

        # Positive verify-project fixture: the manifest gate is discharged when every
        # gate_check passes; negative: losing the capability check reds the gate by name.
        verify_project = load_by_path("verify_project_s13", ROOT / "scripts" / "verify-project.py")
        real_manifest = verify_project.load_manifest(MANIFEST)
        row = {"status": "closed"}
        checks = [{"id": identifier, "result": "pass"} for identifier in project["gate_checks"]]
        required, problem = verify_project.gate_problem(real_manifest, row, checks)
        self.assertTrue(required)
        self.assertIsNone(problem)
        missing = [item for item in checks if item["id"] != "S13-process-gate"]
        required, problem = verify_project.gate_problem(real_manifest, row, missing)
        self.assertTrue(required)
        self.assertIn("S13-process-gate", problem)
        failed = copy.deepcopy(checks)
        for item in failed:
            if item["id"] == "S13-process-gate":
                item["result"] = "fail"
        required, problem = verify_project.gate_problem(real_manifest, row, failed)
        self.assertIn("S13-process-gate", problem)

        # Negative fixtures for the mapping: an invented test and an unmapped clause are refused.
        original = module.CLAUSES
        try:
            invented = dict(original)
            invented["the judge proves accept, reject-rerun, the two-reject BLOCK and the outage wait"] = (
                ("crates/actions/tests/judge.rs", "an_invented_test"),
            )
            module.CLAUSES = invented
            problems = module.mapping_problems()
            self.assertTrue(any("an_invented_test" in problem for problem in problems), problems)

            dropped = {
                clause: tests
                for clause, tests in original.items()
                if clause != "the bus proves duplicate idempotency, re-delivery after `FLUSHALL` and the DLQ"
            }
            module.CLAUSES = dropped
            problems = module.mapping_problems()
            self.assertTrue(
                any("duplicate idempotency" in problem for problem in problems), problems
            )
        finally:
            module.CLAUSES = original

        # Negative fixtures for the data invariants: a delta cell, a missing matrix target, and
        # a Redis-armed test config are each refused.
        original_dispositions = module.DISPOSITIONS
        original_catalogue = module.CATALOGUE_MANIFEST
        original_support = module.TEST_SUPPORT
        with tempfile.TemporaryDirectory() as tmp:
            temp = Path(tmp)
            delta_ledger = temp / "flow-dispositions.tsv"
            text = original_dispositions.read_text(encoding="utf-8").splitlines()
            cells = text[0].split("\t")
            cells[-1] = "delta:unresolved"
            text[0] = "\t".join(cells)
            delta_ledger.write_text("\n".join(text) + "\n", encoding="utf-8")
            module.DISPOSITIONS = delta_ledger
            try:
                problems = module.data_problems()
                self.assertTrue(any("`delta:`" in problem for problem in problems), problems)
            finally:
                module.DISPOSITIONS = original_dispositions

            short_manifest = temp / "manifest.yaml"
            lines = original_catalogue.read_text(encoding="utf-8").splitlines()
            first_entry = next(index for index, line in enumerate(lines) if "{key:" in line)
            lines.pop(first_entry)
            short_manifest.write_text("\n".join(lines) + "\n", encoding="utf-8")
            module.CATALOGUE_MANIFEST = short_manifest
            try:
                problems = module.data_problems()
                self.assertTrue(any("entries for" in problem for problem in problems), problems)
            finally:
                module.CATALOGUE_MANIFEST = original_catalogue

            armed_support = temp / "mod.rs"
            support_text = original_support.read_text(encoding="utf-8")
            marker = '    Config::from_lookup(move |key| match key {\n        "DATABASE_URL"'
            self.assertIn(marker, support_text)
            armed_support.write_text(
                support_text.replace(
                    marker,
                    '    Config::from_lookup(move |key| match key {\n        "REDIS_URL" => Some("redis://127.0.0.1".into()),\n        "DATABASE_URL"',
                    1,
                ),
                encoding="utf-8",
            )
            module.TEST_SUPPORT = armed_support
            try:
                problems = module.data_problems()
                self.assertTrue(any("REDIS_URL" in problem for problem in problems), problems)
            finally:
                module.TEST_SUPPORT = original_support

        # Negative fixture for the manifest binding: dropping the check from gate_checks reds it.
        original_manifest = module.MANIFEST
        with tempfile.TemporaryDirectory() as tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S13-process-gate"]', "]")
            path = Path(tmp) / "S13.toml"
            path.write_text(text, encoding="utf-8")
            module.MANIFEST = path
            try:
                problems = module.binding_problems()
                self.assertTrue(any("S13-process-gate" in problem for problem in problems), problems)
            finally:
                module.MANIFEST = original_manifest

        # --check validates a content-bound receipt against the snapshot being verified.
        original_evidence = module.EVIDENCE
        previous_snapshot = os.environ.get("VERIFY_SNAPSHOT")
        with tempfile.TemporaryDirectory() as tmp:
            empty_path = Path(tmp) / "S13-empty.json"
            empty_path.write_text(json.dumps({"checks": []}), encoding="utf-8")
            module.EVIDENCE = empty_path
            try:
                with contextlib.redirect_stderr(io.StringIO()):
                    self.assertNotEqual(module.check(), 0)
                good = module.gate_evidence.stage_receipt_fixture(
                    module.ROOT,
                    vars(module),
                    json.loads(RECEIPT.read_text(encoding="utf-8")),
                    tmp,
                    snapshot_sha="f" * 40,
                )
                good_path = Path(tmp) / "S13.json"
                good_path.write_text(json.dumps(good), encoding="utf-8")
                module.EVIDENCE = good_path
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(module.check(), 0)
            finally:
                module.EVIDENCE = original_evidence
                if previous_snapshot is None:
                    os.environ.pop("VERIFY_SNAPSHOT", None)
                else:
                    os.environ["VERIFY_SNAPSHOT"] = previous_snapshot

        # The committed fresh-evidence receipt shows the capability check passed.
        self.assertTrue(RECEIPT.is_file(), "the refreshed S13 receipt is missing")
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        by_id = {check.get("id"): check for check in receipt.get("checks", [])}
        self.assertEqual(by_id["S13-process-gate"]["result"], "pass")


class OutputProvenanceTests(unittest.TestCase):
    def test_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S13.2 — every S13 output carries its real gate, commit and owner."""
        # Positive fixture: recorded gate, commit, owner and a substantive body.
        body = " ".join(["The S13 process engine records one judged step per ordered stage."] * 20)
        positive = {
            "id": "x",
            "project_id": S13_ID,
            "category": "closure-review",
            "title": "Closure review",
            "author": "georgiedekker",
            "provenance": {"gate": "g-1", "commit": "abc123", "owner": "georgiedekker"},
        }
        good_page = f"<html><body>{body}</body></html>"
        self.assertEqual(evaluate_output(positive, good_page), [])

        # Negative fixtures: no provenance, no gate, no commit, test identity, placeholder, thin.
        self.assertTrue(evaluate_output({"author": "georgiedekker"}, good_page))
        self.assertTrue(
            evaluate_output(
                {**positive, "provenance": {"commit": "abc123", "owner": "georgiedekker"}},
                good_page,
            )
        )
        self.assertTrue(
            evaluate_output(
                {**positive, "provenance": {"gate": "g-1", "owner": "georgiedekker"}}, good_page
            )
        )
        self.assertTrue(
            evaluate_output(
                {**positive, "provenance": {"gate": "g-1", "commit": "abc123", "owner": "FR Test"}},
                good_page,
            )
        )
        self.assertTrue(
            evaluate_output(positive, "<html><body>TODO author this section</body></html>")
        )
        self.assertTrue(evaluate_output(positive, "<html><body>Too short.</body></html>"))
        self.assertTrue(
            evaluate_output(
                positive,
                '<html><body><dl data-provenance-commit="unrecorded"></dl></body></html>',
            )
        )

        # The repository's output-index checker runs green on the materialised pack and on its
        # self-test (the shared gate/commit rule is delivered by #2918; this script holds the
        # index/pages agreement).
        if not OUTPUTS_JS.is_file():
            self.skipTest("the design pack is not materialised in this checkout; the committed receipt and evidence stand")
        node = subprocess.run(
            ["node", str(CHECK_OUTPUTS), "--self-test"], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(node.returncode, 0, node.stdout + node.stderr)
        check = subprocess.run(
            ["node", str(CHECK_OUTPUTS)], cwd=ROOT, capture_output=True, text=True
        )
        self.assertEqual(check.returncode, 0, check.stdout + check.stderr)

        # The committed measurement records every S13 output and the measured gap honestly.
        self.assertTrue(OUTPUTS_EVIDENCE.is_file(), "the S13 output-provenance evidence is missing")
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("project"), "S13")
        self.assertEqual(evidence.get("project_id"), S13_ID)
        rows = evidence.get("outputs") or []
        counts = evidence.get("counts") or {}
        self.assertGreater(len(rows), 0)
        self.assertEqual(counts.get("total"), len(rows))
        measured_gate = sum(
            1
            for row in rows
            if isinstance((row.get("provenance") or {}).get("gate"), str)
            and (row.get("provenance") or {}).get("gate", "").strip()
        )
        measured_commit = sum(
            1
            for row in rows
            if isinstance((row.get("provenance") or {}).get("commit"), str)
            and (row.get("provenance") or {}).get("commit", "").strip()
        )
        self.assertEqual(counts.get("with_gate"), measured_gate)
        self.assertEqual(counts.get("with_commit"), measured_commit)
        self.assertEqual(counts.get("with_gate"), len(rows), "every S13 output records its gate")
        self.assertEqual(counts.get("placeholders"), 0)
        self.assertEqual(counts.get("test_identity_owners"), 0)
        measured_thin = sum(
            1
            for row in rows
            if row.get("page_exists")
            and not row.get("page_is_rendered_svg")
            and row.get("page_words", 0) < 120
        )
        self.assertEqual(counts.get("thin"), measured_thin)
        for row in rows:
            self.assertTrue(row.get("page_exists"), row.get("id"))
            self.assertEqual(row.get("placeholder_hits"), [], row.get("id"))
            self.assertGreater(row.get("page_words", 0), 20, row.get("id"))
        gaps = " ".join(evidence.get("remaining_gaps") or []).lower()
        if measured_commit < len(rows):
            self.assertIn("commit", gaps)
            self.assertIn("shared", gaps)
        if counts.get("retrospective", 0) > 0:
            self.assertIn("retrospective", gaps)
        if counts.get("thin", 0) > 0:
            self.assertIn("thin", gaps)

        # When the design pack is materialised, re-measure every S13 page against the real checker.
        if OUTPUTS_JS.is_file():
            live = measure_pack_problems()
            self.assertTrue(live.get("materialised"))
            for key, value in counts.items():
                if key != "with_commit":
                    self.assertEqual(live["counts"].get(key), value, key)
            self.assertEqual(
                live["counts"].get("with_commit"),
                live["counts"].get("total"),
                "the fresh snapshot records commit provenance on every S13 output",
            )
            index = parse_outputs_index(OUTPUTS_JS.read_text(encoding="utf-8"))
            entries = {
                entry["id"]: entry
                for entry in (index.get("outputs") or [])
                if entry.get("project_id") == S13_ID
            }
            self.assertEqual(set(entries), {row["id"] for row in rows})
            rows_by_id = {row["id"]: row for row in rows}
            for entry_id, entry in entries.items():
                page_path = PACK / entry["path"]
                self.assertTrue(page_path.is_file(), entry_id)
                page = page_path.read_text(encoding="utf-8", errors="replace")
                problems = evaluate_output(entry, page)
                expected = set()
                if not (entry.get("provenance") or {}).get("commit"):
                    expected = {
                        "an output carries no recorded commit",
                        "the page renders an unrecorded commit",
                    }
                recorded = rows_by_id[entry_id]
                if (
                    not recorded.get("page_is_rendered_svg")
                    and recorded.get("page_words", 0) < 120
                ):
                    expected.add(f"the output body is thin ({recorded['page_words']} words)")
                self.assertEqual(set(problems) - expected, set(), entry_id)


class StatusTruthTests(unittest.TestCase):
    def test_live_status_matches_measured_delivery(self) -> None:
        """@verify=S13.3 — closed only when P1 and P2 pass; otherwise active with gaps."""
        self.assertTrue(status_rule("closed", True, True, False))
        self.assertFalse(status_rule("closed", False, True, True))
        self.assertFalse(status_rule("closed", True, False, True))
        self.assertTrue(status_rule("active", False, True, True))
        self.assertFalse(status_rule("active", False, True, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        checks = {check.get("id"): check for check in receipt.get("checks", [])}
        p1_pass = (
            receipt.get("verdict") == "green"
            and receipt.get("failures") == []
            and checks.get("gate", {}).get("result") == "pass"
            and checks.get("S13-process-gate", {}).get("result") == "pass"
        )
        evidence = json.loads(OUTPUTS_EVIDENCE.read_text(encoding="utf-8"))
        counts = evidence.get("counts") or {}
        total = counts.get("total") or 0
        p2_pass = (
            total > 0
            and counts.get("with_gate") == total
            and counts.get("with_commit") == total
            and counts.get("placeholders") == 0
            and counts.get("test_identity_owners") == 0
            and counts.get("thin") == 0
            and counts.get("retrospective", 0) == 0
        )
        self.assertTrue(READBACK.is_file(), "the live projects.get read-back is missing")
        readback = json.loads(READBACK.read_text(encoding="utf-8"))
        row = readback.get("project", readback)
        self.assertEqual(row.get("id"), S13_ID)
        self.assertEqual(row.get("key"), "S13")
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
        self.assertEqual(checks.get("S13-review", {}).get("result"), "pass")
        if not p1_pass:
            failures = " ".join(receipt.get("failures") or [])
            self.assertNotIn("S13-review", failures)
            self.assertIn("std-safe-epic-s13:S13", failures)
            self.assertIn("seed_live_drift:S13", failures)
        if not p2_pass:
            self.assertIn("commit", str(meta.get("reopen_reason") or "").lower())


if __name__ == "__main__":
    unittest.main(verbosity=2)
