#!/usr/bin/env python3
"""Dedicated tests for the four closed-unit #2167 project-acceptance keys (gap unit #3420).

The plan-declared acceptance of #2167 was replaced in the record by manifest-based acceptance
(#2497/#2224): a project's acceptance manifest (`acceptance/programme/<KEY>.toml`) declares the
gate checks, `scripts/verify-project.py` executes them and writes a receipt
(`docs/evidence/rework/<KEY>.json`), and `scripts/verify-claims.py` derives the row from that
receipt. These tests exercise those four closes on fixtures and the committed ledger, so the
literal `@verify` tags below resolve to executed checks without retagging successor tests.

    python3 -I scripts/ci/tests/test_keybind_gap_projects.py
"""

from __future__ import annotations

import datetime as dt
import importlib.util
import json
import pathlib
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SEED = ROOT / "seed" / "programme.json"
RECEIPT_SCHEMA = "project-acceptance/v1"
NOW = dt.datetime(2026, 12, 11, 12, 0, tzinfo=dt.timezone.utc)


def load_script(name: str, filename: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def write_manifest(root: pathlib.Path, key: str, gate_checks: tuple[str, ...]) -> pathlib.Path:
    path = root / "acceptance" / "programme" / f"{key}.toml"
    path.parent.mkdir(parents=True, exist_ok=True)
    rows = "".join(
        f'[[check]]\nid = "{identifier}"\nkind = "command"\nseverity = "P0"\n'
        f'command = "exit 0"\n\n'
        for identifier in gate_checks
    )
    path.write_text(
        f'[project]\nkey = "{key}"\nname = "{key}"\ngate = "the fixture gate"\n'
        f"gate_checks = {json.dumps(list(gate_checks))}\n\n{rows}",
        encoding="utf-8",
    )
    return path


def claim_row(key: str = "FIXTURE", *, title: str = "Fixture Doc",
              plan: str = "docs/plans/fixture.md") -> dict:
    return {
        "id": f"project:{key}",
        "kind": "project",
        "subject": key,
        "title": title,
        "plan": plan,
        "source": "seed/programme.json",
        "claim": f"the project {key} is delivered to its acceptance row",
        "probe": "fixture",
        "claimed_status": "built",
        "verdict": "UNPROVEN",
        "reason": "no probe recorded",
        "evidence": None,
        "verified_by": None,
        "remediation_issue": None,
    }


def receipt(
    root: pathlib.Path,
    key: str = "FIXTURE",
    *,
    verdict: str = "green",
    generated_at: str = "2026-12-08T10:00:00+00:00",
    failures: list[str] | None = None,
) -> pathlib.Path:
    """One `project-acceptance/v1` receipt in the shape `verify-project.py` writes."""
    manifest_path = root / "acceptance" / "programme" / f"{key}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(
        f'[project]\nkey = "{key}"\nname = "{key}"\ngate = "the fixture gate"\n'
        f'gate_checks = ["{key}-project"]\n\n'
        f'[[check]]\nid = "{key}-project"\ncheck = "project"\nseverity = "P0"\n',
        encoding="utf-8",
    )
    path = root / "docs" / "evidence" / "rework" / f"{key}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    document = {
        "schema": RECEIPT_SCHEMA,
        "project": key,
        "name": key,
        "gate": "the fixture gate",
        "generated_at": generated_at,
        "snapshot": {"path": "docs/design/data", "git_sha": "0" * 40, "generated_at": generated_at},
        "manifest": f"acceptance/programme/{key}.toml",
        "kind": "all",
        "checks": [
            {
                "id": f"{key}-project",
                "check": "project",
                "kind": "snapshot",
                "severity": "P0",
                "description": "",
                "result": "fail" if failures else "pass",
                "detail": "",
            }
        ],
        "failures": failures or [],
        "warnings": [],
        "verdict": verdict,
    }
    path.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    data = root / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    (data / "programme.json").write_text(
        json.dumps(
            {
                "projects": [
                    {
                        "key": key,
                        "id": f"pid-{key}",
                        "status": "closed",
                        "meta": {"measured_status": "built"},
                    }
                ]
            }
        ),
        encoding="utf-8",
    )
    (data / "work.json").write_text(
        json.dumps(
            {
                "approvals": [
                    {
                        "id": f"gate-{key}",
                        "project_id": f"pid-{key}",
                        "gate": "closure",
                        "status": "approved",
                        "requested_by": "requester-1",
                        "created_at": "2026-12-01T00:00:00+00:00",
                    }
                ],
                "approval_decisions": [
                    {
                        "approval_id": f"gate-{key}",
                        "decision": "approve",
                        "approver_id": "approver-1",
                    }
                ],
            }
        ),
        encoding="utf-8",
    )
    docs = root / "docs" / "design" / "docs"
    docs.mkdir(parents=True, exist_ok=True)
    (docs / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = "
        + json.dumps(
            {
                "outputs": [
                    {
                        "id": f"review-{key}",
                        "category": "closure-review",
                        "project_key": key,
                        "project_id": f"pid-{key}",
                        "title": f"{key} closure review",
                        "published_at": "2026-12-02T00:00:00+00:00",
                        "path": f"docs/output-{key}-review.html",
                    }
                ]
            }
        )
        + ";\n",
        encoding="utf-8",
    )
    (docs / f"output-{key}-review.html").write_text(
        '<main><h2>Open items</h2><p>None.</p>'
        "<h2>Decision</h2><p>Close on the recorded evidence.</p></main>",
        encoding="utf-8",
    )
    return path


def run_project_fixture(module, base: pathlib.Path, manifest_path: pathlib.Path,
                        evidence_dir: pathlib.Path) -> dict:
    """The minimal snapshot directory `verify-project.py` needs to run one fixture project."""
    data = base / "data"
    (base / "docs").mkdir(parents=True, exist_ok=True)
    data.mkdir(parents=True, exist_ok=True)
    (data / "programme.json").write_text(
        json.dumps({"projects": [{"key": "FIXTURE", "id": "p1", "status": "active", "meta": {}}]}),
        encoding="utf-8",
    )
    for name in ("architecture", "work", "msp", "artefacts"):
        (data / f"{name}.json").write_text(json.dumps({}), encoding="utf-8")
    (data / "manifest.json").write_text(
        json.dumps({"git_sha": "a" * 40, "generated_at": "2026-12-14T00:00:00+00:00"}),
        encoding="utf-8",
    )
    (base / "docs" / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
    )
    return module.run_project("FIXTURE", data, manifest_path, evidence_dir, quiet=True)


class ProjectAcceptanceGap(unittest.TestCase):
    # @verify=PROJ.1
    def test_a_behavioural_project_carries_its_acceptance_command(self) -> None:
        module = load_script("verify_claims", "verify-claims.py")
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "seed").mkdir()
            (root / "seed" / "programme.json").write_text(
                json.dumps(
                    {
                        "projects": [
                            {
                                "key": "FIXTURE",
                                "name": "Fixture project",
                                "meta": {"plan": "docs/plans/fixture.md"},
                            }
                        ]
                    }
                ),
                encoding="utf-8",
            )
            (root / "docs" / "plans").mkdir(parents=True)
            (root / "docs" / "plans" / "fixture.md").write_text(
                "# Fixture\n\nNo executable acceptance here.\n", encoding="utf-8"
            )
            write_manifest(root, "FIXTURE", ("FIXTURE-project", "FIXTURE-check"))
            row = {claim["subject"]: claim for claim in module.project_claims(root)}["FIXTURE"]
        self.assertIn("acceptance/programme/FIXTURE.toml", row["probe"])
        self.assertIn("FIXTURE-project", row["probe"])
        self.assertIn("FIXTURE-check", row["probe"])
        self.assertEqual(row["plan"], "docs/plans/fixture.md")
        self.assertEqual(row["manifest"], "acceptance/programme/FIXTURE.toml")
        self.assertNotIn("honest_empty", row)

        # The committed ledger names every project's manifest probe and plan path.
        seed = json.loads(SEED.read_text(encoding="utf-8"))
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
        rows = {row["subject"]: row for row in ledger["rows"] if row.get("kind") == "project"}
        for project in seed["projects"]:
            key = project["key"]
            self.assertIn(key, rows)
            self.assertIn(f"acceptance/programme/{key}.toml", rows[key]["probe"], key)
            self.assertTrue(rows[key].get("plan"), key)
            self.assertEqual(rows[key]["verified_by"], "verify-project.py (acceptance manifest)")

    # @verify=PROJ.2
    def test_a_document_only_project_is_honest_with_output_and_gate(self) -> None:
        module = load_script("verify_claims", "verify-claims.py")
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "seed").mkdir()
            (root / "seed" / "programme.json").write_text(
                json.dumps(
                    {
                        "projects": [
                            {
                                "key": "DOC",
                                "name": "Fixture Doc",
                                "meta": {"plan": "docs/plans/doc.md"},
                            }
                        ]
                    }
                ),
                encoding="utf-8",
            )
            (root / "docs" / "plans").mkdir(parents=True)
            (root / "docs" / "plans" / "doc.md").write_text(
                "# Doc\n\n| **DOC** | output | signed off |\n", encoding="utf-8"
            )
            row = module.project_claims(root)[0]
            self.assertIn("honest_empty", row)
            self.assertIn("acceptance/programme/DOC.toml", row["honest_empty"])
            self.assertIn('output: "Fixture Doc"', row["honest_empty"])
            self.assertIn("gate: signed off", row["honest_empty"])

            # The probe derives the same HONEST-EMPTY row from a manifestless project.
            ledger = {
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [claim_row("DOC", title="Fixture Doc", plan="docs/plans/doc.md")],
            }
            unproven = module.probe_projects(ledger, root, now=NOW)
            self.assertEqual(unproven, 0)
            derived = ledger["rows"][0]
            self.assertEqual(derived["verdict"], "HONEST-EMPTY")
            self.assertIn("acceptance/programme/DOC.toml", derived["reason"])
            self.assertIn('output: "Fixture Doc"', derived["reason"])
            self.assertIn("gate: signed off", derived["reason"])
            self.assertEqual(derived["remediation_issue"], "#2997")

    # @verify=PROJ.3
    def test_a_project_command_is_executed_and_receipted(self) -> None:
        module = load_script("verify_project", "verify-project.py")
        with tempfile.TemporaryDirectory() as tmp:
            base = pathlib.Path(tmp)
            evidence_dir = base / "evidence"
            manifest_path = base / "FIXTURE.toml"
            manifest_path.write_text(
                '[project]\nkey = "FIXTURE"\ngate = "fixture gate"\n'
                'gate_checks = ["FIXTURE-ok"]\n\n'
                '[[check]]\nid = "FIXTURE-ok"\nkind = "command"\nseverity = "P0"\n'
                'command = "exit 0"\n',
                encoding="utf-8",
            )
            green = run_project_fixture(module, base, manifest_path, evidence_dir)
            stored = json.loads((evidence_dir / "FIXTURE.json").read_text(encoding="utf-8"))
            self.assertEqual(green["verdict"], "green")
            self.assertEqual(stored["schema"], RECEIPT_SCHEMA)
            self.assertEqual(stored["snapshot"]["git_sha"], "a" * 40)
            self.assertTrue(stored["checks"])
            self.assertEqual(stored["checks"][0]["result"], "pass")

        # Every committed project has an executed receipt and a manifest.
        seed = json.loads(SEED.read_text(encoding="utf-8"))
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
        rows = {row["subject"]: row for row in ledger["rows"] if row.get("kind") == "project"}
        for project in seed["projects"]:
            key = project["key"]
            manifest = ROOT / "acceptance" / "programme" / f"{key}.toml"
            receipt_path = ROOT / "docs" / "evidence" / "rework" / f"{key}.json"
            self.assertTrue(manifest.is_file(), key)
            self.assertTrue(receipt_path.is_file(), key)
            stored = json.loads(receipt_path.read_text(encoding="utf-8"))
            self.assertEqual(stored.get("schema"), RECEIPT_SCHEMA, key)
            self.assertTrue(stored.get("checks"), key)
            self.assertTrue((stored.get("snapshot") or {}).get("git_sha"), key)
            self.assertEqual(rows[key]["probe"].split(" gate_checks")[0],
                             f"acceptance/programme/{key}.toml", key)

    # @verify=PROJ.4
    def test_a_failing_acceptance_is_not_built(self) -> None:
        module = load_script("verify_project", "verify-project.py")
        with tempfile.TemporaryDirectory() as tmp:
            base = pathlib.Path(tmp)
            evidence_dir = base / "evidence"
            manifest_path = base / "FIXTURE.toml"
            manifest_path.write_text(
                '[project]\nkey = "FIXTURE"\ngate = "fixture gate"\n'
                'gate_checks = ["FIXTURE-ok"]\n\n'
                '[[check]]\nid = "FIXTURE-ok"\nkind = "command"\nseverity = "P0"\n'
                'command = "exit 1"\n',
                encoding="utf-8",
            )
            red = run_project_fixture(module, base, manifest_path, evidence_dir)
            self.assertEqual(red["verdict"], "red")
            self.assertFalse(
                any(c["result"] == "pass" and c["id"] == "FIXTURE-ok" for c in red["checks"])
            )

        verify_claims = load_script("verify_claims", "verify-claims.py")
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            write_manifest(root, "FIXTURE", ("FIXTURE-project",))
            receipt(
                root,
                verdict="red",
                failures=["FIXTURE-project (P0): status is 'active', expected 'closed'"],
            )
            ledger = {
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [claim_row("FIXTURE")],
            }
            unproven = verify_claims.probe_projects(ledger, root, now=NOW)
            row = ledger["rows"][0]
            self.assertEqual(unproven, 1)
            self.assertEqual(row["verdict"], "UNPROVEN")
            self.assertIn("FIXTURE-project", row["reason"])
            self.assertEqual(row["remediation_issue"], "#2997")
            self.assertNotIn("receipt", row)

        # No committed PROVEN project carries a red receipt.
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
        for row in ledger["rows"]:
            if row.get("kind") != "project" or row.get("verdict") != "PROVEN":
                continue
            receipt_path = ROOT / "docs" / "evidence" / "rework" / f"{row['subject']}.json"
            stored = json.loads(receipt_path.read_text(encoding="utf-8"))
            self.assertEqual(stored.get("verdict"), "green", row["subject"])


if __name__ == "__main__":
    unittest.main()
