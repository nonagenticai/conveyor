#!/usr/bin/env python3
"""Acceptance tests for issue #2862 — S00 executable acceptance, provenance and status.

One real test per declared scenario, each with positive and negative fixtures:

    @verify=S00.1  the own gate passes on the installed snapshot (`OwnGate`)
    @verify=S00.2  every closure output names its real gate and commit
    @verify=S00.3  the live status is corrected to the measured state

Run directly or under unittest:

    python3 scripts/ci/tests/test_audit_s00.py
    python3 -m unittest scripts/ci/tests/test_audit_s00.py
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
PROJECT_ID = "01a1d039-0d26-7573-9b0c-e0f60af92003"
SCRIPT = ROOT / "scripts" / "check-s00-parity-gate.py"
MANIFEST = ROOT / "acceptance" / "programme" / "S00.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S00.json"
PROVENANCE = ROOT / "docs" / "evidence" / "rework" / "S00" / "output-provenance.json"
STATUS_READBACK = ROOT / "docs" / "evidence" / "rework" / "S00" / "project-status-readback.json"
CHECK_OUTPUTS = ROOT / "docs" / "design" / "scripts" / "check-outputs.cjs"
PACK_INDEX = ROOT / "docs" / "design" / "docs" / "outputs.js"
PLACEHOLDER_MARKERS = re.compile(
    r"\b(TODO|TBD|FIXME|lorem ipsum|gate unrecorded|placeholder output)\b", re.IGNORECASE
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
                "key": "S00",
                "id": PROJECT_ID,
                "status": "closed",
                "meta": {
                    "closure_outputs": ["closure-review"],
                    "expected_outputs": ["project-brief", "closure-review", "evidence"],
                },
            }
        ]
    }
    architecture = {
        "artifacts": [
            {
                "id": f"art-{phase}",
                "project_id": PROJECT_ID,
                "phase_code": phase,
                "status": "approved",
                "title": f"Artefact {phase.upper()}",
            }
            for phase in ("a", "b", "c", "d")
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
                "id": "doc-closure",
                "project_id": PROJECT_ID,
                "project_key": "S00",
                "category": "closure-review",
                "path": "docs/output-doc-closure.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            },
            {
                "id": "doc-brief",
                "project_id": PROJECT_ID,
                "project_key": "S00",
                "category": "project-brief",
                "path": "docs/output-doc-brief.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            },
            {
                "id": "doc-evidence",
                "project_id": PROJECT_ID,
                "project_key": "S00",
                "category": "evidence",
                "path": "docs/output-doc-evidence.html",
                "published_at": "2026-12-11T18:16:09+00:00",
            },
        ],
    }
    pages = {
        "output-doc-closure.html": (
            "<main><h1>Closure review — S00 usage inventory</h1>"
            "<p>The A–D artefacts, the signed parity contract and the declared outputs exist "
            "and the project re-closes through the one gate; the inventory records 1,300 "
            "surfaces with 244 dropped and 543 unused.</p></main>"
        ),
        "output-doc-brief.html": "<main><h1>Project brief</h1><p>Usage inventory brief.</p></main>",
        "output-doc-evidence.html": "<main><h1>Evidence</h1><p>Signed evidence.</p></main>",
    }
    state = {"pages": pages}
    if mutate is not None:
        mutate(programme, architecture, work, outputs, state)
    (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
    (data / "architecture.json").write_text(json.dumps(architecture), encoding="utf-8")
    (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
    (docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
    )
    for name, body in state["pages"].items():
        (docs / name).write_text(body, encoding="utf-8")
    return data


def output_problems(outputs: list[dict], pages: dict[str, str]) -> list[str]:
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


class AuditS00(unittest.TestCase):
    def test_s00_1_declared_gate_is_discharged_by_an_executable_check(self) -> None:
        """The declared gate is discharged by an executable check."""
        manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
        gate_checks = manifest["project"]["gate_checks"]
        self.assertIn("S00-parity-gate", gate_checks)
        rows = {row["id"]: row for row in manifest["check"]}
        row = rows["S00-parity-gate"]
        self.assertEqual(row.get("kind"), "command")
        self.assertIn("scripts/check-s00-parity-gate.py", row.get("command", ""))
        self.assertTrue(SCRIPT.is_file(), SCRIPT)

        self_test = run([sys.executable, "-I", str(SCRIPT), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("self-test OK", self_test.stdout)

        with tempfile.TemporaryDirectory(prefix="audit-s00-gate-") as tmp:
            base = Path(tmp)
            positive = build_gate_fixture(base / "positive")
            result = run([sys.executable, "-I", str(SCRIPT), "--snapshot", str(positive)])
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("PASS project=S00", result.stdout)

            def drop_phase_d(programme, architecture, work, outputs, state) -> None:
                architecture["artifacts"] = [
                    item
                    for item in architecture["artifacts"]
                    if not (item["phase_code"] == "d" and item["status"] == "approved")
                ]

            negative_phase = build_gate_fixture(base / "negative-phase", drop_phase_d)
            refusal = run([sys.executable, "-I", str(SCRIPT), "--snapshot", str(negative_phase)])
            self.assertEqual(refusal.returncode, 1)
            self.assertIn("phase(s): d", refusal.stderr)

            def self_approved(programme, architecture, work, outputs, state) -> None:
                work["approval_decisions"][0]["approver_id"] = "u-requester"

            negative_gate = build_gate_fixture(base / "negative-gate", self_approved)
            gate_refusal = run(
                [sys.executable, "-I", str(SCRIPT), "--snapshot", str(negative_gate)]
            )
            self.assertEqual(gate_refusal.returncode, 1)
            self.assertIn("other than its requester", gate_refusal.stderr)

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        self.assertEqual(acceptance_receipt.receipt_problems("S00", receipt), [])
        checks = {check["id"]: check for check in receipt["checks"]}
        self.assertEqual(
            checks["S00-parity-gate"]["command"], "python3 -I scripts/check-s00-parity-gate.py"
        )

    def test_s00_2_every_closure_output_names_its_real_gate_and_commit(self) -> None:
        """@verify=S00.2 every closure output names its real gate and commit."""
        evidence = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        self.assertEqual(evidence.get("schema"), "s00-output-provenance/v1")
        rows = evidence.get("outputs") or []
        self.assertEqual(len(rows), 38)
        manifest_sha = evidence["pack"]["manifest_git_sha"]
        self.assertRegex(manifest_sha, r"^[0-9a-f]{40}$")
        for entry in rows:
            with self.subTest(output=entry["id"]):
                self.assertTrue(entry["gate"], entry)
                self.assertRegex(entry["commit"], r"^[0-9a-f]{40}$")
                self.assertEqual(entry["commit"], manifest_sha)
                self.assertNotIn(entry["owner"], (None, "", "FR Test", "conveyor-e2e"))
                self.assertTrue(entry["page_exists"])
                self.assertEqual(entry["placeholder_markers"], [])
        for flag in (
            "every_s00_output_has_gate",
            "every_s00_output_has_commit",
            "every_s00_output_has_real_owner",
            "every_s00_output_page_exists",
            "no_placeholder_or_todo_marker",
        ):
            self.assertTrue(evidence["assertions"][flag], flag)
        self.assertEqual(evidence["assertions"]["problems"], [])
        self.assertEqual(evidence["check_outputs"]["exit"], 0)
        self.assertEqual(evidence["check_outputs"]["self_test_exit"], 0)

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
        bad_commit = json.loads(json.dumps(fixtures))
        bad_commit[0]["provenance"]["commit"] = ""
        self.assertTrue(output_problems(bad_commit, {"o1": "<main>real body</main>"}))

        # The repository's output-index check passes and its self-test passes.
        if CHECK_OUTPUTS.is_file():
            self_test = run(["node", str(CHECK_OUTPUTS), "--self-test"])
            self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)

        # On the materialized pack, re-run the real check and the S00 scan independently.
        if PACK_INDEX.is_file():
            index = parse_index(PACK_INDEX)
            s00 = [
                entry
                for entry in index.get("outputs", [])
                if entry.get("project_id") == PROJECT_ID
            ]
            if s00:
                self.assertEqual(
                    sorted(entry["id"] for entry in s00),
                    sorted(entry["id"] for entry in rows),
                )
                pack_pages = {}
                for entry in s00:
                    page = ROOT / "docs" / "design" / entry["path"]
                    self.assertTrue(page.is_file(), page)
                    pack_pages[entry["id"]] = page.read_text(encoding="utf-8", errors="replace")
                self.assertEqual(output_problems(s00, pack_pages), [])
                if (ROOT / "docs" / "design" / "data" / "manifest.json").is_file():
                    index_sha = json.loads(
                        (ROOT / "docs" / "design" / "data" / "manifest.json").read_text(
                            encoding="utf-8"
                        )
                    ).get("git_sha")
                    self.assertEqual(
                        {entry["provenance"]["commit"] for entry in s00}, {index_sha}
                    )
                real = run(["node", str(CHECK_OUTPUTS)])
                self.assertEqual(real.returncode, 0, real.stdout + real.stderr)

    def test_s00_3_live_status_is_corrected_to_the_measured_state(self) -> None:
        """@verify=S00.3 the live status is corrected to the measured state."""
        self.assertTrue(closure_allowed(True, True))
        self.assertFalse(closure_allowed(False, True))
        self.assertFalse(closure_allowed(True, False))
        self.assertFalse(closure_allowed(False, False))

        receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
        provenance = json.loads(PROVENANCE.read_text(encoding="utf-8"))
        readback = json.loads(STATUS_READBACK.read_text(encoding="utf-8"))

        self.assertEqual(acceptance_receipt.receipt_problems("S00", receipt), [])
        own = acceptance_receipt.own_failures("S00", receipt)
        p1_pass = not own
        # A failed gate may stand in a truthful receipt here; `OwnGate` (S00.1) demands the pass.
        p2_pass = (
            provenance.get("assertions", {}).get("problems") == []
            and bool(provenance.get("assertions", {}).get("every_s00_output_has_gate"))
            and bool(provenance.get("assertions", {}).get("every_s00_output_has_commit"))
            and bool(provenance.get("assertions", {}).get("every_s00_output_has_real_owner"))
            and bool(provenance.get("assertions", {}).get("every_s00_output_page_exists"))
            and bool(provenance.get("assertions", {}).get("no_placeholder_or_todo_marker"))
        )
        self.assertTrue(p2_pass)

        # History: the read-back of 2026-12-16 closed the row on the green receipt of that day.
        self.assertTrue(str(readback.get("read_at")).startswith("2026-12-16T"))
        measured = readback.get("measured") or {}
        self.assertTrue(str(measured.get("P1_verify_project")).startswith("green "))
        self.assertTrue(str(measured.get("P2_output_provenance")).startswith("pass "))
        self.assertEqual(readback.get("project_id"), PROJECT_ID)
        self.assertEqual(readback.get("project"), "S00")
        row = readback.get("project_row") or {}
        self.assertEqual(row.get("id"), PROJECT_ID)
        self.assertEqual(row.get("key"), "S00")
        self.assertEqual(row.get("status"), "closed")
        self.assertIn("P1 and P2 both pass", str(readback.get("decision")))

        # Today: the snapshot row is newer than that read-back, and it is closed only when the
        # current receipt and the outputs allow it.
        current = acceptance_receipt.project_row("S00")
        self.assertEqual(current.get("id"), PROJECT_ID)
        self.assertGreater(
            datetime.fromisoformat(current["updated_at"]),
            datetime.fromisoformat(readback["read_at"]),
        )
        self.assertIn(current.get("status"), ("active", "closed"))
        if current["status"] == "closed":
            self.assertTrue(closure_allowed(p1_pass, p2_pass))

        # Negative fixture: a red verifier with a closed row must not satisfy the rule.
        self.assertFalse(closure_allowed(False, p2_pass))
        self.assertNotEqual(
            "closed" if closure_allowed(False, p2_pass) else "reopened-or-held-open",
            "closed",
        )


class OwnGate(unittest.TestCase):
    """What S00 demands of itself. This may fail, and is then recorded as a failed scenario.

    `AuditS00` judges only whether the receipt is true, green or red. The proof harness runs this
    class for S00.1; running the file without a name does not.
    """

    def test_own_gate_passes(self) -> None:
        """@verify=S00.1 the parity gate passes on the installed snapshot, the architecture contract and review hold, and the gate's check refuses twelve fixtures."""
        acceptance_receipt.ensure_design_pack()
        self_test = run([sys.executable, "-I", str(SCRIPT), "--self-test"])
        self.assertEqual(self_test.returncode, 0, self_test.stdout + self_test.stderr)
        self.assertIn("self-test OK", self_test.stdout)
        data = ROOT / "docs" / "design" / "data"
        gate = run([sys.executable, "-I", str(SCRIPT), "--snapshot", str(data)])
        self.assertEqual(gate.returncode, 0, gate.stdout + gate.stderr)

        # The contract and the review come from the snapshot itself, not from the receipt.
        verifier = acceptance_receipt.load_verifier()
        snapshot = verifier.Snapshot(data)
        rows = {row["id"]: row for row in tomllib.loads(MANIFEST.read_text("utf-8"))["check"]}
        for identifier in ("S00-contract", "S00-review"):
            with self.subTest(check=identifier):
                passed, detail = verifier.CHECKS[rows[identifier]["check"]](
                    snapshot, "S00", rows[identifier]
                )
                self.assertTrue(passed, detail)


if __name__ == "__main__":
    unittest.main(verbosity=2, defaultTest="AuditS00")
