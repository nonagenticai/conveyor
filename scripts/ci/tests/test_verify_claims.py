#!/usr/bin/env python3
"""The claim ledger's own tests — the executed half of issue #2071's acceptance.

Every test here runs the command the issue's scenario names, or asserts the recorded evidence the
scenario rests on. The tags are the PR contract's bindings; a tag with no execution would be the
name-only evidence the contract exists to refuse. The `WRITE.*` tags are issue #2084's script
half: the bindings gate, the recorded run and the scratch-tenant guard.

The `PRJ.*` tests are issue #2224's acceptance: the project probe reads each committed
`docs/evidence/rework/<KEY>.json` receipt, the ledger keeps the static status beside the verdict,
and a manifest status pin that contradicts the measured row fails unless an active evidenced
architecture waiver records the deviation.

    python3 scripts/ci/tests/test_verify_claims.py
"""

from __future__ import annotations

import datetime as dt
import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parents[3]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SCREENS = ROOT / "docs" / "evidence" / "claim-screens" / "screens.json"
OUTPUTS = ROOT / "docs" / "design" / "docs" / "outputs.js"
RECEIPT_SCHEMA = "project-acceptance/v1"
# A real behavioural command declared in the fixture manifest gate_checks (U3.3 audit).
BEHAVIOURAL_COMMAND = "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2"
CARGO_TEST = "car" + "go test"
# The probe-time window's fixture clock: a receipt dated 2026-12-08 is inside it, 2026-11-10 is not.
NOW = dt.datetime(2026, 12, 11, 12, 0, tzinfo=dt.timezone.utc)


def run(*command: str) -> subprocess.CompletedProcess:
    return subprocess.run(list(command), cwd=ROOT, capture_output=True, text=True)


def verify_claims_check_args() -> list[str]:
    """`verify-claims --check` for the repo-level tests.

    The design-pack snapshot is gitignored, so a bare checkout opts in to skipping ONLY the
    snapshot-absent refusal; wherever `docs/design/data/manifest.json` is installed, the strict
    fail-closed default stands.
    """
    args = ["-I", "scripts/verify-claims.py", "--check"]
    if not (ROOT / "docs" / "design" / "data" / "manifest.json").is_file():
        args.append("--allow-absent-snapshot")
    return args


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
    scope_coverage: bool = True,
) -> pathlib.Path:
    """One `project-acceptance/v1` receipt in the shape `verify-project.py` writes."""
    script = root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
    script.parent.mkdir(parents=True, exist_ok=True)
    script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    manifest_path = root / "acceptance" / "programme" / f"{key}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    gate_checks = [f"{key}-project", f"{key}-gate"]
    scope_check = ""
    if scope_coverage:
        gate_checks.append(f"{key}-scope-coverage")
        scope_check = (
            f'\n[[check]]\nid = "{key}-scope-coverage"\ncheck = "scope_coverage"\n'
            'severity = "P0"\n'
        )
    manifest_path.write_text(
        f"""[project]
key = "{key}"
name = "{key}"
gate = "the fixture gate"
gate_checks = {gate_checks!r}

[[check]]
id = "{key}-project"
check = "project"
severity = "P0"

[[check]]
id = "{key}-gate"
kind = "command"
severity = "P0"
command = "{BEHAVIOURAL_COMMAND}"
{scope_check}""",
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
            },
            {
                "id": f"{key}-gate",
                "kind": "command",
                "severity": "P0",
                "description": "the fixture behavioural gate",
                "command": BEHAVIOURAL_COMMAND,
                "exit": 0,
                "result": "pass",
                "detail": "exit 0",
            },
        ]
        + (
            [
                {
                    "id": f"{key}-scope-coverage",
                    "check": "scope_coverage",
                    "kind": "snapshot",
                    "severity": "P0",
                    "description": "the fixture scope coverage",
                    "result": "pass",
                    "detail": "fixture scope coverage",
                }
            ]
            if scope_coverage
            else []
        ),
        "failures": failures or [],
        "warnings": [],
        "verdict": verdict,
    }
    path.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    # The truthful closure evidence the claim rule also requires: a closed row, a published
    # closure review whose Open items is None., and a distinct-approver closure gate.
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
    (data / "manifest.json").write_text(
        json.dumps({"schema": "design-snapshot/v1", "git_sha": "0" * 40}),
        encoding="utf-8",
    )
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


def write_row(name: str, effect: str, verdict: str = "UNPROVEN") -> dict:
    return {
        "id": f"action:{name}",
        "kind": "action",
        "subject": name,
        "title": name,
        "source": "docs/design/data/actions.json",
        "claim": "the action does what its schema says",
        "probe": "invoke it and read the result back",
        "claimed_status": "unrecorded",
        "verdict": verdict,
        "reason": "no probe",
        "evidence": {"detail": {"effect": effect}},
        "verified_by": "verify-claims --actions (Tier A)",
        "remediation_issue": None,
    }


def write_document() -> dict:
    return {
        "version": 1,
        "schema": "claims/v1",
        "evidence_window_days": 30,
        "rows": [
            write_row("widgets.create", "write"),
            write_row("widgets.destroy", "destructive"),
            write_row("widgets.spend", "spend"),
        ],
    }


WRITE_TESTS = {
    "crates/api/tests/writes.rs": (
        "#[tokio::test]\n"
        'async fn widgets_create_round_trip() { invoke(registry(), "widgets.create"); }\n'
        "#[test]\n"
        'fn widgets_destroy_round_trip() { invoke(registry(), "widgets.destroy"); }\n'
    )
}


def write_bindings() -> dict:
    return {
        "schema": 1,
        "bindings": {
            "widgets.create": {
                "target": "crates/api/tests/writes.rs::widgets_create_round_trip",
                "class": "write",
            },
            "widgets.destroy": {
                "target": "crates/api/tests/writes.rs::widgets_destroy_round_trip",
                "class": "destructive",
            },
        },
        "residuals": {
            "widgets.spend": {
                "class": "spend",
                "reason": "the licence is not held",
                "owner": "programme owner",
                "review_at": "2027-01-12",
            }
        },
    }


def fake_root(ledger_document: dict, bindings: dict | None = None) -> pathlib.Path:
    """A scratch tree with this script at scripts/verify-claims.py, so the CLI's ROOT is here."""
    root = pathlib.Path(tempfile.mkdtemp(prefix="verify-claims-writes-"))
    (root / "scripts" / "claims").mkdir(parents=True)
    shutil.copy2(ROOT / "scripts" / "verify-claims.py", root / "scripts" / "verify-claims.py")
    (root / "docs" / "evidence").mkdir(parents=True)
    (root / "docs" / "evidence" / "claims.json").write_text(
        json.dumps(ledger_document), encoding="utf-8"
    )
    if bindings is not None:
        (root / "scripts" / "claims" / "write-bindings.json").write_text(
            json.dumps(bindings), encoding="utf-8"
        )
    for relative, text in WRITE_TESTS.items():
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return root


class Claims(unittest.TestCase):
    # @verify=CLAIM.1
    # @verify=INTAKE.12
    def test_every_source_claim_has_one_row(self) -> None:
        # The observation file is checked; the source set is enumerated at read time, so a merge
        # that adds an action reports it as awaiting intake rather than failing this record.
        result = run(sys.executable, *verify_claims_check_args())
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("every verdict has its evidence", result.stdout)
        ids = [row["id"] for row in ledger()["rows"]]
        self.assertEqual(len(ids), len(set(ids)), "a duplicate claim id")

    # @verify=CLAIM.2
    # @verify=CLAIM-P1.2 — the self-test rebuild names an index item beyond the recorded set
    # @verify=CLAIM-P3.1 — the self-test asserts a category sample's recorded verdict
    # @verify=CLAIM-P3.2 — an empty or ungated sample is UNPROVEN with its reason
    # @verify=CLAIM-P4.1 — a typed PROVEN is refused for every claim kind
    # @verify=CLAIM-P4.2 — a future recorded_at and a wrong evidence hash fail the check
    # @verify=CLAIM-P4.3 — a record-only screen replay never mints PROVEN
    def test_a_verdict_without_evidence_is_refused(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("self-test OK", result.stdout)

    # @verify=CLAIM.3
    def test_an_unproven_screen_is_published_as_unproven(self) -> None:
        json_path = ROOT / "docs" / "design" / "data" / "coverage.json"
        js_path = ROOT / "docs" / "design" / "data" / "coverage.js"
        if not (json_path.exists() and js_path.exists()):
            # Both are gitignored build outputs: scripts/ci/build-design-pack.sh materialises them
            # before checking, so a clean checkout (the scenario-attest runner included) has
            # neither. Generate to the same fixpoint (up to 3 rounds) before --check must pass.
            for _ in range(3):
                generated = run(sys.executable, "-I", "scripts/build-coverage.py")
                self.assertEqual(generated.returncode, 0, generated.stdout + generated.stderr)
                result = run(sys.executable, "-I", "scripts/build-coverage.py", "--check")
                if result.returncode == 0:
                    break
        else:
            result = run(sys.executable, "-I", "scripts/build-coverage.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        record = json.loads(json_path.read_text(encoding="utf-8"))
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
    # @verify=SCR.P4.2
    def test_the_gate_refuses_a_hand_typed_live(self) -> None:
        result = run("node", "docs/design/scripts/check-coverage.cjs", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("10/10", result.stdout)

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
        rows = [row for row in ledger()["rows"] if row["kind"] == "screen"]
        self.assertEqual(len(evidence["screens"]), len(rows), "the probe did not visit every screen")
        digest = sha256(SCREENS)
        probed = {f"screen:{screen['key']}" for screen in evidence["screens"]}
        # A destination the probe has not visited has no evidence: the ledger enumerates it from
        # the page map, and the honest state is UNPROVEN with a named reason. Every row the probe
        # did visit must cite that probe and no other file.
        self.assertTrue({row["id"] for row in rows} >= probed, "a probed screen has no ledger row")
        for row in rows:
            if row["id"] in probed:
                self.assertEqual(
                    (row.get("evidence") or {}).get("sha256"),
                    digest,
                    f"{row['id']} cites other evidence",
                )
            else:
                self.assertIsNone(row.get("evidence"), f"{row['id']} has evidence but was not probed")
                self.assertEqual(row["verdict"], "UNPROVEN", row["id"])
                self.assertTrue(row["reason"], f"{row['id']} is unproven with no reason")

    # @verify=REDRESS.1
    def test_a_record_only_replay_never_cites_an_unprobed_screen(self) -> None:
        # Measured 2026-12-14: record_screens assigned evidence before the screen-is-None
        # branch, so a record-only replay cited the probe file for a destination the probe had
        # not visited (screen:scope) and the ledger test refused it. The producer must leave the
        # row evidence-free and UNPROVEN, whatever order the branches take.
        module = load_verify_claims()
        ledger = {
            "rows": [
                {
                    "kind": "screen",
                    "id": "screen:scope",
                    "subject": "scope",
                    "verdict": "UNPROVEN",
                    "reason": "no probe recorded",
                    "evidence": None,
                    "verified_by": None,
                    "remediation_issue": None,
                }
            ]
        }
        with tempfile.TemporaryDirectory() as tmp:
            evidence_file = pathlib.Path(tmp) / "screens.json"
            evidence_file.write_text(
                json.dumps({"signed_in": True, "lease_owner": "test", "screens": []}),
                encoding="utf-8",
            )
            module.record_screens(
                ledger,
                json.loads(evidence_file.read_text(encoding="utf-8")),
                evidence_file,
                record_only=True,
            )
        row = ledger["rows"][0]
        self.assertIsNone(row["evidence"], "an unprobed screen must not cite the probe file")
        self.assertIsNone(row.get("verified_by"), "an unprobed screen has no verifier")
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertEqual(row["reason"], "the probe produced no record for this screen")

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
    # @verify=CLAIMS-SNAP.1 — every published output in the live snapshot has a row (2,203 rows)
    # @verify=CLAIM-P1.1 — one row per published output in every category (2,203 rows)
    # @verify=RECORD.1 — the ledger is re-recorded to the bundle's whole published output set
    def test_each_published_output_has_a_row(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "output"]
        # The output set is derived from the published index (#3523): the design-pack build runs
        # `verify-claims.py --intake-missing-outputs` before this test, so the working-tree
        # ledger carries one derived UNPROVEN row per published output even while the committed
        # ledger still trails a fresh database bundle. Exact set equality is asserted by
        # `test_every_published_output_has_a_ledger_row` when the index is installed; a
        # hard-coded count would have to be moved on every new published output.
        self.assertTrue(rows, "the ledger carries no output rows")
        if OUTPUTS.exists():
            module = load_verify_claims()
            index = module.parse_outputs(OUTPUTS.read_text(encoding="utf-8"))
            published = {item["id"] for item in (index or {}).get("outputs", [])}
            recorded = {row["subject"] for row in rows}
            superseded = {
                source.removeprefix("output:") for source in module.reauth_source_ids(ledger())
            }
            self.assertTrue(
                published - superseded <= recorded,
                "a published output has no ledger row; run verify-claims.py "
                "--intake-missing-outputs",
            )
        # An output the publish path has not receipted carries no evidence: it is enumerated
        # from the record and must be UNPROVEN with a reason. A receipted output carries the
        # publish detail and is PROVEN only with a behavioural proof (U3.3): page existence
        # proves the page, not the claim.
        module = load_verify_claims()
        for row in rows:
            evidence = row.get("evidence")
            if evidence is None:
                self.assertEqual(row["verdict"], "UNPROVEN", row["id"])
                self.assertTrue(row.get("reason"), row["id"])
                continue
            detail = evidence["detail"]
            self.assertIn("status", detail, row["id"])
            self.assertIn("gate", detail, row["id"])
            self.assertIn("author", detail, row["id"])
            if row["verdict"] == "PROVEN":
                self.assertIsNone(module.output_proof_problem(row), row["id"])
            else:
                self.assertTrue(row.get("reason"), row["id"])

    # @verify=CLM.R3
    def test_a_ledger_missing_a_published_output_is_refused(self) -> None:
        # A ledger that lost its output rows is internally consistent: every remaining row can
        # pass `check_rows`. The check must compare the set against the published index — PR
        # #2533 pruned 2,252 rows this way and `--check` stayed green (measured 2026-12-14).
        index = {
            "schema": "design-outputs/v1",
            "outputs": [
                {"id": "published-only", "path": "docs/output-published-only.html",
                 "category": "closure-review"}
            ],
        }
        path = pathlib.Path(tempfile.mkdtemp(prefix="claims-index-")) / "outputs.js"
        path.write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
        )
        result = run(
            sys.executable, "-I", "scripts/verify-claims.py", "--check", "--outputs-file", path
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("output:published-only", result.stderr)

        # The positive control: the committed ledger carries every output of its own index.
        module = load_verify_claims()
        complete = {
            "outputs": [
                {"id": row["subject"], "category": row.get("category") or "uncategorised"}
                for row in ledger()["rows"]
                if row["kind"] == "output"
            ]
        }
        self.assertEqual(module.missing_published_outputs(ledger(), complete), [])

        # #3043: a published id superseded by a PROVEN re-authored successor is carried, not
        # missing; a non-PROVEN successor does not account for its source. Under U3.3 the
        # regenerated reauth successors are UNPROVEN on page existence, so the source is only
        # accounted for once the successor carries a behavioural proof.
        source = "01a27f49-15d6-731d-b22f-454e49f22774"
        stale = {"outputs": [{"id": source, "category": "programme-plan"}]}
        self.assertEqual(
            module.missing_published_outputs(ledger(), stale), [f"output:{source}"]
        )
        mutated = json.loads(json.dumps(ledger()))
        with tempfile.TemporaryDirectory() as tmp:
            proof_root = pathlib.Path(tmp)
            script = proof_root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
            script.parent.mkdir(parents=True)
            script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
            proof = {
                "kind": "command_receipt",
                "command": BEHAVIOURAL_COMMAND,
                "exit": 0,
                "revision": "a" * 40,
                "output_sha256": "0" * 64,
                "verified_by": "verifier",
            }
            receipt = proof_root / "docs" / "evidence" / "proof-receipt.json"
            receipt.parent.mkdir(parents=True)
            receipt.write_text(
                json.dumps(
                    {
                        "schema": "proof-receipt/v1",
                        "commit": proof["revision"],
                        "result": "pass",
                        "proof": proof,
                    }
                ),
                encoding="utf-8",
            )
            for row in mutated["rows"]:
                if (row.get("reauth") or {}).get("source_document_id") == source:
                    row["verdict"] = "PROVEN"
                    row["evidence"]["file"] = "docs/evidence/proof-receipt.json"
                    row["evidence"]["sha256"] = sha256(receipt)
                    row["evidence"]["commit"] = proof["revision"]
                    row["evidence"]["proof"] = proof
                    self.assertIsNone(module.output_proof_problem(row, root=proof_root))
        self.assertEqual(module.missing_published_outputs(mutated, stale), [])

    # DPPUB.1: the published-output intake derives UNPROVEN rows and leaves existing rows alone.
    def test_missing_output_rows_are_derived_unproven_and_recorded(self) -> None:
        module = load_verify_claims()
        existing = {
            "id": "output:existing",
            "kind": "output",
            "subject": "existing",
            "title": "Existing output",
            "category": "closure-review",
            "source": "published outputs index",
            "claim": "the closure-review 'Existing output' is true of the live record",
            "probe": "read the page",
            "claimed_status": "built",
            "verdict": "PROVEN",
            "reason": "the page is proven",
            "evidence": {"sha256": "a" * 64, "recorded_at": "2026-12-22T00:00:00+00:00"},
            "verified_by": "browser-tester",
            "remediation_issue": None,
        }
        existing_category = {
            "id": "output-category:closure-review",
            "kind": "output-category",
            "subject": "closure-review",
            "title": "1 closure-review outputs",
            "category": "closure-review",
            "source": "published outputs index",
            "claim": "a stratified sample of the closure-review outputs is substantive",
            "probe": "a stratified sample per category",
            "claimed_status": "built",
            "verdict": "PROVEN",
            "reason": "the category sample is proven",
            "evidence": {"sha256": "b" * 64, "recorded_at": "2026-12-22T00:00:00+00:00"},
            "verified_by": "browser-tester",
            "remediation_issue": "#2997",
        }
        ledger_doc = {
            "version": 1,
            "schema": "claims/v1",
            "evidence_window_days": 30,
            "rows": [existing, existing_category],
        }
        index = {
            "schema": "design-outputs/v1",
            "outputs": [
                {
                    "id": "existing",
                    "title": "Existing output",
                    "category": "closure-review",
                    "path": "docs/output-existing.html",
                },
                {
                    "id": "new-output",
                    "title": "New review",
                    "category": "closure-review",
                    "path": "docs/output-new-output.html",
                },
                {
                    "id": "new-cat-output",
                    "title": "First plan",
                    "category": "programme-plan",
                    "path": "docs/output-new-cat-output.html",
                },
            ],
        }
        added = module.intake_missing_outputs(ledger_doc, index)
        self.assertEqual(
            sorted(row["id"] for row in added),
            [
                "output-category:programme-plan",
                "output:new-cat-output",
                "output:new-output",
            ],
        )
        rows = {row["id"]: row for row in ledger_doc["rows"]}
        self.assertEqual(
            json.dumps(rows["output:existing"], sort_keys=True),
            json.dumps(existing, sort_keys=True),
        )
        for row_id in (
            "output:new-output",
            "output:new-cat-output",
            "output-category:programme-plan",
        ):
            row = rows[row_id]
            self.assertEqual(row["verdict"], "UNPROVEN", row_id)
            self.assertEqual(row["reason"], "no probe recorded", row_id)
            self.assertEqual(row["remediation_issue"], "#2997", row_id)
            self.assertEqual(row["claimed_status"], "unrecorded", row_id)
            self.assertIsNone(row["evidence"], row_id)
            self.assertIsNone(row["verified_by"], row_id)
        self.assertEqual(rows["output:new-output"]["title"], "New review")
        self.assertEqual(rows["output:new-output"]["category"], "closure-review")
        self.assertEqual(rows["output:new-cat-output"]["category"], "programme-plan")
        # Idempotent: a second run adds nothing.
        self.assertEqual(module.intake_missing_outputs(ledger_doc, index), [])
        self.assertEqual(len(ledger_doc["rows"]), 5)

        # CLI path: writes through write_ledger and reports the count; the second run is a no-op.
        root = fake_root(
            {
                "version": 1,
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [existing, existing_category],
            }
        )
        index_path = root / "outputs.js"
        index_path.write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
        )
        first = subprocess.run(
            [
                sys.executable,
                "-I",
                "scripts/verify-claims.py",
                "--intake-missing-outputs",
                "--outputs-file",
                str(index_path),
            ],
            cwd=root,
            capture_output=True,
            text=True,
        )
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
        self.assertIn("intake recorded 3 derived UNPROVEN row(s)", first.stdout)
        stored = json.loads((root / "docs/evidence/claims.json").read_text(encoding="utf-8"))
        stored_rows = {row["id"]: row for row in stored["rows"]}
        self.assertEqual(stored_rows["output:new-output"]["verdict"], "UNPROVEN")
        self.assertEqual(stored_rows["output:new-output"]["remediation_issue"], "#2997")
        self.assertEqual(
            json.dumps(stored_rows["output:existing"], sort_keys=True),
            json.dumps(existing, sort_keys=True),
        )
        second = subprocess.run(
            [
                sys.executable,
                "-I",
                "scripts/verify-claims.py",
                "--intake-missing-outputs",
                "--outputs-file",
                str(index_path),
            ],
            cwd=root,
            capture_output=True,
            text=True,
        )
        self.assertEqual(second.returncode, 0, second.stdout + second.stderr)
        self.assertIn("intake recorded 0 derived UNPROVEN row(s)", second.stdout)

    # DPPUB.2: the pack build runs the intake after the fetch and before readers.
    def test_build_runs_claims_intake_before_the_ledger_is_read(self) -> None:
        build = (ROOT / "scripts/ci/build-design-pack.sh").read_text(encoding="utf-8")
        fetch_at = build.index("scripts/ci/fetch-design-pack.sh")
        intake_at = build.index("scripts/verify-claims.py --intake-missing-outputs")
        coverage_at = build.index("scripts/build-coverage.py")
        self.assertLess(fetch_at, intake_at, "the intake runs after the fetch")
        self.assertLess(intake_at, coverage_at, "the intake runs before coverage reads the ledger")
        pack = (ROOT / "scripts/ci/design-pack.sh").read_text(encoding="utf-8")
        self.assertIn("bash scripts/ci/build-design-pack.sh", pack, "build_pack runs the build")
        result = run("bash", "scripts/ci/design-pack.sh", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("design-pack self-test: passed=", result.stdout)

    # DPPUB.3: --check stays strict and a whole-ledger prune is refused, never silently refilled.
    def test_check_stays_strict_and_a_pruned_ledger_is_not_refilled(self) -> None:
        module = load_verify_claims()
        index = {
            "schema": "design-outputs/v1",
            "outputs": [
                {
                    "id": "published-only",
                    "title": "Published only",
                    "category": "closure-review",
                    "path": "docs/output-published-only.html",
                }
            ],
        }
        path = pathlib.Path(tempfile.mkdtemp(prefix="claims-index-")) / "outputs.js"
        path.write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
        )
        refused = run(
            sys.executable, "-I", "scripts/verify-claims.py", "--check", "--outputs-file", path
        )
        self.assertEqual(refused.returncode, 1, refused.stdout + refused.stderr)
        self.assertIn("output:published-only", refused.stderr)
        self.assertIn("have no claim row", refused.stderr)
        pruned = {
            "version": 1,
            "schema": "claims/v1",
            "evidence_window_days": 30,
            "rows": [
                {
                    "id": "action:fixture",
                    "kind": "action",
                    "subject": "fixture",
                    "verdict": "UNPROVEN",
                    "reason": "fixture",
                    "remediation_issue": "#2997",
                }
            ],
        }
        with self.assertRaises(module.ClaimError) as caught:
            module.intake_missing_outputs(pruned, index)
        self.assertIn("refusing to refill a pruned ledger", str(caught.exception))
        self.assertIn("--build", str(caught.exception))
        self.assertEqual([row["id"] for row in pruned["rows"]], ["action:fixture"])
        root = fake_root(pruned)
        index_path = root / "outputs.js"
        index_path.write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(index) + ";\n", encoding="utf-8"
        )
        before = (root / "docs/evidence/claims.json").read_text(encoding="utf-8")
        result = subprocess.run(
            [
                sys.executable,
                "-I",
                "scripts/verify-claims.py",
                "--intake-missing-outputs",
                "--outputs-file",
                str(index_path),
            ],
            cwd=root,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("refusing to refill a pruned ledger", result.stderr)
        self.assertEqual(
            (root / "docs/evidence/claims.json").read_text(encoding="utf-8"), before
        )

    # @verify=CLAIMS27.1
    def test_every_published_output_has_a_ledger_row(self) -> None:
        # The published index is built by the design pack; a checkout that does not carry it
        # (the design-pack job materialises `docs/design/docs/outputs.js`) cannot compare sets.
        if not OUTPUTS.exists():
            self.skipTest("docs/design/docs/outputs.js is not present in this checkout")
        module = load_verify_claims()
        index = module.parse_outputs(OUTPUTS.read_text(encoding="utf-8"))
        self.assertIsNotNone(index, "outputs.js is not a CONVEYOR_OUTPUTS assignment")
        published = [item["id"] for item in index.get("outputs", [])]
        self.assertEqual(len(published), len(set(published)), "the index repeats an output id")
        output_rows = [row for row in ledger()["rows"] if row["kind"] == "output"]
        recorded = [row["subject"] for row in output_rows]
        self.assertEqual(len(recorded), len(set(recorded)), "the ledger repeats an output row")
        # #3043: the published pack may predate a governed re-author — a source it still lists is
        # superseded by the PROVEN successor carrying reauth.source_document_id, and that
        # successor is the only recorded row allowed to be absent from the stale index. Under
        # U3.3 the regenerated successor is UNPROVEN on page existence, so it is PROVEN only
        # once it carries a behavioural proof.
        superseded = {
            source.removeprefix("output:") for source in module.reauth_source_ids(ledger())
        }
        successors = {row["subject"] for row in output_rows if row.get("reauth")}
        self.assertTrue(
            set(published) - superseded <= set(recorded),
            "a published output has no ledger row",
        )
        self.assertTrue(set(recorded) - set(published) <= successors)
        self.assertTrue(set(published) - set(recorded) <= superseded)
        for row in output_rows:
            if row["subject"] in successors:
                if module.output_proof_problem(row, root=ROOT) is None:
                    self.assertEqual(row.get("verdict"), "PROVEN", row["id"])
                else:
                    self.assertEqual(row.get("verdict"), "UNPROVEN", row["id"])
                    self.assertIn("page existence proves the page", row.get("reason") or "", row["id"])
        categories = {item.get("category") or "uncategorised" for item in index["outputs"]}
        category_rows = [row for row in ledger()["rows"] if row["kind"] == "output-category"]
        self.assertEqual({row["subject"] for row in category_rows}, categories)
        self.assertEqual(module.missing_published_outputs(ledger(), index), [])
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    # @verify=CLAIMS-SNAP.2 — the three FR Test outputs are re-authored successors and uncategorised is unproven on page existence
    def test_claims_snapshot_fr_test_outputs_are_reauthored(self) -> None:
        rows = ledger()["rows"]
        self.assertEqual(
            [row["id"] for row in rows if row.get("verdict") == "FALSE"],
            [],
            "no claim row carries verdict FALSE",
        )
        fr_test = [
            row
            for row in rows
            if row["kind"] == "output"
            and ((row.get("evidence") or {}).get("detail") or {}).get("author") == "FR Test"
        ]
        self.assertEqual(fr_test, [], "an output is still authored by FR Test")
        former = {
            "01a27f49-15d6-731d-b22f-454e49f22774": "output:01a28a20-d6ab-71bf-922b-80320ec9c2f1",
            "01a27f49-db3b-7574-a8a8-4c7085b77ff3": "output:01a28a21-4056-719d-b6bc-165f02dd2e65",
            "01a27f4a-06c9-70b7-a3f0-101ca41d0e92": "output:01a28a21-72d7-7696-aee6-23ee94aaad24",
        }
        by_source = {
            (row.get("reauth") or {}).get("source_document_id"): row
            for row in rows
            if row["kind"] == "output" and row.get("reauth")
        }
        for source, successor in former.items():
            row = by_source.get(source)
            self.assertIsNotNone(row, f"{source}: no successor row carries reauth")
            self.assertEqual(row["id"], successor)
            # A page observation under a resolved gate proves the page, not the claim (U3.3).
            self.assertEqual(row["verdict"], "UNPROVEN", row["id"])
            self.assertEqual(row.get("remediation_issue"), "#2997", row["id"])
            self.assertIn("page existence proves the page", row.get("reason") or "", row["id"])
            detail = (row.get("evidence") or {}).get("detail") or {}
            self.assertIs(detail.get("gate_resolved"), True, row["id"])
            self.assertNotIn(
                detail.get("author"), (None, "FR Test", "conveyor-e2e"), row["id"]
            )
        category = next(
            row for row in rows if row["id"] == "output-category:uncategorised"
        )
        self.assertEqual(category["category"], "uncategorised")
        self.assertEqual(category["verdict"], "UNPROVEN")
        self.assertIn("not PROVEN", category.get("reason") or "")

    # @verify=CLAIM.10
    # @verify=CLAIM-P2.1 — a test-identity author is FALSE with its remediation unit
    # @verify=CLAIM-P2.2 — an ungated output is UNPROVEN with a measurable reason
    # @verify=CLAIM-P2.3 — a page observation under a resolved gate is not proof of the claim
    def test_the_gate_an_output_was_published_under_is_recorded(self) -> None:
        module = load_verify_claims()
        for row in (row for row in ledger()["rows"] if row["kind"] == "output"):
            evidence = row.get("evidence")
            if evidence is None:
                continue
            detail = evidence["detail"]
            if row["verdict"] == "PROVEN":
                self.assertIsNotNone(detail.get("gate"), row["id"])
                self.assertNotIn(detail.get("author"), ("conveyor-e2e", "FR Test"), row["id"])
                self.assertIsNone(module.output_proof_problem(row), row["id"])
            elif row["verdict"] == "FALSE":
                self.assertIn("test identity", row["reason"], row["id"])
            elif "skeleton" in row["reason"]:
                self.assertIn("skeleton", row["reason"], row["id"])
            elif detail.get("status") != 200:
                # A transport read failure is the upstream's, not the claim's: the row stays
                # UNPROVEN and says so rather than counting as a disproof.
                self.assertIn("not disproved", row["reason"], row["id"])
            elif detail.get("gate_resolved") is True:
                self.assertIn("page existence proves the page", row["reason"], row["id"])
            else:
                self.assertIn("recorded gate", row["reason"], row["id"])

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
        self.assertIn("scripts/verify-claims.py --check", gate)


class ScreenProbeLease(unittest.TestCase):
    """#2498 — the screen probe never starts a second Chrome (SCR.P4.1).

    The probe runs under the machine-wide browser lease. When the lease is unavailable it
    refuses before the probe command is built, so no second Chrome starts and no evidence is
    written — the refusal is the behaviour, not the message.
    """

    # @verify=SCR.P4.1
    def test_the_probe_refuses_without_the_machine_wide_lease(self) -> None:
        module = load_verify_claims()
        ledger = {
            "schema": "claims/v1",
            "rows": [{"id": "screen:fixture", "kind": "screen", "subject": "fixture"}],
        }
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            out = root / "evidence"
            previous = os.environ.get("BROWSER_LEASE")
            os.environ["BROWSER_LEASE"] = str(root / "no-such-browser-lease.py")
            try:
                with self.assertRaises(module.ClaimError) as refused:
                    module.probe_screens(
                        ledger,
                        ROOT,
                        "https://example.invalid",
                        root / "password",
                        out,
                    )
            finally:
                if previous is None:
                    os.environ.pop("BROWSER_LEASE", None)
                else:
                    os.environ["BROWSER_LEASE"] = previous
        message = str(refused.exception)
        self.assertIn("browser-lease.py", message)
        self.assertIn("refusing", message)
        # The refusal precedes the probe command: no evidence file means no second Chrome ran.
        self.assertFalse((out / "screens.json").exists())


class Intake(unittest.TestCase):
    """#2353 — every registry action carries one evidenced ledger row.

    The registry (`docs/design/data/actions.json`, minus `fixtures.*`) is the source set; the
    ledger must hold exactly one row per action with a non-null evidence object. The read proof
    is recorded by a live, schema-checked invocation and cited by receipt hash; the write proof
    is the bound test run (`--writes`).
    """

    def intake_root(self, actions: list[str], rows: list[dict]) -> pathlib.Path:
        root = pathlib.Path(tempfile.mkdtemp(prefix="verify-claims-intake-"))
        self.addCleanup(lambda: shutil.rmtree(root, ignore_errors=True))
        (root / "docs" / "design" / "data").mkdir(parents=True)
        (root / "docs" / "design" / "data" / "actions.json").write_text(
            json.dumps({"actions": actions}), encoding="utf-8"
        )
        return root

    # @verify=INTAKE.1
    def test_a_missing_registry_row_is_refused(self) -> None:
        module = load_verify_claims()
        rows = [write_row("widgets.create", "write")]
        root = self.intake_root(["widgets.create", "widgets.orphan", "fixtures.timeout"], rows)
        failures = module.intake_failures(
            root, {"schema": "claims/v1", "evidence_window_days": 30, "rows": rows}
        )
        self.assertEqual(len(failures), 1, failures)
        self.assertIn("action:widgets.orphan", failures[0])
        self.assertNotIn("fixtures.timeout", " ".join(failures))

        # A row that exists but carries no evidence object is refused by name too, and a
        # duplicated row is a second row for one claim.
        bare = write_row("widgets.orphan", "write")
        bare["evidence"] = None
        root = self.intake_root(["widgets.create", "widgets.orphan"], [])
        failures = module.intake_failures(
            root,
            {
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [write_row("widgets.create", "write"), bare],
            },
        )
        self.assertTrue(any("action:widgets.orphan" in item and "no evidence" in item
                            for item in failures), failures)
        failures = module.intake_failures(
            root,
            {
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [write_row("widgets.create", "write"), bare, dict(bare)],
            },
        )
        self.assertTrue(any("action:widgets.orphan" in item and "2 rows" in item
                            for item in failures), failures)

        # The gate passes only when every registry action has its evidenced row.
        failures = module.intake_failures(
            root,
            {
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [write_row("widgets.create", "write"), write_row("widgets.orphan", "write")],
            },
        )
        self.assertEqual(failures, [])

    # @verify=INTAKE.2
    def test_every_registry_action_has_evidence(self) -> None:
        module = load_verify_claims()
        failures = module.intake_failures(ROOT, ledger())
        self.assertEqual(failures, [])
        rows = [row for row in ledger()["rows"] if row["kind"] == "action"]
        self.assertEqual(len(rows), len({row["subject"] for row in rows}), "a duplicated action row")
        for row in rows:
            self.assertIsInstance(row.get("evidence"), dict, f"{row['id']} carries no evidence")

    # @verify=INTAKE.3
    # @verify=INTAKE.4
    # @verify=INTAKE.5
    # @verify=INTAKE.6
    # @verify=INTAKE.7
    def test_the_five_served_writes_are_run_proven(self) -> None:
        # The five served writes are bound to their executing tests and PROVEN from the recorded
        # ci-public run 48932613005 at b7b66ef1; the PROVEN row carries the revision, test and
        # run id the write gate requires.
        expected = {
            "jobs.create": "jobs_create_creates_the_catalogue_position",
            "jobs.update": "jobs_update_edits_under_the_version_and_requests_activation",
            "jobs.retire": "jobs_retire_retires_the_position",
            "jobs.release": "jobs_release_publishes_an_immutable_release",
            "programme_config.set": "programme_config_set_writes_under_the_precondition",
        }
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "action"}
        for action, test in expected.items():
            row = rows[action]
            self.assertEqual(row["verdict"], "PROVEN", action)
            evidence = row["evidence"]
            self.assertEqual(evidence.get("test"), test, action)
            self.assertEqual(evidence.get("run_id"), "48932613005", action)
            self.assertTrue(
                str(evidence.get("revision", "")).startswith("b7b66ef1"), action
            )

    # @verify=INTAKE.9
    # @verify=INTAKE.10
    # @verify=INTAKE.11
    # @verify=INTAKE.13
    def test_the_read_receipt_proves_the_three_actions(self) -> None:
        # The offline receipt/row assertion: one receipt records one live invocation per read,
        # its input, status and response, the schema check (or the exact refusal), and the
        # deployed identity; each row cites it by sha256 and reports the receipt's own outcome.
        actions = ("programme_config.get", "review.artifacts", "storyboards.export")
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "action"}
        receipts = set()
        for name in actions:
            row = rows[name]
            evidence = row["evidence"]
            detail = evidence["detail"]
            path = ROOT / detail["evidence_file"]
            self.assertTrue(path.is_file(), f"{name} cites a missing receipt {path}")
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            self.assertEqual(detail["evidence_sha256"], digest, f"{name} cites another receipt")
            receipts.add(detail["evidence_file"])
            document = json.loads(path.read_text(encoding="utf-8"))
            probe = document["rows"][name]
            transport = probe.get("transport", "http")
            self.assertEqual(transport, detail.get("transport", "http"), name)
            self.assertEqual(probe["output_sha256"], detail["response_sha256"], name)
            self.assertEqual(probe["input"], detail["input"], name)
            # The row never claims more than the call returned: PROVEN on a 2xx whose output
            # satisfied the deployed schema, or on the operator transport's exit 0 (#2353).
            if transport == "operator":
                self.assertEqual(probe.get("exit"), detail.get("exit"), name)
                proven = probe.get("exit") == 0 and probe.get("conforms") is True
            else:
                self.assertEqual(probe["status"], detail["status"], name)
                proven = 200 <= int(probe["status"]) < 300 and probe.get("conforms") is True
            self.assertEqual(row["verdict"], "PROVEN" if proven else "UNPROVEN", name)
            if not proven:
                marker = probe.get("status")
                marker = marker if marker is not None else probe.get("exit")
                self.assertIn(str(marker), row["reason"], name)
        self.assertEqual(len(receipts), 1, "the three reads cite one receipt")
        document = json.loads((ROOT / receipts.pop()).read_text(encoding="utf-8"))
        self.assertEqual(document["tenant"], "claims-scratch-conveyor")
        self.assertEqual(
            document["programme_tenant_refusal"]["receipt"],
            "docs/evidence/claim-probes/20261212T063740Z-claims-intake-reads.json",
        )
        self.assertEqual(document["manifest"]["actions_served"], 868)
        # The deployed image is an OCI reference whose authority is its registry:
        # parse it and compare the host exactly, never as a substring (#2353).
        image = document["deployment"]["image"]
        self.assertEqual(urllib.parse.urlsplit("//" + image).hostname, "ghcr.io", image)
        self.assertEqual(document["deployment"]["revision"], "816")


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


class ProjectAcceptance(unittest.TestCase):
    """#2497 — the project's own acceptance manifest is the source and its receipt is the proof.

    @verify=PRJ.P1.1, @verify=PRJ.P1.2, @verify=PRJ.P2.1, @verify=PRJ.P2.2,
    @verify=PRJ.P3.1, @verify=PRJ.P3.2 and @verify=PRJ.P4.1
    """

    # @verify=PRJ.P1.1
    def test_a_manifest_bearing_project_is_probed_not_declared_empty(self) -> None:
        module = load_verify_claims()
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
                            },
                            {
                                "key": "OTHER",
                                "name": "Other project",
                                "meta": {"plan": "docs/plans/other.md"},
                            },
                        ]
                    }
                ),
                encoding="utf-8",
            )
            (root / "docs" / "plans").mkdir(parents=True)
            # The plan declares no Verify line; the manifest is still the acceptance source.
            (root / "docs" / "plans" / "fixture.md").write_text(
                "# Fixture\n\nNo executable acceptance here.\n", encoding="utf-8"
            )
            (root / "docs" / "plans" / "other.md").write_text(
                "# Other\n\n| **OTHER** | output | signed off |\n", encoding="utf-8"
            )
            write_manifest(root, "FIXTURE", ("FIXTURE-project", "FIXTURE-check"))
            claims = {claim["subject"]: claim for claim in module.project_claims(root)}
        row = claims["FIXTURE"]
        self.assertIn("acceptance/programme/FIXTURE.toml", row["probe"])
        self.assertIn("FIXTURE-project", row["probe"])
        self.assertIn("FIXTURE-check", row["probe"])
        self.assertNotIn("honest_empty", row)
        other = claims["OTHER"]
        self.assertIn("honest_empty", other)
        self.assertIn("acceptance/programme/OTHER.toml", other["honest_empty"])
        self.assertIn('output: "Other project"', other["honest_empty"])
        self.assertIn("gate:", other["honest_empty"])
        # The committed ledger carries the manifest probe for the manifest-bearing projects.
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        for key in ("S00", "SPEC-V2", "T20", "DESIGN-PUBLISH"):
            self.assertIn(f"acceptance/programme/{key}.toml", rows[key]["probe"], key)
            self.assertNotEqual(rows[key]["verdict"], "HONEST-EMPTY", key)

    # @verify=PRJ.P1.2
    def test_an_unresolved_gate_check_is_refused(self) -> None:
        module = load_verify_project()
        manifest_document = {
            "project": {"gate": "fixture gate", "gate_checks": ["missing-check"]},
            "check": [{"id": "ok", "severity": "P0"}],
        }
        required, detail = module.gate_problem(
            manifest_document,
            {"status": "active"},
            [{"id": "ok", "result": "pass"}],
        )
        self.assertTrue(required)
        self.assertTrue(detail and "resolves to no check" in detail, detail)
        # The executor's own self-test carries the resolving and non-resolving gate fixtures.
        result = run(sys.executable, "-I", str(ROOT / "scripts" / "verify-project.py"), "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    # @verify=PRJ.P2.1
    def test_a_project_manifest_runs_and_writes_its_receipt(self) -> None:
        module = load_verify_project()
        with tempfile.TemporaryDirectory() as tmp:
            base = pathlib.Path(tmp)
            data = base / "data"
            (base / "docs").mkdir(parents=True)
            data.mkdir()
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
            evidence_dir = base / "evidence"
            manifest_path = base / "FIXTURE.toml"
            manifest_path.write_text(
                '[project]\nkey = "FIXTURE"\nevidence_class = "document"\ngate = "fixture gate"\n'
                'gate_checks = ["FIXTURE-ok"]\n\n'
                '[[check]]\nid = "FIXTURE-ok"\nkind = "command"\nseverity = "P0"\n'
                'command = "exit 0"\n',
                encoding="utf-8",
            )
            green = module.run_project(
                "FIXTURE", data, manifest_path, evidence_dir, quiet=True
            )
            stored = json.loads((evidence_dir / "FIXTURE.json").read_text(encoding="utf-8"))
            self.assertEqual(green["verdict"], "green")
            self.assertEqual(stored["schema"], "project-acceptance/v1")
            self.assertEqual(stored["snapshot"]["git_sha"], "a" * 40)
            self.assertTrue(stored["checks"])
            for check in stored["checks"]:
                self.assertIn("result", check)
            manifest_path.write_text(
                '[project]\nkey = "FIXTURE"\nevidence_class = "document"\ngate = "fixture gate"\n'
                'gate_checks = ["FIXTURE-ok"]\n\n'
                '[[check]]\nid = "FIXTURE-ok"\nkind = "command"\nseverity = "P0"\n'
                'command = "exit 1"\n',
                encoding="utf-8",
            )
            red = module.run_project(
                "FIXTURE", data, manifest_path, evidence_dir, quiet=True
            )
            self.assertEqual(red["verdict"], "red")
            self.assertFalse(any(c["result"] == "pass" and c["id"] == "FIXTURE-ok" for c in red["checks"]))

    # @verify=PRJ.P2.2
    def test_a_red_or_absent_receipt_is_unproven_with_its_first_failing_check(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            write_manifest(root, "FIXTURE", ("FIXTURE-project",))
            receipt(
                root,
                verdict="red",
                failures=["FIXTURE-project (P0): status is 'active', expected 'closed'"],
            )
            row = claim_row()
            row["receipt"] = {
                "state": "RUN",
                "conclusion": "success",
                "run_id": "1",
                "revision": "a" * 40,
                "exit": 0,
            }
            ledger = {"schema": "claims/v1", "evidence_window_days": 30, "rows": [row]}
            unproven = module.probe_projects(ledger, root, now=NOW)
            red_row = ledger["rows"][0]
            self.assertEqual(unproven, 1)
            self.assertEqual(red_row["verdict"], "UNPROVEN")
            self.assertIn("FIXTURE-project", red_row["reason"])
            self.assertEqual(red_row["remediation_issue"], "#2997")
            self.assertNotIn("receipt", red_row)
            self.assertNotIn("execution", red_row)
            # An absent receipt is refused with the path named.
            pathlib.Path(root / "docs" / "evidence" / "rework" / "FIXTURE.json").unlink()
            absent = {"schema": "claims/v1", "evidence_window_days": 30, "rows": [claim_row()]}
            unproven = module.probe_projects(absent, root, now=NOW)
            self.assertEqual(unproven, 1)
            self.assertEqual(absent["rows"][0]["verdict"], "UNPROVEN")
            self.assertIn("no acceptance receipt", absent["rows"][0]["reason"])
            self.assertEqual(absent["rows"][0]["remediation_issue"], "#2997")

    # @verify=PRJ.P3.1
    def test_the_ledger_uses_the_manifest_not_the_plans_prose(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        manifests = sorted(
            path.stem for path in (ROOT / "acceptance" / "programme").glob("*.toml")
        )
        for key in manifests:
            row = rows.get(key)
            self.assertIsNotNone(row, key)
            self.assertIn(f"acceptance/programme/{key}.toml", row["probe"], key)
            self.assertNotEqual(row["verdict"], "HONEST-EMPTY", f"{key} stays honest-empty")
            self.assertNotIn("receipt", row, f"{key} carries a CI-run receipt")
            self.assertTrue(
                (ROOT / "docs" / "evidence" / "rework" / f"{key}.json").is_file(),
                f"{key} has no receipt",
            )

    # @verify=PRJ.P3.2
    def test_a_manifestless_project_is_honest_with_its_output_and_gate(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        seed = json.loads((ROOT / "seed" / "programme.json").read_text(encoding="utf-8"))
        for project in seed["projects"]:
            key = project["key"]
            if (ROOT / "acceptance" / "programme" / f"{key}.toml").is_file():
                continue
            row = rows[key]
            self.assertEqual(row["verdict"], "HONEST-EMPTY", key)
            self.assertIn(f"acceptance/programme/{key}.toml", row["reason"], key)
            self.assertIn("output:", row["reason"], key)
            self.assertIn("gate:", row["reason"], key)
            self.assertEqual(row["remediation_issue"], "#2997", key)
        # GEMBA-WALK gained a manifest and a green receipt.
        self.assertTrue((ROOT / "acceptance" / "programme" / "GEMBA-WALK.toml").is_file())
        self.assertTrue((ROOT / "docs" / "evidence" / "rework" / "GEMBA-WALK.json").is_file())
        self.assertNotEqual(rows["GEMBA-WALK"]["verdict"], "HONEST-EMPTY")

    # @verify=PRJ.P4.1
    def test_every_unproven_project_names_its_remediation(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "project"]
        for row in rows:
            if row["verdict"] == "UNPROVEN":
                self.assertEqual(row["remediation_issue"], "#2997", row["id"])
            if row["verdict"] in ("UNPROVEN", "HONEST-EMPTY"):
                self.assertTrue(row.get("reason"), row["id"])
            if row["verdict"] == "PROVEN":
                self.assertEqual(row["remediation_issue"], None, row["id"])
        # The probe stamps the remediation on a missing receipt as well.
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            write_manifest(root, "FIXTURE", ("FIXTURE-project",))
            fixture = {
                "schema": "claims/v1",
                "evidence_window_days": 30,
                "rows": [claim_row()],
            }
            module.probe_projects(fixture, root, now=NOW)
        self.assertEqual(fixture["rows"][0]["verdict"], "UNPROVEN")
        self.assertEqual(fixture["rows"][0]["remediation_issue"], "#2997")


class WriteProofs(unittest.TestCase):
    """Issue #2084's script half: the bindings gate, the recorded run and the tenant guard."""

    def setUp(self) -> None:
        self.root = fake_root(write_document(), write_bindings())
        self.addCleanup(lambda: shutil.rmtree(self.root, ignore_errors=True))
        self.logs = self.root / "logs"
        self.logs.mkdir()
        (self.logs / "run-9.log").write_text(
            "        PASS [   0.001s] (   1/2) conveyor-api api::tests::widgets_create_round_trip\n",
            encoding="utf-8",
        )
        (self.logs / "run-10.log").write_text(
            "        FAIL [   0.001s] (   2/2) conveyor-api api::tests::widgets_destroy_round_trip\n",
            encoding="utf-8",
        )
        (self.logs / "run-11.log").write_text(
            "        PASS [   0.001s] (   1/1) conveyor-api api::tests::some_other_test\n",
            encoding="utf-8",
        )
        (self.logs / "run-12.log").write_text(
            "        FAIL [   0.001s] (   1/1) conveyor-api api::tests::widgets_create_round_trip\n",
            encoding="utf-8",
        )

    def cli(self, *arguments: str) -> subprocess.CompletedProcess:
        return subprocess.run(
            [sys.executable, "-I", str(self.root / "scripts" / "verify-claims.py"), *arguments],
            cwd=self.root,
            capture_output=True,
            text=True,
        )

    def runs_file(self, name: str, document: dict) -> str:
        (self.root / name).write_text(json.dumps(document), encoding="utf-8")
        return name

    # @verify=WRITE.1
    # @verify=INTAKE.8
    # @verify=ci-flow.verify-claims-remeasure.1
    def test_every_measured_write_claim_is_bound_or_named(self) -> None:
        module = load_verify_claims()
        effects = {row["subject"]: effect for row, effect in module.write_claim_rows(ledger())}
        self.assertEqual(
            {effect: sum(1 for item in effects.values() if item == effect)
             for effect in ("write", "publish", "destructive", "spend", "send")},
            # Measured 2026-12-11 on the tree that merged origin/main, from the deployed
            # manifest's Tier-A effect classes and the recorded run: the merged manifest serves
            # media.generate_deck, media.mux_video and storyboards.fork (write) and
            # produce.walkthrough (spend), and storyboards.merge and youtube.token_import also
            # measure write; tool_authoring.publish is no longer a source action and leaves the
            # set. produce.run and produce.blueprints remain declared at main but absent from the
            # deployed manifest (deploy lag, #2128), so Tier A carries both MISSING — not in this
            # measured set; produce.run stays named in the bindings file and bound to
            # crates/actions/tests/produce_run.rs.
            # Re-measured 2026-12-16 on the merge of main (#2416 narration/audiobook, #2418
            # per-clip studio ops, #2568 conversation writes, #2383 site.*, #2574 blog
            # actions) with #2377 and #2779's three strategy write claims
            # (strategy.set_create, strategy.claim_add, strategy.brand_identity_set):
            # `business_capabilities.create|update` are retired with the table
            # (`capabilities.create|update` replace them) and `site.publish` is one write
            # claim bound to crates/actions/tests/site_actions.rs. Merged: 456 writes,
            # 41 destructive, 15 spend.
            # Re-measured 2026-12-16 after #2920 (claims ledger re-link closing residual
            # action claims against named owners), the #2711 demo-film actions
            # (analyse.design_tokens, analyse.environment, media.capture_static_insert,
            # media.prepare_image, media.render_static_insert, media.verify_selectors,
            # produce.demo_film, produce.film_storyboard, produce.film_timeline,
            # produce.package, produce.scene_plan, produce.vo_pack) and the #2935
            # media.verify_recording write action: 523 writes, 44 destructive, 25 spend.
            # Re-measured 2026-12-17 from the live actions sweep on the deployed manifest
            # (#3011 residual synthesis) merged with the wave-2 lanes (#2961 #2965 #2969 #2970
            # #2971 #2972 #2983 #2984 #2985 #2986 #2987), which add the governance/compliance
            # and signup/risk write actions, plus the prompt-management package's two write
            # actions (prompt_findings.apply, prompt_recipes.discard), the memory actions
            # (memory.digest_rebuild, memory.record_expire), #3059's four YouTube media write
            # actions, #3061's documents.store_artifact and session 9's three conversation-surface
            # write bindings: 622 writes, 45 destructive, 28 spend and one send.
            # Re-measured 2026-12-21 after merging #3177: the GitHub channel's write action
            # development_projects.sync_github adds one write claim: 623 writes, 45 destructive,
            # 28 spend, one send.
            # Re-measured 2026-12-24 on the merge of main's #3471 (prompt parts, #3382 effect
            # classes: blog.publish publish, prompt_recipes.discard destructive,
            # prompt_recipes.update write) with the architecture buildout lane (WP-2 #3154
            # architecture.assessments_remove destructive, #3530/#3361): 666 writes, one
            # publish, 47 destructive, 32 spend, two send.
            # Re-measured 2026-12-25: 124 bound write-run proofs were recorded from the green
            # merge_group run 51771646340, promoting six write-class actions into the measured
            # set (approvals.escalate, benefits.realization_plan, decks.slide_preview,
            # development_projects.deploy, development_projects.live_verify, pm.baseline):
            # 672 writes, one publish, 47 destructive, 32 spend, two send.
            # Re-measured at the batch merge with #3758 (content.build_verify, content.qa_record,
            # erp.invoice_from_acceptance, media.qa_page): 676 writes, one publish, 47
            # destructive, 32 spend, two send.
            # Re-measured 2026-12-28 with the work-package PR callers
            # (development_projects.pr_open, development_projects.pr_merge) and the T0
            # wbs.cards_backfill / wbs.dependencies_list / wbs.dependencies_set and
            # programme_definition_jobs.set additions, plus the agent-plan round's
            # authoring.promote_source and tenant_services.slot_sync_replay: 685 writes,
            # one publish, 47 destructive, 32 spend, two send.
            # Re-measured 2026-12-31 with channels.webhook_repair (write): 686 writes,
            # one publish, 47 destructive, 32 spend, two send.
            # @verify=WRITEPROOF.1 — the write-run proofs promote the measured write set.
            # Re-measured 2026-12-30: the row of #4595's lead.held_decide states its declared write
            # effect, like every other bound action without a recorded run.
            # Re-measured 2027-01-01: #4773 adds lead.erase, bound to the test that executes it:
            # 48 destructive.
            # Re-measured on merging tranche 0: with channels.webhook_repair (write) and
            # #4773's lead.erase merged in: 687 writes, one publish, 48 destructive,
            # 32 spend, two send.
            {"write": 687, "publish": 1, "destructive": 48, "spend": 32, "send": 2},
            "the measured write set changed without a re-measure",
        )
        # Two real bindings, so the fixture proves the measured set is covered by executions.
        real = json.loads((ROOT / "scripts" / "claims" / "write-bindings.json").read_text(encoding="utf-8"))
        bound = [name for name in sorted(real["bindings"]) if name in effects][:2]
        targets = {name: real["bindings"][name]["target"] for name in bound}
        document = {
            "schema": 1,
            "bindings": {
                name: {"target": target, "class": effects[name]}
                for name, target in targets.items()
            },
            "residuals": {
                name: {
                    "class": effect,
                    "reason": "no executable proof in this fixture",
                    "owner": "programme owner" if effect != "write" else "solution-architect",
                    "review_at": "2027-01-12",
                }
                for name, effect in effects.items()
                if name not in targets
            },
        }
        # #3382: a declared write-class action with no measured effect is refused unless the map
        # classifies it, so this complete fixture names those rows as residuals too.
        declared = module.declared_action_effects(ROOT)
        for name, effect in declared.items():
            if effect in module.WRITE_CLASSES and name not in effects and name not in targets:
                document["residuals"][name] = {
                    "class": effect,
                    "reason": "declared write-class action with no measured effect in this fixture",
                    "owner": "solution-architect",
                    "review_at": "2027-01-12",
                }
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "write-bindings.json"
            path.write_text(json.dumps(document), encoding="utf-8")
            result = run(
                sys.executable,
                "-I",
                "scripts/verify-claims.py",
                "--writes",
                "--bindings",
                str(path),
            )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn(f"writes {len(effects)}", result.stdout)
        self.assertIn("unbound 0", result.stdout)

        # A claim that is neither bound nor residual is refused by name.
        bare = write_document()
        bare["rows"].append(write_row("widgets.orphan", "write"))
        root = fake_root(bare, write_bindings())
        self.addCleanup(lambda: shutil.rmtree(root, ignore_errors=True))
        result = subprocess.run(
            [sys.executable, "-I", str(root / "scripts" / "verify-claims.py"), "--writes",
             "--bindings", "scripts/claims/write-bindings.json"],
            cwd=root,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("action:widgets.orphan", result.stderr)
        self.assertIn("no binding and no residual", result.stderr)

    # @verify=WRITE.2
    # @verify=ci-flow.verify-claims-remeasure.2
    def test_an_unresolved_binding_target_is_refused(self) -> None:
        document = write_bindings()
        document["bindings"]["widgets.create"]["target"] = (
            "crates/api/tests/absent.rs::widgets_create_round_trip"
        )
        (self.root / "scripts" / "claims" / "write-bindings.json").write_text(
            json.dumps(document), encoding="utf-8"
        )
        result = self.cli("--writes", "--bindings", "scripts/claims/write-bindings.json")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("action:widgets.create", result.stderr)
        self.assertIn("crates/api/tests/absent.rs::widgets_create_round_trip", result.stderr)

        # Execution-level negatives: a same-named non-test, a test that never names the action, and
        # a test that names a different action are all refused.
        for body in (
            'fn widgets_create_round_trip() { invoke(registry(), "widgets.create"); }\n',
            "#[test]\nfn widgets_create_round_trip() { let _ = 1; }\n",
            '#[test]\nfn widgets_create_round_trip() { invoke(registry(), "widgets.destroy"); }\n',
        ):
            (self.root / "crates" / "api" / "tests" / "writes.rs").write_text(
                body
                + '#[test]\nfn widgets_destroy_round_trip() { invoke(registry(), "widgets.destroy"); }\n',
                encoding="utf-8",
            )
            (self.root / "scripts" / "claims" / "write-bindings.json").write_text(
                json.dumps(write_bindings()), encoding="utf-8"
            )
            result = self.cli("--writes", "--bindings", "scripts/claims/write-bindings.json")
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn("action:widgets.create", result.stderr)
            self.assertIn("widgets.create", result.stderr)
            if body.startswith("fn "):
                self.assertIn("not a #[test]", result.stderr)

        # The checked-in map is reproducible from the test tree, and every binding re-resolves.
        # Merged 2026-12-16: main's narration/audiobook, site and #2574 blog actions plus
        # #2377's retired business_capabilities rows and #2779's strategy actions; 476
        # bindings and 34 residuals reproduce from the merged tree.
        # Re-measured 2026-12-16 after #2920 (claims ledger re-link closing residual action
        # claims against named owners), the #2711 demo-film actions and #2935's bound
        # media.verify_recording and content write actions plus the merged lanes: 529 bindings and 97 residuals reproduce from
        # the tree.
        # Re-measured 2026-12-17 after #3011 reclassified the live-measured non-read actions
        # (write, destructive, spend, send) and named the previously unowned rows, on the
        # wave-2 consolidation tree (its 20 new governance/compliance/signup write bindings):
        # Re-measured 2026-12-18 after #3062's live sweep measured governance.dashboard as a
        # read action proven by the sweep (removed from the write map) and
        # governance.bodies_update as a write action bound to its execution test (added),
        # #3061 adds documents.store_artifact, session 9 adds three conversation-surface write
        # bindings, and the memory-defects lane binds memory.digest_rebuild and
        # memory.record_expire to their knowledge_read_models tests:
        # plus prompt_findings.apply/prompt_recipes.discard and memory.digest_rebuild/
        # memory.record_expire. Re-measured 2026-12-20 after #3143 binds the two new §10.4
        # actions (approvals.escalate and pm.baseline) to crates/actions/tests/record_actions.rs
        # and #3138's T17 slice binds its new authoring.draft_catalogue action:
        # 560 bindings and 130 residuals reproduce.
        # Re-measured 2026-12-21 after merging main's #3143/#3138 write bindings with #3059's
        # four YouTube write bindings, #3177's GitHub channel write binding and #3200's
        # media.jeveration_text_to_image (spend):
        # 566 bindings and 130 residuals reproduce.
        # Re-measured after merging CONTENT WP4/WP2 and the T6 development gate-set with the
        # agent-platform adoption lane (#3353-#3356) and this lane's #3382 classifications
        # (decks.slide_preview bound, blog.publish publish class, benefits.realization_plan and
        # development_projects.deploy/live_verify bound to their executed tests) and the
        # architecture buildout lane's 62 unmeasured declared write-class actions carried as
        # owned residuals: 602 bindings and 209 residuals reproduce.
        # Re-measured 2026-12-25 after the research-capability lane binds its 51 research/strategy
        # write actions to their execution tests and classifies 14 parity-sample-only research
        # writes as residuals:
        # 653 bindings and 223 residuals reproduce.
        # Re-measured 2026-12-26 after merging batch-3 (#3780) with the research-capability lane:
        # 657 bindings and 224 residuals reproduce.
        # Re-measured 2026-12-28 with the work-package PR callers
        # (development_projects.pr_open, development_projects.pr_merge), the T0
        # wbs.cards_backfill / wbs.dependencies_list / wbs.dependencies_set and
        # programme_definition_jobs.set additions, and the agent-plan round's
        # authoring.promote_source and tenant_services.slot_sync_replay: 666 bindings and
        # 224 residuals reproduce.
        # Re-measured 2026-12-30: #4595 binds its write action lead.held_decide to the test that
        # executes it, so it is no residual.
        # Re-measured 2026-12-31 with channels.webhook_repair bound to its telegram_binding
        # test: 668 bindings and 224 residuals reproduce.
        # Re-measured 2027-01-01: #4773 binds lead.erase the same way.
        # Re-measured on merging tranche 0: 669 bindings and 224 residuals reproduce.
        generated = run(
            sys.executable, "-I", "scripts/claims/generate-write-bindings.py", "--check"
        )
        self.assertEqual(generated.returncode, 0, generated.stdout + generated.stderr)
        self.assertIn("669 bindings and 224 residuals reproduce", generated.stdout)

    # @verify=WRITE.3
    def test_a_passed_run_records_revision_test_and_run_id(self) -> None:
        runs = self.runs_file(
            "passed.json",
            {
                "schema": 1,
                "runs": [
                    {
                        "action": "widgets.create",
                        "test": "widgets_create_round_trip",
                        "revision": "abc1234",
                        "run_id": "run-9",
                        "status": "passed",
                        "runner": "gh-actions",
                    }
                ],
            },
        )
        result = self.cli(
            "--writes", "--record-runs", runs, "--run-log-dir", "logs",
            "--bindings", "scripts/claims/write-bindings.json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        recorded = json.loads(
            (self.root / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8")
        )
        row = next(item for item in recorded["rows"] if item["id"] == "action:widgets.create")
        self.assertEqual(row["verdict"], "PROVEN")
        self.assertEqual(
            (row["evidence"]["revision"], row["evidence"]["test"], row["evidence"]["run_id"]),
            ("abc1234", "widgets_create_round_trip", "run-9"),
        )
        self.assertEqual(row["evidence"]["detail"]["effect"], "write")
        module = load_verify_claims()
        self.assertEqual(module.check_rows(recorded, staleness=False), [])

        missing = json.loads(json.dumps(recorded))
        for item in missing["rows"]:
            if item["id"] == "action:widgets.create":
                item["evidence"].pop("run_id")
        refusals = module.check_rows(missing, staleness=False)
        self.assertTrue(any("run id" in failure for failure in refusals), refusals)

        before = (self.root / "docs" / "evidence" / "claims.json").read_bytes()
        runs = self.runs_file(
            "no-run-id.json",
            {
                "schema": 1,
                "runs": [
                    {
                        "action": "widgets.create",
                        "test": "widgets_create_round_trip",
                        "revision": "abc1234",
                        "status": "passed",
                    }
                ],
            },
        )
        result = self.cli(
            "--writes", "--record-runs", runs, "--run-log-dir", "logs",
            "--bindings", "scripts/claims/write-bindings.json",
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("run id", result.stderr)
        self.assertEqual(
            (self.root / "docs" / "evidence" / "claims.json").read_bytes(),
            before,
            "a refused run rewrote the ledger",
        )

        # The receipt is the run's own log: a log without the test, a typed status the log
        # contradicts, and no output at all are each refused.
        for run_id, phrase in (
            ("run-11", "does not contain the test"),
            ("run-12", "log says 'failed'"),
            ("run-404", "no test output"),
        ):
            typed = self.runs_file(
                f"typed-{run_id}.json",
                {
                    "schema": 1,
                    "runs": [
                        {
                            "action": "widgets.create",
                            "test": "widgets_create_round_trip",
                            "revision": "abc1234",
                            "run_id": run_id,
                            "status": "passed",
                        }
                    ],
                },
            )
            result = self.cli(
                "--writes", "--record-runs", typed, "--run-log-dir", "logs",
                "--bindings", "scripts/claims/write-bindings.json",
            )
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(phrase, result.stderr)
            self.assertEqual(
                (self.root / "docs" / "evidence" / "claims.json").read_bytes(),
                before,
                f"a refused run ({run_id}) rewrote the ledger",
            )

    # @verify=WRITE.4
    def test_a_failed_run_is_false_and_names_its_remediation(self) -> None:
        runs = self.runs_file(
            "failed.json",
            {
                "schema": 1,
                "runs": [
                    {
                        "action": "widgets.destroy",
                        "test": "widgets_destroy_round_trip",
                        "revision": "abc1234",
                        "run_id": "run-10",
                        "status": "failed",
                        "remediation_issue": "#2084",
                    }
                ],
            },
        )
        result = self.cli(
            "--writes", "--record-runs", runs, "--run-log-dir", "logs",
            "--bindings", "scripts/claims/write-bindings.json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        recorded = json.loads(
            (self.root / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8")
        )
        row = next(item for item in recorded["rows"] if item["id"] == "action:widgets.destroy")
        self.assertEqual(row["verdict"], "FALSE")
        self.assertEqual(row["remediation_issue"], "#2084")

        before = (self.root / "docs" / "evidence" / "claims.json").read_bytes()
        unfixed = self.runs_file(
            "unfixed.json",
            {
                "schema": 1,
                "runs": [
                    {
                        "action": "widgets.destroy",
                        "test": "widgets_destroy_round_trip",
                        "revision": "abc1234",
                        "run_id": "run-11",
                        "status": "failed",
                    }
                ],
            },
        )
        result = self.cli(
            "--writes",
            "--record-runs",
            unfixed,
            "--run-log-dir",
            "logs",
            "--bindings",
            "scripts/claims/write-bindings.json",
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("remediation", result.stderr)
        self.assertEqual((self.root / "docs" / "evidence" / "claims.json").read_bytes(), before)

    def test_a_ledger_effect_that_disagrees_with_the_declaration_is_refused(self) -> None:
        module = load_verify_claims()
        declarations = self.root / "crates" / "actions" / "src"
        declarations.mkdir(parents=True, exist_ok=True)
        (declarations / "widgets.rs").write_text(
            '#[crate::action(\n    name = "widgets.create",\n    effect = "write"\n)]\n'
            '#[crate::action(\n    name = "widgets.destroy",\n    effect = "destructive"\n)]\n'
            '#[crate::action(\n    name = "widgets.publish",\n    effect = "publish"\n)]\n',
            encoding="utf-8",
        )
        self.assertEqual(
            module.declared_action_effects(self.root),
            {
                "widgets.create": "write",
                "widgets.destroy": "destructive",
                "widgets.publish": "publish",
            },
        )
        # The declaration is destructive; a stale ledger row still says write.
        stale = write_document()
        stale["rows"][1]["evidence"]["detail"]["effect"] = "write"
        failures = module.check_rows(stale, staleness=False, root=self.root)
        self.assertTrue(
            any(
                "action:widgets.destroy" in failure
                and "'write'" in failure
                and "'destructive'" in failure
                for failure in failures
            ),
            failures,
        )
        failures, _ = module.check_writes(stale, write_bindings(), self.root)
        self.assertTrue(
            any(
                "action:widgets.destroy" in failure and "declared effect" in failure
                for failure in failures
            ),
            failures,
        )
        # A binding class that disagrees with the declared effect is refused too.
        consistent = write_document()
        bad_bindings = write_bindings()
        bad_bindings["bindings"]["widgets.destroy"]["class"] = "write"
        failures, _ = module.check_writes(consistent, bad_bindings, self.root)
        self.assertTrue(
            any(
                "action:widgets.destroy" in failure
                and "binding class 'write'" in failure
                and "declared effect 'destructive'" in failure
                for failure in failures
            ),
            failures,
        )
        # #3382: publish is a proof class of its own (crates/proof-core), so a stale `write`
        # observation of a declared `publish` action is refused like any other disagreement.
        publish = write_document()
        publish["rows"].append(write_row("widgets.publish", "write"))
        failures = module.check_rows(publish, staleness=False, root=self.root)
        self.assertTrue(
            any(
                "action:widgets.publish" in failure
                and "'write'" in failure
                and "'publish'" in failure
                for failure in failures
            ),
            failures,
        )
        agree = write_document()
        agree["rows"].append(write_row("widgets.publish", "publish"))
        self.assertEqual(module.check_rows(agree, staleness=False, root=self.root), [])

    # @verify=PFG.1
    def test_blog_publish_declaration_ledger_and_binding_agree_on_publish(self) -> None:
        # #3382 P1: the declaration is `publish` (the canonical Effect scale ranks publish above
        # write), the ledger observation is refreshed to that class, and the binding says
        # publish; verify-claims --check passes on the real ledger.
        module = load_verify_claims()
        declared = module.declared_action_effects(ROOT)
        self.assertEqual(declared.get("blog.publish"), "publish")
        row = next(
            item for item in ledger()["rows"] if item.get("id") == "action:blog.publish"
        )
        self.assertEqual(module.evidence_effect(row), "publish")
        self.assertEqual(row["verdict"], "PROVEN")
        bindings = json.loads(
            (ROOT / "scripts" / "claims" / "write-bindings.json").read_text(encoding="utf-8")
        )
        self.assertEqual(bindings["bindings"]["blog.publish"]["class"], "publish")
        result = run(sys.executable, *verify_claims_check_args())
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    # @verify=PFG.2
    def test_a_declared_proof_class_action_without_a_measured_effect_is_classified(self) -> None:
        # #3382 P2: a declared write-class action whose ledger row has no measured effect is
        # refused until the bindings map classifies it with the declared class.
        module = load_verify_claims()
        declared = {"widgets.create": "write"}
        unmeasured = write_document()
        unmeasured["rows"][0]["evidence"] = {"detail": {}}
        unmeasured = {"version": 1, "schema": "claims/v1", "evidence_window_days": 30,
                      "rows": [unmeasured["rows"][0]]}
        # No classification: refused by check_rows when a bindings document is supplied, and by
        # check_writes.
        failures = module.check_rows(
            unmeasured, staleness=False, root=self.root, declared_effects=declared,
            bindings={"schema": 1, "bindings": {}, "residuals": {}},
        )
        self.assertTrue(
            any(
                "action:widgets.create" in failure
                and "no measured ledger effect" in failure
                and "no binding or residual classification" in failure
                for failure in failures
            ),
            failures,
        )
        unresolved = {
            "schema": 1,
            "bindings": {
                "widgets.create": {
                    "class": "write",
                    "target": "crates/api/tests/absent.rs::widgets_create_round_trip",
                }
            },
            "residuals": {},
        }
        failures, _ = module.check_writes(
            unmeasured, unresolved, self.root, declared_effects=declared
        )
        self.assertTrue(
            any(
                "action:widgets.create" in failure and "does not resolve" in failure
                for failure in failures
            ),
            failures,
        )
        # A matching binding with a resolving target classifies it.
        bound = {
            "schema": 1,
            "bindings": {
                "widgets.create": {
                    "class": "write",
                    "target": "crates/api/tests/writes.rs::widgets_create_round_trip",
                }
            },
            "residuals": {},
        }
        self.assertEqual(
            module.check_rows(
                unmeasured, staleness=False, root=self.root, declared_effects=declared,
                bindings=bound,
            ),
            [],
        )
        failures, _ = module.check_writes(unmeasured, bound, self.root, declared_effects=declared)
        self.assertEqual(failures, [])
        # A class that disagrees with the declaration is refused, not accepted as classification.
        wrong_class = {
            "schema": 1,
            "bindings": {},
            "residuals": {
                "widgets.create": {
                    "class": "destructive",
                    "reason": "owned gap",
                    "owner": "programme owner",
                    "review_at": "2027-01-12",
                }
            },
        }
        failures = module.check_rows(
            unmeasured, staleness=False, root=self.root, declared_effects=declared,
            bindings=wrong_class,
        )
        self.assertTrue(
            any(
                "action:widgets.create" in failure and "disagrees with the declaration" in failure
                for failure in failures
            ),
            failures,
        )
        # A named owned residual with the declared class classifies it too.
        residual = {
            "schema": 1,
            "bindings": {},
            "residuals": {
                "widgets.create": {
                    "class": "write",
                    "reason": "needs a live tenant execution",
                    "owner": "solution-architect",
                    "review_at": "2027-01-12",
                }
            },
        }
        self.assertEqual(
            module.check_rows(
                unmeasured, staleness=False, root=self.root, declared_effects=declared,
                bindings=residual,
            ),
            [],
        )
        # Real tree: every declared proof-class action is measured or classified, and the five
        # actions from #3382 are named (decks.slide_preview bound, studio.propose residual).
        real_declared = module.declared_action_effects(ROOT)
        real_bindings = json.loads(
            (ROOT / "scripts" / "claims" / "write-bindings.json").read_text(encoding="utf-8")
        )
        self.assertEqual(
            module.unclassified_declared_actions(
                ledger(), real_declared, real_bindings, ROOT
            ),
            [],
        )
        for name in ("approvals.escalate", "authoring.draft_catalogue", "decks.slide_preview",
                     "pm.baseline"):
            self.assertIn(name, real_bindings["bindings"], name)
            self.assertEqual(
                real_bindings["bindings"][name]["class"], real_declared[name], name
            )
        self.assertIn("studio.propose", real_bindings["residuals"])
        self.assertEqual(
            real_bindings["residuals"]["studio.propose"]["class"],
            real_declared["studio.propose"],
        )
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--writes")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("unbound 0", result.stdout)
        self.assertIn("publish 1", result.stdout)

    def test_record_runs_refreshes_the_effect_from_declaration_or_binding(self) -> None:
        module = load_verify_claims()
        runs_file = self.root / "runs.json"
        runs_file.write_text("{}", encoding="utf-8")

        def log_source(run_id: str) -> str | None:
            path = self.logs / f"{run_id}.log"
            return path.read_text(encoding="utf-8") if path.is_file() else None

        # No declaration: the binding class is authoritative, never the stale prior detail.
        ledger_document = write_document()
        ledger_document["rows"][0]["evidence"]["detail"]["effect"] = "destructive"
        passed = {
            "schema": 1,
            "runs": [
                {
                    "action": "widgets.create",
                    "test": "widgets_create_round_trip",
                    "revision": "abc1234",
                    "run_id": "run-9",
                    "status": "passed",
                }
            ],
        }
        proven, failed, ignored, failures = module.record_runs(
            ledger_document, passed, write_bindings(), self.root, runs_file,
            now="2026-12-10T00:00:00+00:00", log_source=log_source,
        )
        self.assertEqual((proven, failed, ignored, failures), (1, 0, 0, []), failures)
        row = next(
            item for item in ledger_document["rows"] if item["id"] == "action:widgets.create"
        )
        self.assertEqual(row["evidence"]["detail"]["effect"], "write")

        # With a declaration: the declared effect overrides a stale prior detail.
        declarations = self.root / "crates" / "actions" / "src"
        declarations.mkdir(parents=True, exist_ok=True)
        (declarations / "widgets.rs").write_text(
            '#[crate::action(\n    name = "widgets.create",\n    effect = "write"\n)]\n'
            '#[crate::action(\n    name = "widgets.destroy",\n    effect = "destructive"\n)]\n',
            encoding="utf-8",
        )
        ledger_document = write_document()
        ledger_document["rows"][1]["evidence"]["detail"]["effect"] = "write"
        failed_run = {
            "schema": 1,
            "runs": [
                {
                    "action": "widgets.destroy",
                    "test": "widgets_destroy_round_trip",
                    "revision": "abc1234",
                    "run_id": "run-10",
                    "status": "failed",
                    "remediation_issue": "#2084",
                }
            ],
        }
        proven, failed, ignored, failures = module.record_runs(
            ledger_document, failed_run, write_bindings(), self.root, runs_file,
            now="2026-12-10T00:00:00+00:00", log_source=log_source,
        )
        self.assertEqual((proven, failed, ignored, failures), (0, 1, 0, []), failures)
        row = next(
            item for item in ledger_document["rows"] if item["id"] == "action:widgets.destroy"
        )
        self.assertEqual(row["verdict"], "FALSE")
        self.assertEqual(row["evidence"]["detail"]["effect"], "destructive")

        # A binding class that disagrees with the declared effect is refused, not recorded.
        bad_bindings = write_bindings()
        bad_bindings["bindings"]["widgets.destroy"]["class"] = "write"
        ledger_document = write_document()
        proven, failed, ignored, failures = module.record_runs(
            ledger_document, failed_run, bad_bindings, self.root, runs_file,
            now="2026-12-10T00:00:00+00:00", log_source=log_source,
        )
        self.assertTrue(
            any(
                "binding class 'write'" in failure and "declared effect 'destructive'" in failure
                for failure in failures
            ),
            failures,
        )
        row = next(
            item for item in ledger_document["rows"] if item["id"] == "action:widgets.destroy"
        )
        self.assertEqual(row["verdict"], "UNPROVEN")

    def test_a_write_run_row_must_cite_a_registered_run(self) -> None:
        module = load_verify_claims()
        runs_path = self.root / "scripts" / "claims" / "write-runs.json"
        runs_path.write_text(
            json.dumps(
                {
                    "schema": 1,
                    "runs": [
                        {
                            "test": "widgets_create_round_trip",
                            "revision": "abc1234",
                            "run_id": "50000000001",
                            "status": "passed",
                        }
                    ],
                }
            ),
            encoding="utf-8",
        )

        def write_run_ledger(run_id: str, verdict: str = "PROVEN") -> dict:
            document = write_document()
            row = document["rows"][0]
            row["verdict"] = verdict
            row["verified_by"] = "github-actions"
            row["remediation_issue"] = "#2084" if verdict == "FALSE" else None
            row["evidence"] = {
                "probe_id": "write-run",
                "sha256": "0" * 64,
                "revision": "abc1234",
                "test": "widgets_create_round_trip",
                "run_id": run_id,
                "recorded_at": "2026-12-10T00:00:00+00:00",
                "detail": {
                    "effect": "write",
                    "status": "passed" if verdict == "PROVEN" else "failed",
                    "target": "crates/api/tests/writes.rs::widgets_create_round_trip",
                },
            }
            return document

        matching = write_run_ledger("50000000001")
        self.assertEqual(
            module.check_rows(matching, staleness=False, root=self.root), []
        )
        failures, _ = module.check_writes(
            matching, write_bindings(), self.root
        )
        self.assertEqual(failures, [])

        missing = write_run_ledger("50729823466")
        failures = module.check_rows(missing, staleness=False, root=self.root)
        self.assertTrue(
            any(
                "action:widgets.create" in failure
                and "50729823466" in failure
                and "write-runs.json" in failure
                for failure in failures
            ),
            failures,
        )
        failures, _ = module.check_writes(missing, write_bindings(), self.root)
        self.assertTrue(
            any(
                "action:widgets.create" in failure and "write-runs.json" in failure
                for failure in failures
            ),
            failures,
        )

        # The register's status must agree with the verdict too.
        runs_path.write_text(
            json.dumps(
                {
                    "schema": 1,
                    "runs": [
                        {
                            "test": "widgets_create_round_trip",
                            "revision": "abc1234",
                            "run_id": "50000000001",
                            "status": "failed",
                        }
                    ],
                }
            ),
            encoding="utf-8",
        )
        failures = module.check_rows(matching, staleness=False, root=self.root)
        self.assertTrue(
            any("as failed, not 'passed'" in failure for failure in failures), failures
        )

        # The CLI --writes gate refuses an unregistered citation and accepts a registered one.
        claims_path = self.root / "docs" / "evidence" / "claims.json"
        claims_path.write_text(json.dumps(matching), encoding="utf-8")
        runs_path.write_text(
            json.dumps(
                {
                    "schema": 1,
                    "runs": [
                        {
                            "test": "widgets_create_round_trip",
                            "revision": "abc1234",
                            "run_id": "50000000001",
                            "status": "passed",
                        }
                    ],
                }
            ),
            encoding="utf-8",
        )
        result = self.cli(
            "--writes", "--bindings", "scripts/claims/write-bindings.json"
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        claims_path.write_text(
            json.dumps(write_run_ledger("50729823466")), encoding="utf-8"
        )
        result = self.cli(
            "--writes", "--bindings", "scripts/claims/write-bindings.json"
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("action:widgets.create", result.stderr)
        self.assertIn("write-runs.json", result.stderr)

    def test_recording_unproven_refreshes_effect_and_clears_write_run_evidence(self) -> None:
        declarations = self.root / "crates" / "actions" / "src"
        declarations.mkdir(parents=True, exist_ok=True)
        (declarations / "prompt.rs").write_text(
            '#[crate::action(\n    name = "prompt_recipes.discard",\n    effect = "destructive"\n)]\n'
            '#[crate::action(\n    name = "prompt_findings.apply",\n    effect = "write"\n)]\n',
            encoding="utf-8",
        )

        def prompt_row(name: str, test: str) -> dict:
            return {
                "id": f"action:{name}",
                "kind": "action",
                "subject": name,
                "title": name,
                "source": "docs/design/data/actions.json",
                "claim": "the action does what its schema says",
                "probe": "invoke it and read the result back",
                "claimed_status": "unrecorded",
                "verdict": "PROVEN",
                "reason": f"the bound test {test} passed at 638f5cc8 (run 50729823466)",
                "verified_by": "github-actions ci-public.yml #50729823466",
                "remediation_issue": None,
                "evidence": {
                    "probe_id": "write-run",
                    "sha256": "bccd22abd0920052a585034732eb4717d8d87b4408d14a2b870e490e822accc7",
                    "revision": "638f5cc83611c6228646c98ca642a074fb71275c",
                    "test": test,
                    "run_id": "50729823466",
                    "recorded_at": "2026-12-21T06:01:24+00:00",
                    "detail": {
                        "effect": "write",
                        "status": "passed",
                        "target": f"crates/actions/tests/{test.rsplit('_', 1)[0]}.rs::{test}",
                    },
                },
            }

        claims_path = self.root / "docs" / "evidence" / "claims.json"
        claims_path.write_text(
            json.dumps(
                {
                    "version": 1,
                    "schema": "claims/v1",
                    "evidence_window_days": 30,
                    "rows": [
                        prompt_row(
                            "prompt_recipes.discard",
                            "discard_removes_only_a_draft_and_refuses_active_or_retired",
                        ),
                        prompt_row(
                            "prompt_findings.apply",
                            "apply_moves_accepted_to_applied_and_creates_a_draft_version",
                        ),
                    ],
                }
            ),
            encoding="utf-8",
        )
        for name, effect in (
            ("prompt_recipes.discard", "destructive"),
            ("prompt_findings.apply", "write"),
        ):
            result = self.cli(
                "--record",
                f"action:{name}",
                "--verdict",
                "UNPROVEN",
                "--reason",
                "the cited write run 50729823466 is absent from write-runs.json",
                "--remediation",
                "#2997",
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

        recorded = json.loads(claims_path.read_text(encoding="utf-8"))
        for name, effect in (
            ("prompt_recipes.discard", "destructive"),
            ("prompt_findings.apply", "write"),
        ):
            row = next(
                item for item in recorded["rows"] if item["id"] == f"action:{name}"
            )
            evidence = row["evidence"]
            self.assertEqual(row["verdict"], "UNPROVEN")
            self.assertEqual(row["remediation_issue"], "#2997")
            self.assertIn("50729823466", row["reason"])
            for stale in ("run_id", "revision", "test"):
                self.assertNotIn(stale, evidence)
            self.assertIsNone(evidence["sha256"])
            self.assertEqual(evidence["detail"], {"effect": effect})
            self.assertEqual(evidence["probe_id"], f"action:{name}")
        module = load_verify_claims()
        self.assertEqual(
            module.check_rows(recorded, staleness=False, root=self.root), []
        )

    # @verify=WRITE.5
    def test_the_scratch_receipt_proves_a_round_trip(self) -> None:
        receipt_dir = ROOT / "docs" / "evidence" / "scratch-probes" / "20261210T190505Z"
        summary = json.loads((receipt_dir / "summary.json").read_text(encoding="utf-8"))
        self.assertEqual(summary["tenant"], "claims-scratch-conveyor")
        self.assertEqual((summary["count"], summary["proven"], summary["residual"], summary["failed"]), (51, 32, 19, 0))
        required = {"tenant", "class", "approval_id", "read_back", "cleanup", "proven"}
        proven = 0
        for path in sorted(receipt_dir.glob("*.json")):
            if path.name == "summary.json":
                continue
            receipt = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual(receipt["tenant"], "claims-scratch-conveyor", path.name)
            self.assertTrue(required <= set(receipt), path.name)
            if receipt.get("proven"):
                proven += 1
                self.assertIsNotNone(receipt.get("read_back"), path.name)
        self.assertEqual(proven, 32)

    # @verify=WRITE.6
    def test_the_programme_tenant_is_refused(self) -> None:
        module = load_verify_claims()
        self.assertIsNotNone(module.refuse_programme_tenant("nonagentic", "nonagentic"))
        self.assertIsNotNone(module.refuse_programme_tenant(" NONAGENTIC ", "nonagentic"))
        self.assertIsNotNone(module.refuse_programme_tenant("", "nonagentic"))
        self.assertIsNotNone(module.refuse_programme_tenant("scratch-2084", ""))
        self.assertIsNone(module.refuse_programme_tenant("scratch-2084", "nonagentic"))

    # @verify=WRITE.7
    def test_the_summary_counts_each_residual_by_class_and_reason(self) -> None:
        result = self.cli("--summary")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("writes: 3 claims; bound 2, residual 1, unbound 0", result.stdout)
        self.assertIn("residual by class: spend 1", result.stdout)
        self.assertIn("the licence is not held", result.stdout)
        self.assertIn("residuals reported PROVEN: 0", result.stdout)

        # A residual is a named gap: it can never be counted as proven.
        path = self.root / "docs" / "evidence" / "claims.json"
        document = json.loads(path.read_text(encoding="utf-8"))
        for row in document["rows"]:
            if row["id"] == "action:widgets.spend":
                row["verdict"] = "PROVEN"
                row["verified_by"] = "someone"
                row["evidence"] = {
                    "sha256": "0" * 64,
                    "recorded_at": "2026-12-10T00:00:00+00:00",
                }
        path.write_text(json.dumps(document), encoding="utf-8")
        result = self.cli("--summary")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("action:widgets.spend", result.stderr)
        self.assertIn("residual is reported as PROVEN", result.stderr)

    # @verify=WRITE.8
    def test_a_live_probe_receipt_binds_a_destructive_action(self) -> None:
        # A destructive action that no Rust test executes is proven by its scratch-tenant round
        # trip: the receipt must exist, parse, name the action, and carry proven + read-back.
        receipt = (
            self.root
            / "docs"
            / "evidence"
            / "scratch-probes"
            / "fixture"
            / "26-widgets.destroy.json"
        )
        receipt.parent.mkdir(parents=True, exist_ok=True)
        observed = {
            "action": "widgets.destroy",
            "tenant": "claims-scratch-conveyor",
            "proven": True,
            "read_back": {"detail": "the id is absent from the read payload"},
        }
        receipt.write_text(json.dumps(observed), encoding="utf-8")
        document = write_bindings()
        document["bindings"].pop("widgets.destroy")
        document["live_probes"] = {
            "widgets.destroy": {
                "receipt": "docs/evidence/scratch-probes/fixture/26-widgets.destroy.json",
                "class": "destructive",
            }
        }
        path = self.root / "scripts" / "claims" / "write-bindings.json"
        path.write_text(json.dumps(document), encoding="utf-8")
        result = self.cli("--writes", "--bindings", "scripts/claims/write-bindings.json")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("bound 2, residual 1, unbound 0", result.stdout)

        # Another tenant's receipt proves nothing, whatever else it carries.
        wrong_tenant = {**observed, "tenant": "nonagentic"}
        receipt.write_text(json.dumps(wrong_tenant), encoding="utf-8")
        result = self.cli("--writes", "--bindings", "scripts/claims/write-bindings.json")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("action:widgets.destroy", result.stderr)
        self.assertIn("claims-scratch-conveyor", result.stderr)

        # A missing receipt is refused by name.
        receipt.unlink()
        result = self.cli("--writes", "--bindings", "scripts/claims/write-bindings.json")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("action:widgets.destroy", result.stderr)
        self.assertIn("does not exist", result.stderr)

        # A claim cannot be a live probe and a residual at once.
        receipt.write_text(json.dumps(observed), encoding="utf-8")
        document["live_probes"]["widgets.spend"] = {
            "receipt": "docs/evidence/scratch-probes/fixture/26-widgets.destroy.json",
            "class": "spend",
        }
        path.write_text(json.dumps(document), encoding="utf-8")
        result = self.cli("--writes", "--bindings", "scripts/claims/write-bindings.json")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("both a live probe and a residual", result.stderr)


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
        # The committed issue registry was retired in conveyor#4369; without it the static
        # coverage cannot see open units, so the claimed_status equality is compared only
        # when a registry snapshot is present (a clean checkout has none).
        if (ROOT / "docs" / "design" / "data" / "issues.json").is_file():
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

    # @verify=ciflow.registry.3
    def test_claimed_status_only_preserves_the_reconciled_project_verdicts(self) -> None:
        import copy

        module = load_verify_claims()
        original = copy.deepcopy(ledger())
        refreshed = copy.deepcopy(original)
        module.refresh_project_claims(refreshed, ROOT, probe=False)
        before = {r["id"]: r for r in original["rows"] if r["kind"] == "project"}
        after = {r["id"]: r for r in refreshed["rows"] if r["kind"] == "project"}
        self.assertEqual(set(before), set(after))
        for row_id, row in before.items():
            self.assertEqual(after[row_id]["verdict"], row["verdict"], row_id)
            self.assertEqual(after[row_id].get("reason"), row.get("reason"), row_id)
            self.assertEqual(after[row_id].get("evidence"), row.get("evidence"), row_id)
        # Under U3.3 (behavioural proof rule) and the 2026-12-27 record reset the fresh
        # snapshot (0233ef455d) leaves every tranche planned and the WBS nodes carry zero WSJF
        # inputs, so every project receipt re-run at the live snapshot is honestly red and no
        # project is PROVEN. The claimed-status-only refresh preserves every project verdict
        # and reason unchanged.
        for key in ("T1", "T2", "T6", "T7", "T13", "T14", "T15", "T16"):
            self.assertEqual(after[f"project:{key}"]["verdict"], "UNPROVEN", key)
            self.assertIn(
                "the acceptance receipt is red",
                str(after[f"project:{key}"].get("reason") or ""),
                key,
            )
        for key in ("T12", "T20"):
            self.assertEqual(after[f"project:{key}"]["verdict"], "UNPROVEN", key)

    # @verify=ciflow.registry.1
    def test_claimed_status_only_skips_the_probe_and_keeps_verdicts(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            document = project_ledger()
            row = document["rows"][0]
            row.update(
                verdict="PROVEN",
                reason="proved by its receipt",
                evidence={"sha256": "a" * 64},
                verified_by="project probe",
            )
            from unittest import mock

            def fake_refresh(ledger_doc, _root, kinds):
                self.assertEqual(kinds, ("project",))
                ledger_doc["rows"][0]["claimed_status"] = "planned"

            with mock.patch.object(
                module, "enumerate_project_claims", return_value=1
            ), mock.patch.object(
                module, "probe_projects", side_effect=AssertionError("probe_projects ran")
            ), mock.patch.object(module, "refresh_claims", side_effect=fake_refresh):
                added, unproven = module.refresh_project_claims(document, root, probe=False)
        self.assertEqual((added, unproven), (1, None))
        self.assertEqual(row["claimed_status"], "planned")
        self.assertEqual(row["verdict"], "PROVEN")
        self.assertEqual(row["reason"], "proved by its receipt")
        self.assertEqual(row["evidence"], {"sha256": "a" * 64})

    # @verify=ciflow.registry.1
    def test_claimed_status_only_flag_is_parsed(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--help")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("--claimed-status-only", result.stdout)

    # @verify=PRJ.5
    def test_a_recorded_claim_keeps_the_probes_time(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            evidence = receipt(pathlib.Path(tmp), generated_at="2026-12-08T10:00:00+00:00")
            # The verdict is UNPROVEN because a PROVEN claim is earned by its probe, never typed
            # (#2408 P4.1); the semantics under test is the recorded time of the observation.
            row = module.record(
                project_ledger(), "project:FIXTURE", "UNPROVEN", evidence, "verifier", "fixture", None
            )
            explicit = module.record(
                project_ledger(),
                "project:FIXTURE",
                "UNPROVEN",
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
    # @verify=REM.1 — a stale status pin fails unless an evidenced architecture waiver records it
    def test_a_stale_pin_requires_an_active_evidenced_architecture_waiver(self) -> None:
        module = load_verify_project()

        class Snapshot:
            def __init__(self, status: str, waivers: list | None = None) -> None:
                self.status = status
                self._waivers = waivers or []

            def project(self, key: str) -> dict:
                return {"key": key, "id": "project-1", "status": self.status}

            def waivers(self, project_id: str) -> list:
                return [w for w in self._waivers if project_id == "project-1"]

        def waiver(**overrides) -> dict:
            row = {
                "id": "w-pin",
                "review_id": "rv-1",
                "kind": "architecture_waiver",
                "status": "active",
                "owner_user_id": "u-owner",
                "reason": "pin deviation accepted for this period",
                "reassessment_at": "2099-01-01T00:00:00+00:00",
            }
            row.update(overrides)
            return {key: value for key, value in row.items() if value is not None}

        passed, detail = module.check_project(
            Snapshot("closed"), "S05", {"status": "active"}
        )
        self.assertFalse(passed, "a stale active pin passed without a waiver")
        self.assertIn("architecture_waiver", detail)
        passed, detail = module.check_project(
            Snapshot("closed", [waiver()]), "S05", {"status": "active"}
        )
        self.assertTrue(passed, detail)
        self.assertIn("w-pin", detail)
        for label, bad in [
            ("programme kind", waiver(kind="programme")),
            ("programme waiver_type", waiver(kind=None, waiver_type="programme")),
            ("expired status", waiver(status="expired")),
            ("past reassessment", waiver(reassessment_at="2020-01-01T00:00:00+00:00")),
            ("no owner", waiver(owner_user_id="")),
            ("no reason", waiver(reason=" ")),
        ]:
            passed, detail = module.check_project(
                Snapshot("closed", [bad]), "S05", {"status": "active"}
            )
            self.assertFalse(passed, f"{label} suppressed the stale pin: {detail}")
            self.assertIn("architecture_waiver", detail)
        passed, _detail = module.check_project(
            Snapshot("active"), "S04", {"status": "closed"}
        )
        self.assertFalse(passed, "a closed pin passed against an active row")
        passed, _detail = module.check_project(
            Snapshot("active"), "S04", {"status": "active"}
        )
        self.assertTrue(passed, "a consistent active pin failed")
        # A consistent `closed` pin proves row status only: a snapshot with no closure
        # evidence cannot carry a closed claim (claim_truth.py / T0-CLAIM.2).
        passed, detail = module.check_project(
            Snapshot("closed"), "S05", {"status": "closed"}
        )
        self.assertFalse(passed, "a closed pin passed without closure evidence")
        self.assertIn("closure", detail.lower())

    # U3.3 — the corrected receipt: behavioural checks, fresh snapshot, and scenario runs.
    def test_a_page_only_receipt_is_unproven(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(
                root,
                checks=[
                    {
                        "id": "FIXTURE-project",
                        "check": "project",
                        "kind": "snapshot",
                        "severity": "P0",
                        "description": "the fixture project row",
                        "result": "pass",
                        "detail": "project row",
                    }
                ],
            )
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("no qualifying behavioural evidence", row["reason"])

    def test_a_file_shape_receipt_check_is_refused(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(
                root,
                checks=[
                    {
                        "id": "FIXTURE-file",
                        "check": "file_exists",
                        "kind": "file_exists",
                        "severity": "P0",
                        "description": "the fixture file exists",
                        "result": "pass",
                        "detail": "exists",
                    },
                    {
                        "id": "FIXTURE-gate",
                        "kind": "command",
                        "severity": "P0",
                        "description": "the fixture gate",
                        "command": BEHAVIOURAL_COMMAND,
                        "exit": 0,
                        "result": "pass",
                        "detail": "exit 0",
                    },
                ],
            )
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("file-shape/file-existence", row["reason"])

    def test_a_proven_project_needs_declared_real_behavioural_evidence(self) -> None:
        module = load_verify_claims()
        cases = (
            ("trivial command", "true", "trivial"),
            ("self-test", "python3 scripts/check-t15-gate.py --self-test", "self-test"),
            (
                "record read",
                "python3 scripts/ci/programme-record.py --check --action pm.get",
                "record read",
            ),
            ("static mapping gate", "python3 scripts/check-t15-gate.py --check", "static"),
            ("not a runner", "python3 scripts/example.py", "names no behavioural test runner"),
            (
                "missing shell target",
                "bash scripts/ci/tests/does_not_exist.sh",
                "does not exist",
            ),
            (
                "missing python target",
                "python3 -I scripts/ci/tests/does_not_exist.py",
                "does not exist",
            ),
            ("masked cargo", "cargo test || true", "shell control operator"),
            ("masked curl", "curl http://127.0.0.1:1 || true", "shell control operator"),
            ("vacuous pytest k", "pytest -k ^$", "matches no test"),
            ("collect only", "pytest --collect-only", "collect"),
            ("zero workers", "pytest -n 0", "-n 0"),
        )
        for label, command, needle in cases:
            with self.subTest(label=label), tempfile.TemporaryDirectory() as tmp:
                root = pathlib.Path(tmp)
                path = receipt(root, scope_coverage=False)
                manifest_path = root / "acceptance" / "programme" / "FIXTURE.toml"
                manifest_path.write_text(
                    manifest_path.read_text(encoding="utf-8").replace(
                        BEHAVIOURAL_COMMAND, command
                    ),
                    encoding="utf-8",
                )
                document = json.loads(path.read_text(encoding="utf-8"))
                for check in document["checks"]:
                    if check.get("kind") == "command":
                        check["command"] = command
                path.write_text(json.dumps(document), encoding="utf-8")
                ledger = project_ledger()
                module.probe_projects(ledger, root, now=NOW)
                row = ledger["rows"][0]
                self.assertEqual(row["verdict"], "UNPROVEN", label)
                self.assertIn(needle, row["reason"], label)

    def test_a_command_not_declared_in_the_manifest_is_refused(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(
                root,
                checks=[
                    {
                        "id": "FIXTURE-project",
                        "check": "project",
                        "kind": "snapshot",
                        "severity": "P0",
                        "description": "the fixture project row",
                        "result": "pass",
                        "detail": "project row",
                    },
                    {
                        "id": "FIXTURE-undeclared",
                        "kind": "command",
                        "severity": "P0",
                        "description": "an undeclared behavioural check",
                        "command": BEHAVIOURAL_COMMAND,
                        "exit": 0,
                        "result": "pass",
                        "detail": "exit 0",
                    },
                ],
            )
            ledger = project_ledger()
            module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("not declared in the manifest's gate_checks", row["reason"])

    def test_a_project_command_check_not_tied_to_the_project_is_refused(self) -> None:
        module = load_verify_claims()
        truth = module.load_claim_truth()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            script = root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
            script.parent.mkdir(parents=True)
            script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
            manifest = {
                "project": {"gate_checks": ["OTHER-gate"]},
                "check": [
                    {
                        "id": "OTHER-gate",
                        "kind": "command",
                        "command": BEHAVIOURAL_COMMAND,
                    }
                ],
            }
            check = {
                "id": "OTHER-gate",
                "kind": "command",
                "command": BEHAVIOURAL_COMMAND,
                "exit": 0,
                "result": "pass",
            }
            problem = truth.behavioural_check_problem(
                check, manifest=manifest, root=root, project_key="FIXTURE"
            )
        self.assertIsNotNone(problem)
        self.assertIn("not tied to project FIXTURE", problem or "")

    def test_project_ci_and_live_probe_checks_need_real_binding(self) -> None:
        module = load_verify_claims()
        truth = module.load_claim_truth()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root)
            ci_manifest = {
                "project": {"gate_checks": ["FIXTURE-ci"]},
                "check": [{"id": "FIXTURE-ci", "kind": "ci"}],
            }
            bad_ci = {
                "id": "FIXTURE-ci",
                "kind": "ci",
                "run_id": "12345",
                "head_sha": "b" * 40,
                "conclusion": "success",
                "result": "pass",
            }
            problem = truth.behavioural_check_problem(
                bad_ci, manifest=ci_manifest, root=root, project_key="FIXTURE"
            )
            self.assertIn("snapshot git_sha", problem or "")
            good_ci = {**bad_ci, "head_sha": "0" * 40}
            self.assertIsNone(
                truth.behavioural_check_problem(
                    good_ci, manifest=ci_manifest, root=root, project_key="FIXTURE"
                )
            )
            live_manifest = {
                "project": {"gate_checks": ["FIXTURE-probe"]},
                "check": [{"id": "FIXTURE-probe", "kind": "live_probe"}],
            }
            probe = root / "probe.json"
            probe.write_text(json.dumps({"status": 200, "read_back": {}}), encoding="utf-8")
            bare = {
                "id": "FIXTURE-probe",
                "kind": "live_probe",
                "receipt": "probe.json",
                "sha256": sha256(probe),
                "result": "pass",
            }
            problem = truth.behavioural_check_problem(
                bare, manifest=live_manifest, root=root, project_key="FIXTURE"
            )
            self.assertIn("commit it was taken at", problem or "")
            probe.write_text(
                json.dumps(
                    {
                        "status": 200,
                        "commit": "0" * 40,
                        "url": "https://example.invalid/api/health",
                        "read_back": {"ok": True},
                    }
                ),
                encoding="utf-8",
            )
            good = {**bare, "sha256": sha256(probe)}
            self.assertIsNone(
                truth.behavioural_check_problem(
                    good, manifest=live_manifest, root=root, project_key="FIXTURE"
                )
            )

    def test_command_prefixes_are_stripped_and_wrappers_refused(self) -> None:
        module = load_verify_claims()
        truth = module.load_claim_truth()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            script = root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
            script.parent.mkdir(parents=True)
            script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
            for command, needle in (
                ("env bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
                ("FOO=1 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
                ("timeout 10 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
                ("env python3 -I scripts/ci/tests/does_not_exist.py", "does not exist"),
                (
                    "env bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'",
                    "resolvable behaviour target",
                ),
                (f"env bash -c '({CARGO_TEST})'", "resolvable behaviour target"),
                ("env pytest", "no test target file"),
                ("go test ./...", "go.mod"),
                ("bun test", "package.json"),
                ("vitest run", "package.json"),
                ("jest", "package.json"),
                ("rspec", "Gemfile"),
                ("mix test", "mix.exs"),
                (f"eval {BEHAVIOURAL_COMMAND}", "shell wrapper 'eval'"),
                (f"sudo {BEHAVIOURAL_COMMAND}", "shell wrapper 'sudo'"),
                (f"xargs {BEHAVIOURAL_COMMAND}", "shell wrapper 'xargs'"),
                (f"nohup {BEHAVIOURAL_COMMAND}", "shell wrapper 'nohup'"),
                (f"docker run {BEHAVIOURAL_COMMAND}", "not a recognised behavioural runner"),
            ):
                problem = truth.behavioural_command_problem(command, root=root)
                self.assertIsNotNone(problem, command)
                self.assertIn(needle, problem or "", command)
            for command in (
                BEHAVIOURAL_COMMAND,
                f"FOO=1 {BEHAVIOURAL_COMMAND}",
                f"env FOO=1 {BEHAVIOURAL_COMMAND}",
                f"timeout 10 {BEHAVIOURAL_COMMAND}",
                f"nice -n 5 {BEHAVIOURAL_COMMAND}",
                f"command {BEHAVIOURAL_COMMAND}",
                "T20_CI_EVIDENCE='123@abc 456@def' " + BEHAVIOURAL_COMMAND,
            ):
                self.assertIsNone(
                    truth.behavioural_command_problem(command, root=root), command
                )

    def test_a_project_without_the_design_pack_snapshot_is_unproven(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root)
            for relative in (
                "docs/design/data/manifest.json",
                "docs/design/data/programme.json",
                "docs/design/data/work.json",
                "docs/design/docs/outputs.js",
            ):
                (root / relative).unlink()
            ledger = project_ledger()
            module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("snapshot is absent", row["reason"])

    def test_the_absent_snapshot_opt_in_skips_only_the_snapshot_refusal(self) -> None:
        module = load_verify_claims()
        truth = module.load_claim_truth()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root)
            for relative in (
                "docs/design/data/manifest.json",
                "docs/design/data/programme.json",
                "docs/design/data/work.json",
                "docs/design/docs/outputs.js",
            ):
                (root / relative).unlink()
            document = json.loads(
                (root / "docs" / "evidence" / "rework" / "FIXTURE.json").read_text(encoding="utf-8")
            )
            # Default stays fail-closed on the absent snapshot.
            default = truth.project_proof_problems(root, "FIXTURE", document, NOW, 30)
            self.assertTrue(any("snapshot is absent" in p for p in default), default)
            # The explicit opt-in skips ONLY the snapshot-absent refusal.
            self.assertEqual(
                truth.project_proof_problems(
                    root, "FIXTURE", document, NOW, 30, require_snapshot=False
                ),
                [],
            )
            # Receipt basics are still enforced under the opt-in.
            stale = dict(document, generated_at="2020-01-01T00:00:00+00:00")
            opted = truth.project_proof_problems(
                root, "FIXTURE", stale, NOW, 30, require_snapshot=False
            )
            self.assertTrue(opted, opted)
            self.assertFalse(any("snapshot is absent" in p for p in opted), opted)

    def test_a_proven_project_without_a_receipt_file_is_refused(self) -> None:
        module = load_verify_claims()
        row = {
            "id": "project:FIXTURE",
            "kind": "project",
            "subject": "FIXTURE",
            "verdict": "PROVEN",
            "verified_by": "verify-claims --projects",
            "evidence": {
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
            },
            "reason": "",
            "remediation_issue": None,
        }
        with tempfile.TemporaryDirectory() as tmp:
            failures = module.check_rows(
                {"schema": module.SCHEMA, "rows": [row]},
                staleness=False,
                now=NOW,
                root=pathlib.Path(tmp),
            )
        self.assertTrue(
            any(
                "PROVEN project without an acceptance receipt evidence file" in failure
                for failure in failures
            ),
            failures,
        )

    def test_a_stale_receipt_is_unproven(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root)
            manifest_path = root / "docs" / "design" / "data" / "manifest.json"
            manifest_path.write_text(
                json.dumps({"schema": "design-snapshot/v1", "git_sha": "f" * 40}),
                encoding="utf-8",
            )
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
        row = ledger["rows"][0]
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("stale", row["reason"])
        self.assertIn("f" * 40, row["reason"])

    def test_a_declared_scenario_needs_a_succeeded_run(self) -> None:
        module = load_verify_claims()
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            receipt(root)
            work_path = root / "docs" / "design" / "data" / "work.json"
            work = json.loads(work_path.read_text(encoding="utf-8"))
            work["boards"] = [{"id": "b1", "project_id": "pid-FIXTURE"}]
            work["cards"] = [
                {
                    "id": "c1",
                    "board_id": "b1",
                    "spec": {
                        "scenarios": [
                            {"key": "a-scenario", "verify": "FX.1"},
                        ]
                    },
                }
            ]
            work["runs"] = []
            work_path.write_text(json.dumps(work), encoding="utf-8")
            ledger = project_ledger()
            unproven = module.probe_projects(ledger, root, now=NOW)
            row = ledger["rows"][0]
            self.assertEqual(unproven, 1)
            self.assertEqual(row["verdict"], "UNPROVEN")
            self.assertIn("FX.1", row["reason"])
            self.assertIn("no succeeded scenario run", row["reason"])
            # A failed attempt is named, never counted.
            work["runs"] = [
                {
                    "id": "r1",
                    "project_id": "pid-FIXTURE",
                    "status": "failed",
                    "scenario_keys": ["FX.1"],
                }
            ]
            work_path.write_text(json.dumps(work), encoding="utf-8")
            ledger = project_ledger()
            module.probe_projects(ledger, root, now=NOW)
            self.assertEqual(ledger["rows"][0]["verdict"], "UNPROVEN")
            self.assertIn("recorded attempts are failed", ledger["rows"][0]["reason"])
            # A succeeded run carrying the scenario key (or the @verify id) proves it.
            for keys in (["a-scenario"], ["FX.1"]):
                work["runs"] = [
                    {
                        "id": "r2",
                        "project_id": "pid-FIXTURE",
                        "status": "succeeded",
                        "scenario_keys": keys,
                    }
                ]
                work_path.write_text(json.dumps(work), encoding="utf-8")
                ledger = project_ledger()
                unproven = module.probe_projects(ledger, root, now=NOW)
                self.assertEqual(unproven, 0, ledger["rows"][0]["reason"])
                self.assertEqual(ledger["rows"][0]["verdict"], "PROVEN")


class ProofRule(unittest.TestCase):
    """U3.3 — a claim is PROVEN only by a behavioural proof that proves it."""

    PAGE_EVIDENCE = {
        "probe_id": "outputs-live",
        "sha256": "0" * 64,
        "recorded_at": "2026-12-09T10:00:00+00:00",
        "detail": {
            "status": 200,
            "gate": "ap-1",
            "gate_resolved": True,
            "page_proven": True,
            "author": "georgiedekker",
            "skeleton": False,
        },
    }

    COMMIT_SCENARIO = "c" * 40
    COMMIT_LIVE = "d" * 40
    COMMIT_COMMAND = "a" * 40
    COMMIT_CI = "b" * 40

    PROOFS = (
        {
            "kind": "scenario_run",
            "commit": COMMIT_SCENARIO,
            "run_id": "run-1",
            "verify": "P1.1",
            "scenario_key": "a-scenario",
            "scenario_keys": ["P1.1", "a-scenario"],
            "status": "succeeded",
        },
        {
            "kind": "live_probe",
            "commit": COMMIT_LIVE,
            "command": "POST /api/actions/x/invocations",
            "exit": 200,
            "output_sha256": "0" * 64,
            "revision": "etag:e; manifest:2026-12-09T09:00:00Z",
            "verified_by": "verifier",
        },
        {
            "kind": "command_receipt",
            "command": BEHAVIOURAL_COMMAND,
            "exit": 0,
            "revision": COMMIT_COMMAND,
            "output_sha256": "0" * 64,
            "verified_by": "verifier",
        },
        {
            "kind": "ci_merge_sha",
            "commit": COMMIT_CI,
            "run_id": "12345",
            "head_sha": COMMIT_CI,
            "conclusion": "success",
            "check": "checks",
        },
    )

    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = pathlib.Path(tmp.name)
        script = self.root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
        script.parent.mkdir(parents=True)
        script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
        data = self.root / "docs" / "design" / "data"
        data.mkdir(parents=True)
        (data / "work.json").write_text(
            json.dumps(
                {
                    "runs": [
                        {
                            "id": "run-1",
                            "status": "succeeded",
                            "scenario_keys": ["P1.1", "a-scenario"],
                        },
                        {
                            "id": "run-2",
                            "status": "failed",
                            "scenario_keys": ["P1.1", "a-scenario"],
                        },
                    ]
                }
            ),
            encoding="utf-8",
        )
        receipt_path = self.root / "docs" / "evidence" / "proof-receipt.json"
        receipt_path.parent.mkdir(parents=True)
        receipt_path.write_text('{"schema":"proof-receipt/v1","behaviour":true}\n', encoding="utf-8")
        self.receipt = receipt_path
        self.receipt_sha = sha256(receipt_path)

    def output_row(
        self,
        proof: dict | None = None,
        verdict: str = "PROVEN",
        *,
        bind: bool = True,
        **evidence_overrides,
    ) -> dict:
        evidence = json.loads(json.dumps(self.PAGE_EVIDENCE))
        if proof is not None:
            evidence["proof"] = proof
            if bind:
                kind = proof.get("kind")
                commit = (
                    proof.get("revision")
                    if kind == "command_receipt"
                    else proof.get("head_sha")
                    if kind == "ci_merge_sha"
                    else proof.get("commit")
                )
                self.receipt.write_text(
                    json.dumps(
                        {
                            "schema": "proof-receipt/v1",
                            "commit": commit,
                            "result": "pass",
                            "proof": proof,
                        }
                    ),
                    encoding="utf-8",
                )
                self.receipt_sha = sha256(self.receipt)
                evidence["file"] = "docs/evidence/proof-receipt.json"
                evidence["sha256"] = self.receipt_sha
                if commit:
                    evidence["commit"] = commit
        evidence.update(evidence_overrides)
        return {
            "id": "output:claim",
            "kind": "output",
            "subject": "claim",
            "category": "claim",
            "verdict": verdict,
            "verified_by": "verify-claims --outputs",
            "evidence": evidence,
            "reason": "the gate names a recorded approval",
            "remediation_issue": None,
        }

    def category_row(self, verdict: str = "PROVEN", *, not_proven: int = 0) -> dict:
        return {
            "id": "output-category:claim",
            "kind": "output-category",
            "subject": "claim",
            "category": "claim",
            "verdict": verdict,
            "verified_by": "verify-claims --outputs --recategorize",
            "reason": "1 sampled page(s) served, no skeleton, provenance recorded",
            "remediation_issue": None,
            "evidence": {
                "sha256": "0" * 64,
                "recorded_at": "2026-12-09T10:00:00+00:00",
                "detail": {
                    "sample": 1,
                    "served": 1,
                    "skeletons": 0,
                    "unprovenance": 0,
                    "false_sample": 0,
                    "not_proven": not_proven,
                },
            },
        }

    # U3.3 proof rule: the four behavioural proof kinds and their refusals.
    def test_each_behavioural_proof_kind_proves_a_claim(self) -> None:
        module = load_verify_claims()
        for proof in self.PROOFS:
            row = self.output_row(proof)
            self.assertIsNone(module.output_proof_problem(row, root=self.root), proof["kind"])
            self.assertEqual(
                module.check_rows(
                    {"schema": module.SCHEMA, "rows": [row]},
                    staleness=False,
                    now=NOW,
                    root=self.root,
                ),
                [],
                proof["kind"],
            )
        # A malformed proof is refused by name; page-only evidence proves no claim.
        malformed = (
            ({**self.PROOFS[0], "status": "failed"}, "not succeeded"),
            ({**self.PROOFS[0], "run_id": ""}, "run_id"),
            ({**self.PROOFS[0], "scenario_keys": []}, "scenario_keys"),
            ({**self.PROOFS[0], "scenario_keys": ["a-scenario"]}, "do not carry"),
            ({**self.PROOFS[0], "run_id": "run-2"}, "not succeeded"),
            ({**self.PROOFS[0], "run_id": "run-unknown"}, "not recorded"),
            ({**self.PROOFS[1], "exit": 500}, "2xx"),
            ({**self.PROOFS[1], "output_sha256": "abc"}, "sha256"),
            ({**self.PROOFS[1], "verified_by": ""}, "verifier"),
            ({**self.PROOFS[2], "command": "true"}, "trivial"),
            (
                {**self.PROOFS[2], "command": "python3 scripts/check-t15-gate.py --self-test"},
                "self-test",
            ),
            (
                {
                    **self.PROOFS[2],
                    "command": "python3 scripts/ci/programme-record.py --check --action pm.get",
                },
                "record read",
            ),
            ({**self.PROOFS[2], "command": "python3 scripts/example.py"}, "no behavioural test runner"),
            ({**self.PROOFS[2], "exit": 1}, "not 0"),
            ({**self.PROOFS[2], "revision": "abc123"}, "40-hex"),
            ({**self.PROOFS[3], "head_sha": "abc"}, "40-hex"),
            ({**self.PROOFS[3], "conclusion": "failure"}, "success"),
            ({**self.PROOFS[3], "run_id": ""}, "run_id"),
        )
        for proof, needle in malformed:
            row = self.output_row(proof)
            problem = module.output_proof_problem(row, root=self.root)
            self.assertIsNotNone(problem, proof)
            self.assertIn(needle, problem or "", proof)
            refused = module.check_rows(
                {"schema": module.SCHEMA, "rows": [row]},
                staleness=False,
                now=NOW,
                root=self.root,
            )
            self.assertTrue(any("PROVEN output rests on page existence" in f for f in refused), refused)

    def test_a_proof_must_be_bound_to_a_hashed_evidence_file(self) -> None:
        module = load_verify_claims()
        proof = self.PROOFS[2]
        cases = (
            (self.output_row(proof, bind=False), "evidence.file is absent"),
            (
                self.output_row(proof, file="docs/evidence/absent.json"),
                "does not exist",
            ),
            (self.output_row(proof, sha256="f" * 64), "does not hash"),
            (self.output_row(proof, commit="e" * 40), "does not match the receipt commit"),
            (self.output_row(proof, file="../outside.json"), "escapes the repository root"),
        )
        for row, needle in cases:
            self.assertIn(needle, module.output_proof_problem(row, root=self.root) or "")
            refused = module.check_rows(
                {"schema": module.SCHEMA, "rows": [row]},
                staleness=False,
                now=NOW,
                root=self.root,
            )
            self.assertTrue(any("PROVEN output rests on page existence" in f for f in refused), refused)

    def test_command_targets_masking_selectors_and_empty_receipts_are_refused(self) -> None:
        module = load_verify_claims()
        proof = self.PROOFS[2]
        for command, needle in (
            ("bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("python3 -I scripts/ci/tests/does_not_exist.py", "does not exist"),
            ("cargo test || true", "shell control operator"),
            ("curl http://127.0.0.1:1 || true", "shell control operator"),
            ("pytest -k ^$", "matches no test"),
            ("pytest --collect-only", "collect"),
            ("pytest -n 0", "-n 0"),
            ("bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'", "resolvable"),
            ("env bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("FOO=1 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("timeout 10 bash scripts/ci/tests/does_not_exist.sh", "does not exist"),
            ("env python3 -I scripts/ci/tests/does_not_exist.py", "does not exist"),
            (
                "env bash -c 'bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2'",
                "resolvable",
            ),
            (f"env bash -c '({CARGO_TEST})'", "resolvable"),
            ("env pytest", "no test target file"),
            ("go test ./...", "go.mod"),
            ("bun test", "package.json"),
            ("vitest run", "package.json"),
            ("jest", "package.json"),
            ("rspec", "Gemfile"),
            ("mix test", "mix.exs"),
            (f"eval {BEHAVIOURAL_COMMAND}", "shell wrapper"),
            (f"sudo {BEHAVIOURAL_COMMAND}", "shell wrapper"),
            (f"xargs {BEHAVIOURAL_COMMAND}", "shell wrapper"),
        ):
            bad = {**proof, "command": command}
            problem = module.behavioural_proof_problem(
                bad, "command_receipt", root=self.root
            )
            self.assertIsNotNone(problem, command)
            self.assertIn(needle, problem or "", command)
            row = self.output_row(bad)
            self.assertIsNotNone(module.output_proof_problem(row, root=self.root), command)
        empty = self.root / "docs" / "evidence" / "empty.json"
        empty.parent.mkdir(parents=True, exist_ok=True)
        empty.write_text("{}", encoding="utf-8")
        row = self.output_row(
            proof,
            file="docs/evidence/empty.json",
            sha256=sha256(empty),
        )
        self.assertIn(
            "carries no proof object", module.output_proof_problem(row, root=self.root) or ""
        )
        row = self.output_row(proof)
        row["evidence"].pop("commit")
        self.assertIn(
            "evidence.commit is absent", module.output_proof_problem(row, root=self.root) or ""
        )
        bare_live = {k: v for k, v in self.PROOFS[1].items() if k != "command"}
        self.assertIn(
            "URL/action",
            module.behavioural_proof_problem(bare_live, "live_probe", root=self.root) or "",
        )

    # U3.3 proof rule: page existence proves the page, not the claim.
    def test_page_existence_never_proves_an_output_claim(self) -> None:
        module = load_verify_claims()
        row = self.output_row(None)
        self.assertIn(
            "page existence proves the page", module.output_proof_problem(row, root=self.root) or ""
        )
        refused = module.check_rows(
            {"schema": module.SCHEMA, "rows": [row]},
            staleness=False,
            now=NOW,
            root=self.root,
        )
        self.assertTrue(any("PROVEN output rests on page existence" in f for f in refused), refused)
        # The build derivation downgrades a page-only PROVEN row, keeping its observation.
        module.derive_output_claim(row, self.root)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("page existence proves the page", row["reason"])
        self.assertEqual(row["remediation_issue"], "#2997")
        self.assertIs(row["evidence"]["detail"]["gate_resolved"], True)
        # A valid behavioural proof survives the build derivation.
        kept = self.output_row(self.PROOFS[0])
        module.derive_output_claim(kept, self.root)
        self.assertEqual(kept["verdict"], "PROVEN")

    # U3.3 proof rule: a category is validated against its member rows, never its own counters.
    def test_a_category_is_validated_against_its_member_rows(self) -> None:
        module = load_verify_claims()
        unproven_member = self.output_row(None, verdict="UNPROVEN")
        category = self.category_row("PROVEN", not_proven=0)
        refused = module.check_rows(
            {"schema": module.SCHEMA, "rows": [unproven_member, category]},
            staleness=False,
            now=NOW,
            root=self.root,
        )
        self.assertTrue(any("PROVEN output category outruns its sample" in f for f in refused), refused)
        self.assertIn(
            "not PROVEN",
            module.category_proof_problem(category, [unproven_member, category], root=self.root) or "",
        )
        # A category whose sampled members each carry a valid behavioural proof is PROVEN.
        proven_member = self.output_row(self.PROOFS[0])
        self.assertEqual(
            module.check_rows(
                {"schema": module.SCHEMA, "rows": [proven_member, category]},
                staleness=False,
                now=NOW,
                root=self.root,
            ),
            [],
        )
        # The same ledger with a page-only UNPROVEN category row keeps its honest verdict.
        honest = self.category_row("UNPROVEN", not_proven=1)
        honest["reason"] = "1 of 1 sampled page(s) are not PROVEN in the ledger"
        self.assertEqual(
            module.check_rows(
                {"schema": module.SCHEMA, "rows": [unproven_member, honest]},
                staleness=False,
                now=NOW,
                root=self.root,
            ),
            [],
        )


class ReadProof(unittest.TestCase):
    """#2143 — a read action is proven by an executed, schema-checked, receipt-bound call."""

    def proven_actions(self):
        # #2143 proves a READ action by its receipt and conformance record. A write-class action
        # (write, destructive, spend, send) is a different proof: a bound test run or a scratch
        # receipt, gated by `--writes` (#2084). It carries no read receipt, so it is not a read
        # and is not here.
        write_classes = {"write", "publish", "destructive", "spend", "send"}
        return [
            row
            for row in ledger()["rows"]
            if row["kind"] == "action"
            and row["verdict"] == "PROVEN"
            and (row.get("evidence") or {}).get("detail", {}).get("effect") not in write_classes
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
            if receipt.get("transport") == "operator":
                # The operator transport's exit is the pod CLI's process exit (#2353).
                self.assertEqual(int(receipt.get("exit", 1)), 0, row["id"])
            else:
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

    def test_synthesis_handles_const_anyof_parent_and_nested_objects(self) -> None:
        module = load_verify_claims()
        value, missing = module.synth_input(
            {"const": {"fixed": True}}, {}, "x.y", {}, lambda *args: (None, "")
        )
        self.assertEqual((value, missing), ({"fixed": True}, ""))

        schema = {
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "mode": {"const": "live"},
                "until": {"type": "string", "format": "date-time"},
                "target": {
                    "type": "object",
                    "properties": {
                        "label": {"type": "string"},
                        "id": {"type": "string", "format": "uuid"},
                        "kind": {"type": "string"},
                    },
                    "required": ["label", "kind"],
                    "anyOf": [
                        {
                            "type": "object",
                            "properties": {"id": {"type": "string", "format": "uuid"}},
                            "required": ["id"],
                        }
                    ],
                },
            },
            "required": ["name", "mode", "until", "target"],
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
        self.assertEqual(value["mode"], "live")
        self.assertEqual(value["until"], "2027-01-01T00:00:00Z")
        self.assertEqual(
            value["target"],
            {
                "label": "verify-claims",
                "id": "00000000-0000-0000-0000-000000000001",
                "kind": "verify-claims",
            },
        )

    def test_a_discovered_field_without_uuid_format_resolves(self) -> None:
        module = load_verify_claims()
        calls = []
        value, missing = module.synth_field(
            {"type": "string"},
            {},
            "capabilities.get",
            "capability_id",
            {},
            lambda action, field, values: (
                calls.append((action, field)) or "00000000-0000-0000-0000-000000000002",
                "",
            ),
        )
        self.assertEqual(missing, "")
        self.assertEqual(value, "00000000-0000-0000-0000-000000000002")
        self.assertEqual(calls, [("capabilities.get", "capability_id")])

    def test_prompt_recipe_discovery_resolves_key_and_versions(self) -> None:
        module = load_verify_claims()
        requests: list[tuple[str, dict]] = []
        rows: list[dict] = [
            {"key": "agent", "version": 3, "status": "draft"},
            {"key": "agent", "version": 2, "status": "retired"},
        ]

        def fake_http(method, url, token, body=None, timeout=15, tenant=None, headers=False):
            action = url.split("/api/actions/", 1)[1].split("/", 1)[0]
            requests.append((action, body))
            if action != "prompt_recipes.list":
                raise AssertionError(f"unexpected discovery call to {action}")
            wanted = (body or {}).get("input", {})
            if wanted.get("status") == "active":
                items = [row for row in rows if row["status"] == "active"]
            elif wanted.get("key"):
                items = [row for row in rows if row["key"] == wanted["key"]]
            else:
                items = list(rows)
            document = {
                "output": {"items": items, "next_cursor": None},
                "request_id": "r",
                "duration_ms": 1,
            }
            return 200, json.dumps(document).encode()

        original = module.http
        module.http = fake_http
        try:
            get_schema = {
                "type": "object",
                "required": ["key"],
                "properties": {
                    "key": {"type": "string"},
                    "version": {"type": "integer"},
                },
            }
            rows = [{"key": "agent", "version": 3, "status": "draft"}]
            # No active row: get without a version would 404, so the discovery names the gap.
            value, missing = module.synth_input(
                get_schema,
                get_schema,
                "prompt_recipes.get",
                {},
                module.make_resolver("token", "https://example.test", "tenant"),
            )
            self.assertEqual(value, {})
            self.assertTrue(
                missing.startswith("input fixture absent (key)"), missing
            )

            requests.clear()
            rows = [{"key": "agent", "version": 3, "status": "active"}]
            value, missing = module.synth_input(
                get_schema,
                get_schema,
                "prompt_recipes.get",
                {},
                module.make_resolver("token", "https://example.test", "tenant"),
            )
            self.assertEqual((value, missing), ({"key": "agent"}, ""))
            # The get discovery asks the list for an active row (an absent version reads active).
            self.assertEqual(
                requests, [("prompt_recipes.list", {"input": {"status": "active"}})]
            )

            requests.clear()
            rows = [
                {"key": "agent", "version": 3, "status": "draft"},
                {"key": "agent", "version": 2, "status": "retired"},
            ]
            diff_schema = {
                "type": "object",
                "required": ["key", "from_version", "to_version"],
                "properties": {
                    "key": {"type": "string"},
                    "from_version": {"type": "integer"},
                    "to_version": {"type": "integer"},
                },
            }
            value, missing = module.synth_input(
                diff_schema,
                diff_schema,
                "prompt_recipes.diff",
                {},
                module.make_resolver("token", "https://example.test", "tenant"),
            )
            self.assertEqual(missing, "")
            self.assertEqual(
                value, {"key": "agent", "from_version": 3, "to_version": 2}
            )
            # The key comes from the catalogue; the keyed page yields two distinct versions for
            # the diff's sides (the list is newest first), so the probe compares real versions.
            self.assertEqual(
                requests,
                [
                    ("prompt_recipes.list", {"input": {}}),
                    ("prompt_recipes.list", {"input": {"key": "agent"}}),
                ],
            )
        finally:
            module.http = original

    def test_context_manifest_get_anchor_resolves_from_the_run_list(self) -> None:
        # #2997: context.manifest_get is only provable by the live sweep when its required
        # anchor_id resolves from a real run; the first anchor_kind enum value is `run`.
        module = load_verify_claims()
        requests: list[tuple[str, dict]] = []
        run_id = "00000000-0000-0000-0000-000000000007"

        def fake_http(method, url, token, body=None, timeout=15, tenant=None, headers=False):
            action = url.split("/api/actions/", 1)[1].split("/", 1)[0]
            requests.append((action, body))
            if action != "runs.list":
                raise AssertionError(f"unexpected discovery call to {action}")
            document = {
                "output": {"items": [{"id": run_id}], "next_cursor": None},
                "request_id": "r",
                "duration_ms": 1,
            }
            return 200, json.dumps(document).encode()

        original = module.http
        schema = {
            "type": "object",
            "required": ["anchor_kind", "anchor_id"],
            "properties": {
                "anchor_kind": {
                    "type": "string",
                    "enum": ["run", "conversation_turn", "eval_run", "prompt_audit"],
                },
                "anchor_id": {"type": "string", "format": "uuid"},
            },
        }
        module.http = fake_http
        try:
            value, missing = module.synth_input(
                schema,
                schema,
                "context.manifest_get",
                {},
                module.make_resolver("token", "https://example.test", "tenant"),
            )
            self.assertEqual(missing, "")
            self.assertEqual(value, {"anchor_kind": "run", "anchor_id": run_id})
            self.assertEqual(requests, [("runs.list", {"input": {}})])

            # No run on the tenant: the probe reports the missing fixture, never invents an id.
            requests.clear()

            def empty_http(method, url, token, body=None, timeout=15, tenant=None, headers=False):
                requests.append((url.split("/api/actions/", 1)[1].split("/", 1)[0], body))
                document = {
                    "output": {"items": [], "next_cursor": None},
                    "request_id": "r",
                    "duration_ms": 1,
                }
                return 200, json.dumps(document).encode()

            module.http = empty_http
            value, missing = module.synth_input(
                schema,
                schema,
                "context.manifest_get",
                {},
                module.make_resolver("token", "https://example.test", "tenant"),
            )
            self.assertEqual(value, {})
            self.assertTrue(
                missing.startswith("input fixture absent (anchor_id)"), missing
            )
        finally:
            module.http = original

    # @verify=READ.5
    def test_a_conforming_response_is_proven(self) -> None:
        rows = self.proven_actions()
        self.assertTrue(rows, "no action is proven; the read sweep has not run")
        for row in rows:
            detail = row["evidence"].get("detail") or {}
            self.assertIs(detail.get("conforms"), True, row["id"])
            receipt = row["evidence"].get("receipt") or {}
            if receipt.get("transport") == "operator":
                # The operator CLI carries no HTTP request id; the transport is the marker.
                self.assertEqual(detail.get("transport"), "operator", row["id"])
            else:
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
        # #2353 recorded 42 rows; #2983 adds architecture.waivers_close and waivers_renew,
        # so the served architecture set is 44 rows, each classed; 2026-12-22 the architecture
        # buildout lane's WP-2 (#3154) adds architecture.assessments_remove -> 45 rows.
        self.assertEqual(len(rows), 45, "the architecture action set changed without a re-record")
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
