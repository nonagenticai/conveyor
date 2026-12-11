#!/usr/bin/env python3
"""The claim ledger's own tests — the executed half of issue #2071's acceptance.

Every test here runs the command the issue's scenario names, or asserts the recorded evidence the
scenario rests on. The tags are the PR contract's bindings; a tag with no execution would be the
name-only evidence the contract exists to refuse.

The `PRJ.*` tests are issue #2224's acceptance: the project probe reads each committed
`docs/evidence/rework/<KEY>.json` receipt, the ledger keeps the static status beside the verdict,
and a correct closure does not red its manifest's status pin.

    python3 scripts/ci/tests/test_verify_claims.py
"""

from __future__ import annotations

import datetime as dt
import hashlib
import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SCREENS = ROOT / "docs" / "evidence" / "claim-screens" / "screens.json"
RECEIPT_SCHEMA = "project-acceptance/v1"
# The probe-time window's fixture clock: a receipt dated 2026-12-08 is inside it, 2026-11-10 is not.
NOW = dt.datetime(2026, 12, 11, 12, 0, tzinfo=dt.timezone.utc)


def run(*command: str) -> subprocess.CompletedProcess:
    return subprocess.run(list(command), cwd=ROOT, capture_output=True, text=True)


def ledger() -> dict:
    return json.loads(LEDGER.read_text(encoding="utf-8"))


def load_verify_claims():
    spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts" / "verify-claims.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_verify_project():
    spec = importlib.util.spec_from_file_location("verify_project", ROOT / "scripts" / "verify-project.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def receipt(
    root: pathlib.Path,
    key: str = "FIXTURE",
    *,
    verdict: str = "green",
    generated_at: str = "2026-12-08T10:00:00+00:00",
    failures: list[str] | None = None,
    checks: list[dict] | None = None,
) -> pathlib.Path:
    """One `project-acceptance/v1` receipt in the shape `verify-project.py` writes."""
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
        "checks": checks
        if checks is not None
        else [
            {
                "id": f"{key}-project",
                "check": "project",
                "kind": "snapshot",
                "severity": "P0",
                "description": "",
                "result": "pass",
                "detail": "",
            }
        ],
        "failures": failures or [],
        "warnings": [],
        "verdict": verdict,
    }
    path.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def claim_row(key: str = "FIXTURE") -> dict:
    """One blank project claim, as `verify-claims.py --build` mints it."""
    return {
        "id": f"project:{key}",
        "kind": "project",
        "subject": key,
        "title": key,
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


def project_ledger(key: str = "FIXTURE") -> dict:
    return {
        "schema": "claims/v1",
        "evidence_window_days": 30,
        "rows": [claim_row(key)],
    }


def sha256(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


class Claims(unittest.TestCase):
    # @verify=CLAIM.1
    def test_every_source_claim_has_one_row(self) -> None:
        # The observation file is checked; the source set is enumerated at read time, so a merge
        # that adds an action reports it as awaiting intake rather than failing this record.
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("every verdict has its evidence", result.stdout)
        ids = [row["id"] for row in ledger()["rows"]]
        self.assertEqual(len(ids), len(set(ids)), "a duplicate claim id")

    # @verify=CLAIM.2
    def test_a_verdict_without_evidence_is_refused(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("self-test OK", result.stdout)

    # @verify=CLAIM.3
    def test_an_unproven_screen_is_published_as_unproven(self) -> None:
        result = run(sys.executable, "-I", "scripts/build-coverage.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        record = json.loads((ROOT / "docs" / "design" / "data" / "coverage.json").read_text(encoding="utf-8"))
        for screen in record["screens"]:
            if screen.get("status") == "live":
                # A live screen is proven by a PROVEN design-pack probe or by its production
                # contract (route + action-wired module + route-tested spec in apps/web).
                proof = screen.get("proof")
                self.assertIn(proof, {"PROVEN", "REAL-APP"}, f"{screen['key']} is live without proof")
                if proof == "REAL-APP":
                    evidence = screen.get("evidence") or []
                    self.assertIn("apps/web/src/app.rs", evidence, f"{screen['key']} has no route")
                    self.assertTrue(
                        any(path.startswith("apps/web/src/screens/") for path in evidence),
                        f"{screen['key']} has no screen module",
                    )
                    self.assertTrue(
                        any(path.startswith("apps/web/e2e/") and path.endswith(".spec.ts") for path in evidence),
                        f"{screen['key']} has no Playwright spec",
                    )
        for project in record["projects"]:
            if project.get("status") == "built":
                self.assertEqual(project.get("proof"), "PROVEN", f"{project['key']} is built without proof")

    # @verify=CLAIM.4
    def test_the_gate_refuses_a_hand_typed_live(self) -> None:
        result = run("node", "docs/design/scripts/check-coverage.cjs", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("7/7", result.stdout)

    # @verify=CLAIM.5
    def test_every_served_operation_is_invoked_and_classed(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "action"]
        self.assertGreater(len(rows), 800, "the action claim set is too small")
        probed = 0
        for row in rows:
            self.assertIn(row["verdict"], {"PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING"})
            self.assertTrue(row["reason"], f"{row['id']} has no class")
            if row["evidence"] is None:
                # A source a later merge added is enumerated by --build and awaits the next
                # sweep; it is named, never silently classed. Every probed row has evidence.
                self.assertEqual(
                    row["reason"], "no probe recorded", f"{row['id']} lost its evidence"
                )
            else:
                probed += 1
        self.assertGreater(probed, 850, "the last sweep covered too few actions")

    # @verify=OPS.CI.TYPED — the typed unconfigured refusal is recorded as an honest absence
    # @verify=OPS.CLUSTER.INTERNAL — a 403 internal_action is named, never a grant gap
    # @verify=CLAIM.6
    def test_a_server_error_is_a_false_claim(self) -> None:
        # An untyped 5xx is still a FALSE and must name its remediation. A typed
        # `action-service-unconfigured` refusal is an honest deployment absence, not a server
        # fault, so it is recorded HONEST-EMPTY — #2078's row flips without losing the policy.
        module = load_verify_claims()
        for row in ledger()["rows"]:
            if row["verdict"] == "FALSE":
                self.assertTrue(row.get("remediation_issue"), f"{row['id']} has no remediation issue")
        self.assertEqual(module.classify(503, b"")[0], "FALSE", "an untyped 500 must stay FALSE")
        self.assertEqual(
            module.classify(503, b'{"type":"action-service-unconfigured"}')[0], "HONEST-EMPTY"
        )
        # #2200: an upstream provider's credential refusal is an entitlement gap, distinct
        # from a grant gap; only an untyped 403 is the grant gap.
        self.assertEqual(
            module.classify(403, b'{"type":"action-upstream-unauthenticated"}'),
            ("UNPROVEN", "upstream entitlement refusal (403 action-upstream-unauthenticated)"),
        )
        self.assertEqual(module.classify(403, b"")[1], "grant gap (403)")

    # @verify=CLAIM.7
    def test_a_signed_in_screen_is_observed(self) -> None:
        evidence = json.loads(SCREENS.read_text(encoding="utf-8"))
        self.assertTrue(evidence["signed_in"], "the probe was not signed in")
        self.assertEqual(len(evidence["screens"]), 30, "the probe did not visit every screen")
        digest = sha256(SCREENS)
        rows = [row for row in ledger()["rows"] if row["kind"] == "screen"]
        for row in rows:
            self.assertEqual(row["evidence"]["sha256"], digest, f"{row['id']} cites other evidence")

    # @verify=CLAIM.8
    def test_rows_from_neither_the_api_nor_the_record_are_false(self) -> None:
        module = load_verify_claims()
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
            json.dump({"signed_in": True, "screens": []}, handle)
            evidence_file = pathlib.Path(handle.name)
        fixture = {
            "signed_in": True,
            "screens": [
                {"key": "fixture", "api_ok": 0, "rows": 3, "snapshot_present": False},
                {"key": "snap", "api_ok": 0, "rows": 3, "snapshot_present": True},
                {"key": "live", "api_ok": 1, "rows": 0, "snapshot_present": True},
            ],
        }
        document = {
            "rows": [
                {"id": "screen:fixture", "kind": "screen", "subject": "fixture"},
                {"id": "screen:snap", "kind": "screen", "subject": "snap"},
                {"id": "screen:live", "kind": "screen", "subject": "live"},
            ]
        }
        module.record_screens(document, fixture, evidence_file)
        verdicts = {row["subject"]: row["verdict"] for row in document["rows"]}
        self.assertEqual(verdicts["fixture"], "FALSE")
        self.assertEqual(verdicts["snap"], "UNPROVEN")
        # A load-time API read with no exercised control is not proof the page works: only an
        # exercised control (or a declared snapshot) earns PROVEN, so this stays UNPROVEN.
        self.assertEqual(verdicts["live"], "UNPROVEN")
        evidence_file.unlink()

    # @verify=CLAIM.9
    def test_each_governance_output_maps_to_evidence(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "output"]
        self.assertEqual(len(rows), 258, "the governance output set changed without a re-record")
        for row in rows:
            detail = row["evidence"]["detail"]
            self.assertIn("status", detail)
            self.assertIn("gate", detail)
            self.assertIn("author", detail)

    # @verify=CLAIM.10
    def test_the_gate_an_output_was_published_under_is_recorded(self) -> None:
        for row in (row for row in ledger()["rows"] if row["kind"] == "output"):
            if row["verdict"] == "PROVEN":
                self.assertIsNotNone(row["evidence"]["detail"].get("gate"), row["id"])
            else:
                self.assertIsNone(row["evidence"]["detail"].get("gate"), row["id"])
                self.assertIn("recorded gate", row["reason"])

    # @verify=CLAIM.11
    def test_each_check_fails_when_its_subject_is_removed(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "instrument"}
        self.assertEqual(set(rows), {"check-outputs", "check-coverage", "check-data"})
        for name, row in rows.items():
            self.assertEqual(row["verdict"], "PROVEN", f"{name} is not mutation-proven")
            self.assertTrue(row["evidence"]["sha256"], f"{name} has no evidence hash")

    # @verify=CLAIM.12
    def test_the_ledger_gate_runs_on_the_affected_set(self) -> None:
        gate = (ROOT / "scripts" / "ci" / "gate-affected.sh").read_text(encoding="utf-8")
        pack = (ROOT / "scripts" / "ci" / "design-pack.sh").read_text(encoding="utf-8")
        self.assertIn("scripts/verify-claims.py --check", gate)
        self.assertIn("scripts/verify-claims.py --check", pack)


class ProjectAcceptance(unittest.TestCase):
    """#2167 — a project's claim names its own plan's acceptance, executes it and is receipted.

    @verify=PROJ.1, @verify=PROJ.2, @verify=PROJ.3 and @verify=PROJ.4
    """

    # @verify=PROJ.1
    def test_a_behavioural_project_carries_its_plans_command(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        row = rows["T19F"]
        self.assertTrue(row["plan"].endswith("docs/plans/T19F-meeting-bindings.md"), row["plan"])
        self.assertIn("cargo test -p conveyor-api --test meetings_authoring", row["probe"])
        self.assertIn("docs/plans/T19F-meeting-bindings.md", row["probe"])
        # A slice plan declares its acceptance as a `## 7. Gate` bash block, not a `Verify:`
        # line; the probe must name that command and the plan path.
        slice_row = rows["S02"]
        self.assertIn("cargo test --workspace", slice_row["probe"])
        self.assertIn("docs/plans/slices/S02-skeleton.md", slice_row["probe"])

    # @verify=PROJ.2
    def test_a_document_only_project_is_honest(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        for key in ("S00", "SPEC-V2"):
            row = rows[key]
            self.assertEqual(row["verdict"], "HONEST-EMPTY", key)
            self.assertIn("output:", row["reason"], key)
            self.assertIn("gate:", row["reason"], key)
        for row in rows.values():
            self.assertNotIn(
                "SPEC_V2 section-12", row["probe"], f"{row['id']} keeps a manufactured probe"
            )

    # @verify=PROJ.3
    def test_a_behavioural_project_carries_a_receipt(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        receipt = rows["S08"]["receipt"]
        self.assertEqual(receipt["state"], "RUN", receipt)
        self.assertIs(receipt["executed"], True, receipt)
        self.assertEqual(receipt["basis"], "the ci run's workspace test/clippy steps", receipt)
        self.assertEqual(receipt["exit"], 0, receipt)
        self.assertEqual(receipt["run_id"], "48587426050", receipt)
        self.assertEqual(receipt["revision"], "4dfed152b053d44f000551686e435ca8434d7806", receipt)
        self.assertEqual(receipt["conclusion"], "success", receipt)
        self.assertTrue(receipt["recorded_at"], receipt)
        self.assertIn("cargo test -p conveyor-api --test portfolio_roundtrip", receipt["command"])
        # Every exit claim is an executed command with the run's basis; no blanket receipts.
        # A recorded failure carries its non-zero exit and names why; it is never a green receipt.
        receipted = [row for row in rows.values() if "receipt" in row]
        self.assertTrue(receipted, "the executed receipt set is empty")
        for row in receipted:
            detail = row["receipt"]
            self.assertTrue(detail["basis"], row["id"])
            self.assertRegex(detail["run_id"], r"^\d+$", row["id"])
            self.assertRegex(detail["revision"], r"^[0-9a-f]{40}$", row["id"])
            if detail["state"] == "RUN":
                self.assertIs(detail["executed"], True, row["id"])
                self.assertEqual(detail["exit"], 0, row["id"])
                self.assertEqual(detail["conclusion"], "success", row["id"])
            elif detail["state"] == "FAILED":
                self.assertIs(detail["executed"], True, row["id"])
                self.assertIsInstance(detail["exit"], int, row["id"])
                self.assertNotEqual(detail["exit"], 0, row["id"])
                self.assertEqual(detail["conclusion"], "failure", row["id"])
                self.assertTrue(detail["reason"], row["id"])
            else:
                self.assertIsNone(detail["exit"], row["id"])
                self.assertTrue(detail["reason"], row["id"])
        for key in ("S00", "SPEC-V2"):
            self.assertNotIn("receipt", rows[key], f"{key} manufactures a receipt")
            self.assertNotIn("execution", rows[key], f"{key} manufactures an execution record")

    # @verify=PROJ.4
    def test_a_not_executed_command_never_claims_an_exit(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "project"]
        by_key = {row["subject"]: row for row in rows}
        not_executed = [row for row in rows if "execution" in row]
        self.assertTrue(not_executed, "no not-executed row was recorded")
        # The measured failures: a psql RLS check, a dev stack, and release evidence/playwright
        # steps were never executed by the named CI run.
        for key in ("S14", "S17", "S19"):
            self.assertIn("execution", by_key[key], key)
            self.assertNotIn("receipt", by_key[key], key)
        for row in rows:
            if "receipt" in row:
                detail = row["receipt"]
                if detail["state"] == "RUN":
                    self.assertIs(detail["executed"], True, f"{row['id']} claims an exit")
                    self.assertEqual(detail["exit"], 0, f"{row['id']} records a failing exit")
                    self.assertEqual(detail["conclusion"], "success", row["id"])
                elif detail["state"] == "FAILED":
                    self.assertIs(detail["executed"], True, f"{row['id']} hid a failure")
                    self.assertNotEqual(detail["exit"], 0, f"{row['id']} calls a failure a pass")
                    self.assertEqual(detail["conclusion"], "failure", row["id"])
                    self.assertTrue(detail["reason"], row["id"])
                else:
                    self.assertIsNone(detail["exit"], f"{row['id']} claims an exit it did not observe")
                    self.assertTrue(detail["reason"], row["id"])
                self.assertNotIn("execution", row, f"{row['id']} carries both record kinds")
            if "execution" in row:
                execution = row["execution"]
                self.assertIs(execution["executed"], False, row["id"])
                self.assertTrue(execution["reason"], row["id"])
                self.assertTrue(execution["run_id"], row["id"])
                self.assertTrue(execution["revision"], row["id"])
                self.assertNotIn("exit", execution, f"{row['id']} claims an exit it did not observe")
                self.assertNotIn("receipt", row, f"{row['id']} carries both record kinds")
                self.assertEqual(row["verdict"], "UNPROVEN", f"{row['id']} is not left UNPROVEN")
            if "receipt" in row or "execution" in row:
                self.assertNotEqual(
                    row["verdict"], "HONEST-EMPTY", f"{row['id']} is honest-empty with provenance"
                )
class ProjectProbe(unittest.TestCase):
    """#2224 — the project probe executor, the static status and the acceptance pin."""

    # @verify=PRJ.1
    def test_a_green_receipt_proves_its_project(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            evidence = receipt(root)
            digest = sha256(evidence)
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(unproven, 0)
        self.assertEqual(row["verdict"], "PROVEN")
        self.assertEqual(row["evidence"]["sha256"], digest)
        self.assertTrue(row["verified_by"], "a PROVEN project row has no verifier")
        self.assertEqual(
            dt.datetime.fromisoformat(row["evidence"]["recorded_at"]),
            dt.datetime(2026, 12, 8, 10, tzinfo=dt.timezone.utc),
            "recorded_at is not the receipt's own probe time",
        )

    # @verify=PRJ.2
    def test_a_red_receipt_is_unproven_with_its_reason(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root, verdict="red", failures=["FIXTURE-project (P0): boom"])
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("red", row["reason"])
        self.assertIn("boom", row["reason"])
        self.assertTrue(row["evidence"]["sha256"], "the red receipt was not hashed as evidence")

    # @verify=PRJ.3
    def test_a_receipt_outside_the_window_is_unproven(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root, generated_at="2026-11-10T10:00:00+00:00")  # 31 days before NOW
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("re-probe", row["reason"])
        self.assertIsNone(row["evidence"]["recorded_at"])

    # @verify=PRJ.4
    def test_every_seed_project_has_a_row_and_the_static_status(self) -> None:
        seed = json.loads((ROOT / "seed" / "programme.json").read_text(encoding="utf-8"))
        seed_keys = {project["key"] for project in seed["projects"]}
        rows = {row["id"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        self.assertEqual(
            set(rows),
            {f"project:{key}" for key in seed_keys},
            "the ledger and the seed name different projects",
        )
        # M5V joins the seed on the open #1749 lane; on main the invariant above is the whole
        # claim: a project the seed carries has exactly one row, so a seed addition without a
        # ledger rebuild fails this test by name.
        if "M5V" in seed_keys:
            self.assertIn("project:M5V", rows)
        statuses = load_verify_claims().measured_statuses(ROOT)
        for row_id, row in rows.items():
            self.assertEqual(
                row["claimed_status"],
                statuses[row_id],
                f"{row_id}: claimed_status is not the static measurement",
            )
        # The row source is the seed: a seed carrying M5V (the #1749 lane) gets its row on the
        # next project-probe run without a full --build, and without a hand edit.
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "seed").mkdir()
            (root / "seed" / "programme.json").write_text(
                json.dumps({"projects": [{"key": "M5V", "name": "Video editing studio"}]}),
                encoding="utf-8",
            )
            fixture = {"schema": "claims/v1", "evidence_window_days": 30, "rows": []}
            added = module.enumerate_project_claims(fixture, root)
        self.assertEqual(added, 1)
        self.assertEqual([row["id"] for row in fixture["rows"]], ["project:M5V"])
        self.assertEqual(fixture["rows"][0]["verdict"], "UNPROVEN")

    # @verify=PRJ.5
    def test_a_recorded_claim_keeps_the_probes_time(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            evidence = receipt(pathlib.Path(tmp), generated_at="2026-12-08T10:00:00+00:00")
            row = module.record(
                project_ledger(), "project:FIXTURE", "PROVEN", evidence, "verifier", "fixture", None
            )
            explicit = module.record(
                project_ledger(),
                "project:FIXTURE",
                "PROVEN",
                evidence,
                "verifier",
                "fixture",
                None,
                "2026-12-01T00:00:00Z",
            )
        self.assertEqual(
            dt.datetime.fromisoformat(row["evidence"]["recorded_at"]),
            dt.datetime(2026, 12, 8, 10, tzinfo=dt.timezone.utc),
            "record() stamped the record time, not the receipt's generated_at",
        )
        self.assertEqual(
            dt.datetime.fromisoformat(explicit["evidence"]["recorded_at"]),
            dt.datetime(2026, 12, 1, tzinfo=dt.timezone.utc),
            "--recorded-at was not honoured",
        )

    # @verify=PRJ.6
    def test_an_active_pin_does_not_red_a_correct_closure(self) -> None:
        module = load_verify_project()

        class Snapshot:
            def __init__(self, status: str) -> None:
                self.status = status

            def project(self, key: str) -> dict:
                return {"key": key, "status": self.status}

        passed, detail = module.check_project(Snapshot("closed"), "S05", {"status": "active"})
        self.assertTrue(passed, detail)
        self.assertIn("closure", detail)
        passed, _detail = module.check_project(Snapshot("active"), "S04", {"status": "closed"})
        self.assertFalse(passed, "a closed pin passed against an active row")


class ReadProof(unittest.TestCase):
    """#2143 — a read action is proven by an executed, schema-checked, receipt-bound call."""

    def proven_actions(self):
        return [
            row
            for row in ledger()["rows"]
            if row["kind"] == "action" and row["verdict"] == "PROVEN"
        ]

    # @verify=READ.1
    def test_a_probe_records_a_recomputable_receipt(self) -> None:
        rows = self.proven_actions()
        self.assertTrue(rows, "no action is proven; the read sweep has not run")
        for row in rows:
            receipt = row["evidence"].get("receipt") or {}
            self.assertEqual(receipt.get("output_sha256"), row["evidence"].get("sha256"), row["id"])
            self.assertTrue(receipt.get("command"), row["id"])
            self.assertTrue(receipt.get("revision"), row["id"])
            self.assertTrue(receipt.get("verified_by"), row["id"])
            self.assertIn(int(receipt.get("exit", 0)), range(200, 300), row["id"])

    # @verify=READ.2
    def test_a_hand_written_verdict_is_refused(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("receipts", result.stdout)

    # @verify=READ.3
    def test_a_read_with_required_fields_is_invoked_with_them(self) -> None:
        module = load_verify_claims()
        schema = {
            "type": "object",
            "required": ["name", "project_id"],
            "properties": {
                "name": {"type": "string"},
                "project_id": {"type": "string", "format": "uuid"},
            },
        }
        value, missing = module.synth_input(
            schema,
            schema,
            "x.y",
            {},
            lambda action, field, values: ("00000000-0000-0000-0000-000000000001", ""),
        )
        self.assertEqual(missing, "")
        self.assertEqual(value["name"], "verify-claims")
        self.assertEqual(value["project_id"], "00000000-0000-0000-0000-000000000001")

    # @verify=READ.4
    def test_an_unresolvable_field_is_not_a_proof(self) -> None:
        module = load_verify_claims()
        schema = {
            "type": "object",
            "required": ["project_id"],
            "properties": {"project_id": {"type": "string", "format": "uuid"}},
        }
        value, missing = module.synth_input(
            schema,
            schema,
            "x.y",
            {},
            lambda action, field, values: (None, f"input fixture absent ({field})"),
        )
        self.assertEqual(value, {})
        self.assertTrue(missing.startswith("input fixture absent (project_id)"), missing)

    # @verify=READ.5
    def test_a_conforming_response_is_proven(self) -> None:
        rows = self.proven_actions()
        self.assertTrue(rows, "no action is proven; the read sweep has not run")
        for row in rows:
            detail = row["evidence"].get("detail") or {}
            self.assertIs(detail.get("conforms"), True, row["id"])
            self.assertIn("request_id", detail, row["id"])

    # @verify=READ.6
    def test_a_non_conforming_200_is_not_proven(self) -> None:
        for row in ledger()["rows"]:
            if row["kind"] != "action" or row["verdict"] != "PROVEN":
                continue
            self.assertIsNot(
                (row["evidence"].get("detail") or {}).get("conforms"), False, row["id"]
            )
        for row in ledger()["rows"]:
            if row["verdict"] == "FALSE":
                self.assertTrue(row.get("remediation_issue"), f"{row['id']} has no remediation")

    # @verify=READ.7
    def test_every_architecture_read_row_is_classed(self) -> None:
        rows = [
            row
            for row in ledger()["rows"]
            if row["kind"] == "action" and str(row["subject"]).startswith("architecture.")
        ]
        self.assertEqual(len(rows), 40, "the architecture action set changed without a re-record")
        for row in rows:
            self.assertNotIn("schema gate only", row.get("reason") or "", row["id"])
            self.assertIn(
                row["verdict"], {"PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING"}, row["id"]
            )

    # @verify=READ.8
    def test_a_false_row_names_its_unit(self) -> None:
        for row in ledger()["rows"]:
            if row["verdict"] != "FALSE":
                continue
            self.assertTrue(row.get("remediation_issue"), f"{row['id']} has no remediation issue")

    # @verify=READ.9
    def test_each_receipt_mutation_fails(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("schema conformance", result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
