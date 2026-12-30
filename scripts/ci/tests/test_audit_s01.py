#!/usr/bin/env python3
"""Acceptance tests for issue #2863 — S01 executable acceptance and provenance.

One real test per declared scenario, each with positive and negative fixtures:

    @verify=S01.1  the own gate passes on the installed snapshot (`OwnGate`)
    @verify=S01.2  every closure output names its real gate and commit
    @verify=S01.3  the live status is corrected to the measured state

Run directly or under unittest:

    python3 scripts/ci/tests/test_audit_s01.py
    python3 -m unittest scripts/ci/tests/test_audit_s01.py
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import acceptance_receipt  # noqa: E402 — the one consistency rule for an own receipt
PROJECT_ID = "01a1d039-0d27-724c-9bae-af96b2d926b1"
SCRIPT = ROOT / "scripts" / "check-s01-decision-record.py"
MANIFEST = ROOT / "acceptance" / "programme" / "S01.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S01.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "S01" / "output-provenance.json"
STATUS_READBACK = ROOT / "docs" / "evidence" / "rework" / "S01" / "project-status-readback.json"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
PACK_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
PLACEHOLDER_MARKERS = re.compile(
    r"\b(TODO|TBD|lorem ipsum|gate unrecorded|placeholder output)\b", re.IGNORECASE
)


def run(command: list[str], cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=str(cwd or ROOT),
        capture_output=True,
        text=True,
        timeout=120,
        check=False,
    )


def parse_index(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    marker = text.rfind("window.CONVEYOR_OUTPUTS")
    if marker < 0:
        raise AssertionError(f"{path} carries no CONVEYOR_OUTPUTS assignment")
    start = text.find("{", marker)
    end = text.rfind("}")
    return json.loads(text[start : end + 1])


def build_gate_fixture(base: Path, mutate=None) -> Path:
    data = base / "data"
    docs = base / "docs"
    data.mkdir(parents=True)
    docs.mkdir(parents=True)
    programme = {
        "projects": [
            {
                "key": "S01",
                "id": PROJECT_ID,
                "status": "closed",
                "meta": {
                    "closure_outputs": ["closure-review"],
                    "decision_record": {
                        "schema": "project-decision-record/1",
                        "summary": "S01 is closed through its one gate.",
                        "evidence": [{"kind": "contract", "id": "c1"}],
                    },
                },
            }
        ]
    }
    work = {
        "approvals": [
            {
                "id": "gate-1",
                "project_id": PROJECT_ID,
                "gate": "closure",
                "status": "approved",
                "requested_by": "u-requester",
                "created_at": "2026-11-21T17:42:39+00:00",
                "meta": {"target": f"project/{PROJECT_ID}/close"},
            }
        ],
        "approval_decisions": [
            {"approval_id": "gate-1", "decision": "approve", "approver_id": "u-approver"}
        ],
    }
    outputs = {
        "schema": "design-outputs/v1",
        "outputs": [
            {
                "id": "doc-1",
                "project_id": PROJECT_ID,
                "project_key": "S01",
                "category": "closure-review",
                "path": "docs/output-doc-1.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            }
        ],
    }
    page = {
        "body": (
            "<main><h1>Closure review — S01</h1>"
            "<p>The observable numbers are ADR 0001's measured table; the decision is CSR.</p>"
            "<p>Open items: Metrics 5–7 are not recoverable: metric 5 was captured once for "
            "CSR and never for SSR; metric 6 was skipped; metric 7's SSR set is two runs.</p>"
            "<p>Decision: close the project.</p></main>"
        )
    }
    if mutate is not None:
        mutate(programme, work, outputs, page)
    (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
    (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
    (docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
    )
    (docs / "output-doc-1.html").write_text(page["body"], encoding="utf-8")
    return data


def output_problems(
    outputs: list[dict], pages: dict[str, str]
) -> list[str]:
    """P2's pure rule: gate, commit, real owner and no placeholder content."""
    problems: list[str] = []
    for entry in outputs:
        provenance = entry.get("provenance") or {}
        ident = str(entry.get("id"))
        if not isinstance(provenance.get("gate"), str) or not provenance["gate"].strip():
            problems.append(f"{ident}: no recorded gate")
        if not isinstance(provenance.get("commit"), str) or not provenance["commit"].strip():
            problems.append(f"{ident}: no recorded commit")
        owner = provenance.get("owner")
        if not owner or owner in ("FR Test", "conveyor-e2e"):
            problems.append(f"{ident}: owner {owner!r} is not a real author")
        page = pages.get(ident, "")
        lower = page.lower()
        if "gate unrecorded" in lower or PLACEHOLDER_MARKERS.search(page):
            problems.append(f"{ident}: placeholder or unrecorded gate content")
    return problems


def closure_allowed(p1_pass: bool, p2_pass: bool) -> bool:
    """P3's rule: a project may read closed only when P1 and P2 both pass."""
    return bool(p1_pass and p2_pass)


class AuditS01(unittest.TestCase):
    def test_s01_1_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """The declared gate is discharged by an executable check."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        gate_checks = manifest["project"]["gate_checks"]
        self.assertIn("S01-decision-record", gate_checks)
        rows = {row["id"]: row for row in manifest["check"]}
        row = rows["S01-decision-record"]
        self.assertEqual(row.get("kind"), "command")
        self.assertIn("scripts/check-s01-decision-record.py", row.get("command", ""))
        self.assertTrue(SCRIPT.is_file(), SCRIPT)

        # The check's own self-test proves one positive and eleven refusal fixtures.
        self_test = run([sys.executable, "-I", str(SCRIPT), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("self-test OK", self_test.stdout)

        with tempfile.TemporaryDirectory(prefix="audit-s01-gate-") as tmp:
            base = Path(tmp)
            positive = build_gate_fixture(base / "positive")
            result = run(
                [sys.executable, "-I", str(SCRIPT), "--snapshot", str(positive)]
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

            def drop_not_recoverable(programme, work, outputs, page) -> None:
                page["body"] = page["body"].replace("not recoverable", "recoverable")

            negative_page = build_gate_fixture(
                base / "negative-page", drop_not_recoverable
            )
            refusal = run(
                [sys.executable, "-I", str(SCRIPT), "--snapshot", str(negative_page)]
            )
            self.assertEqual(refusal.returncode, 1)
            self.assertIn("not recoverable", refusal.stderr)

            def self_approved(programme, work, outputs, page) -> None:
                work["approval_decisions"][0]["approver_id"] = "u-requester"

            negative_gate = build_gate_fixture(base / "negative-gate", self_approved)
            gate_refusal = run(
                [sys.executable, "-I", str(SCRIPT), "--snapshot", str(negative_gate)]
            )
            self.assertEqual(gate_refusal.returncode, 1)
            self.assertIn("other than its requester", gate_refusal.stderr)

        # The committed receipt is consistent and records the new command passing.
        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(acceptance_receipt.receipt_problems("S01", receipt), [])
        checks = {check["id"]: check for check in receipt["checks"]}
        self.assertEqual(
            checks["S01-decision-record"]["command"],
            "python3 scripts/check-s01-decision-record.py",
        )

    def test_s01_2_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S01.2 every closure output names its real gate and commit."""
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "s01-output-provenance/v1")
        rows = evidence.get("outputs") or []
        self.assertEqual(len(rows), 34)
        manifest_sha = evidence["pack"]["manifest_git_sha"]
        for entry in rows:
            with self.subTest(output=entry["id"]):
                self.assertTrue(entry["gate"], entry)
                self.assertRegex(entry["commit"], r"^[0-9a-f]{40}$")
                self.assertEqual(entry["commit"], manifest_sha)
                self.assertNotIn(entry["owner"], (None, "", "FR Test", "conveyor-e2e"))
                self.assertTrue(entry["page_exists"])
                self.assertEqual(entry["placeholder_markers"], [])
        for flag in (
            "every_s01_output_has_gate",
            "every_s01_output_has_commit",
            "every_s01_output_has_real_owner",
            "every_s01_output_page_exists",
            "no_placeholder_or_todo_marker",
        ):
            self.assertTrue(evidence["assertions"][flag], flag)
        self.assertEqual(evidence["assertions"]["problems"], [])
        self.assertEqual(evidence["check_outputs"]["exit"], 0)
        self.assertEqual(evidence["check_outputs"]["self_test_exit"], 0)

        # check-outputs.cjs accepts recorded gate+commit and refuses their absence (fixtures).
        self.assertTrue(CHECK_OUTPUTS.is_file(), CHECK_OUTPUTS)
        node = shutil.which("node")
        self.assertIsNotNone(node, "node is required to run check-outputs.cjs")
        self_test = run([node, str(CHECK_OUTPUTS), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)

        with tempfile.TemporaryDirectory(prefix="audit-s01-outputs-") as tmp:
            root = Path(tmp)
            script = root / "docs" / "design" / "scripts" / "check-outputs.cjs"
            script.parent.mkdir(parents=True)
            shutil.copyfile(CHECK_OUTPUTS, script)
            docs = root / "docs" / "design" / "docs"
            docs.mkdir(parents=True)

            def write_case(tag: str, provenance: dict | None) -> subprocess.CompletedProcess[str]:
                entry: dict = {"path": "docs/output-case.html"}
                if provenance is not None:
                    entry["provenance"] = provenance
                (docs / "outputs.js").write_text(
                    "window.CONVEYOR_OUTPUTS = "
                    + json.dumps({"outputs": [entry]})
                    + ";\n",
                    encoding="utf-8",
                )
                (docs / "output-case.html").write_text(
                    "<main><h1>A real output</h1></main>", encoding="utf-8"
                )
                return run([node, str(script)], cwd=root)

            good = write_case("good", {"gate": "g-1", "commit": "abc123"})
            self.assertEqual(good.returncode, 0, good.stdout + good.stderr)
            no_commit = write_case("no-commit", {"gate": "g-1"})
            self.assertEqual(no_commit.returncode, 1)
            self.assertIn("no recorded commit", no_commit.stdout)
            no_gate = write_case("no-gate", {"commit": "abc123"})
            self.assertEqual(no_gate.returncode, 1)
            self.assertIn("no recorded gate", no_gate.stdout)

        # P2's owner/placeholder rule: positive accepted, negative fixtures refused.
        fixtures = [
            {
                "id": "o1",
                "provenance": {
                    "gate": "g-1",
                    "commit": "a" * 40,
                    "owner": "georgiedekker",
                },
            }
        ]
        self.assertEqual(output_problems(fixtures, {"o1": "<main>real body</main>"}), [])
        bad_owner = json.loads(json.dumps(fixtures))
        bad_owner[0]["provenance"]["owner"] = "FR Test"
        self.assertTrue(output_problems(bad_owner, {"o1": "<main>real body</main>"}))
        bad_page = output_problems(fixtures, {"o1": "<main>TODO placeholder output</main>"})
        self.assertTrue(bad_page)
        bad_gate = json.loads(json.dumps(fixtures))
        bad_gate[0]["provenance"]["gate"] = ""
        self.assertTrue(output_problems(bad_gate, {"o1": "<main>real body</main>"}))

        # On the materialized pack, re-run the real check and the S01 scan independently.
        if PACK_INDEX.is_file():
            index = parse_index(PACK_INDEX)
            s01 = [
                entry
                for entry in index.get("outputs", [])
                if entry.get("project_id") == PROJECT_ID
            ]
            if s01:
                self.assertEqual(
                    sorted(entry["id"] for entry in s01),
                    sorted(entry["id"] for entry in rows),
                )
                pack_pages = {}
                for entry in s01:
                    page = ROOT / "docs" / "design" / entry["path"]
                    self.assertTrue(page.is_file(), page)
                    pack_pages[entry["id"]] = page.read_text(
                        encoding="utf-8", errors="replace"
                    )
                self.assertEqual(output_problems(s01, pack_pages), [])
                real = run([node, str(CHECK_OUTPUTS)])
                self.assertEqual(real.returncode, 0, real.stdout + real.stderr)

    def test_s01_3_live_status_is_corrected_to_the_measured_state(self) -> None:
        """@verify=S01.3 the live status is corrected to the measured state."""
        # Positive and negative fixtures for the closure rule.
        self.assertTrue(closure_allowed(True, True))
        self.assertFalse(closure_allowed(False, True))
        self.assertFalse(closure_allowed(True, False))
        self.assertFalse(closure_allowed(False, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        provenance = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        readback = json.loads(STATUS_READBACK.read_text(encoding="utf-8"))

        self.assertEqual(acceptance_receipt.receipt_problems("S01", receipt), [])
        own = acceptance_receipt.own_failures("S01", receipt)
        p1_pass = not own
        # A failed gate may stand in a truthful receipt here; `OwnGate` (S01.1) demands the pass.
        p2_pass = (
            provenance.get("assertions", {}).get("problems") == []
            and bool(provenance.get("assertions", {}).get("every_s01_output_has_gate"))
            and bool(provenance.get("assertions", {}).get("every_s01_output_has_commit"))
            and bool(provenance.get("assertions", {}).get("every_s01_output_has_real_owner"))
            and bool(provenance.get("assertions", {}).get("no_placeholder_or_todo_marker"))
        )
        self.assertTrue(p2_pass)

        # History: the read-back of 2026-12-16 closed the row on the green receipt of that day.
        self.assertTrue(str(readback.get("read_at")).startswith("2026-12-16T"))
        measured = readback.get("measured") or {}
        self.assertTrue(str(measured.get("P1_verify_project")).startswith("green "))
        self.assertTrue(str(measured.get("P2_output_provenance")).startswith("pass "))
        self.assertEqual(readback.get("project_id"), PROJECT_ID)
        self.assertEqual(readback.get("project"), "S01")
        row = readback.get("project_row") or {}
        self.assertEqual(row.get("id"), PROJECT_ID)
        self.assertEqual(row.get("key"), "S01")
        status = row.get("status")
        self.assertEqual(status, "closed")
        self.assertIn("P1 and P2 both pass", str(readback.get("decision")))

        # Today: the snapshot row is newer than that read-back, and it is closed only when the
        # current receipt and the outputs allow it.
        current = acceptance_receipt.project_row("S01")
        self.assertEqual(current.get("id"), PROJECT_ID)
        self.assertGreater(
            datetime.fromisoformat(current["updated_at"]),
            datetime.fromisoformat(readback["read_at"]),
        )
        self.assertIn(current.get("status"), ("active", "closed"))
        if current["status"] == "closed":
            self.assertTrue(closure_allowed(p1_pass, p2_pass))

        # Negative fixture: a red verifier with a closed row must not satisfy the rule.
        fake_p1 = False
        self.assertFalse(closure_allowed(fake_p1, p2_pass))
        self.assertNotEqual(
            "closed" if closure_allowed(fake_p1, p2_pass) else "reopened-or-held-open",
            "closed",
        )


class OwnGate(unittest.TestCase):
    """What S01 demands of itself. This may fail, and is then recorded as a failed scenario.

    `AuditS01` judges only whether the receipt is true, green or red. The proof harness runs this
    class for S01.1; running the file without a name does not.
    """

    def test_own_gate_passes(self) -> None:
        """@verify=S01.1 the decision-record gate passes on the installed snapshot, and its check refuses eleven fixtures."""
        acceptance_receipt.ensure_design_pack()
        self_test = run([sys.executable, "-I", str(SCRIPT), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("self-test OK", self_test.stdout)
        data = ROOT / "docs" / "design" / "data"
        gate = run([sys.executable, "-I", str(SCRIPT), "--snapshot", str(data)])
        self.assertEqual(gate.returncode, 0, gate.stdout + gate.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2, defaultTest="AuditS01")
