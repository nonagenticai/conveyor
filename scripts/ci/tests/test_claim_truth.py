#!/usr/bin/env python3
# @verify=T0-CLAIM.1 @verify=T0-CLAIM.2
"""T0-CLAIM — no PROVEN project claim while acceptance or closure is open.

Two acceptance scenarios are driven here, over pure rule fixtures and through the two
entry points that derive a project claim:

  T0-CLAIM.1  an open acceptance (a manifest declaring open items, structured or in legacy gate
              text, or a closure review listing an open item) blocks PROVEN and names the item;
  T0-CLAIM.2  row status alone does not prove closure: a closed row whose closure review has
              open items, has no published closure review, or whose closure gate was decided by
              its own requester is refused by verify-claims and verify-project.

Run one scenario:
    python3 -I scripts/ci/tests/test_claim_truth.py T0-CLAIM.1
    python3 -I scripts/ci/tests/test_claim_truth.py T0-CLAIM.2
Run all:
    python3 -I scripts/ci/tests/test_claim_truth.py
"""

from __future__ import annotations

import datetime as dt
import importlib.util
import json
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
NOW = dt.datetime(2026, 12, 18, 12, 0, tzinfo=dt.timezone.utc)
# A real behavioural command for the fixture manifest: the declared harness executes proof checks.
BEHAVIOURAL_COMMAND = "bash scripts/ci/tests/verify_claims_proof.sh CLAIMPROOF.2"
RECEIPT_TIME = "2026-12-16T10:00:00+00:00"


def load_module(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_verify_claims():
    return load_module("verify_claims_s2", ROOT / "scripts" / "verify-claims.py")


def load_verify_project():
    return load_module("verify_project_s2", ROOT / "scripts" / "verify-project.py")


def load_claim_truth():
    return load_module("claim_truth_s2", ROOT / "scripts" / "ci" / "claim_truth.py")


# --------------------------------------------------------------------------- fixtures


def manifest_text(
    key: str,
    *,
    gate: str = "the fixture gate",
    legacy_gate: str | None = None,
    acceptance_open: object = None,
    project_status: str | None = None,
    include_project: bool = True,
    gate_checks: list[str] | None = None,
    closure_gate_id: str | None = None,
) -> str:
    gate_text = gate if legacy_gate is None else legacy_gate
    lines = [
        "[project]",
        f"key = {json.dumps(key)}",
        f"name = {json.dumps(key)}",
        f"gate = {json.dumps(gate_text)}",
        'evidence_class = "document"',
    ]
    if acceptance_open is not None:
        lines.append("acceptance_open = " + json.dumps(acceptance_open))
    checks: list[str] = []
    if include_project:
        checks.append(f"{key}-project")
    checks.append(f"{key}-gate")
    if closure_gate_id:
        checks.append(closure_gate_id)
    if gate_checks is None:
        gate_checks = checks
    lines.append("gate_checks = " + json.dumps(gate_checks))
    if include_project:
        lines += [
            "",
            "[[check]]",
            f"id = {json.dumps(key + '-project')}",
            'check = "project"',
            'severity = "P0"',
            'description = "the fixture project row"',
        ]
        if project_status:
            lines.append(f"status = {json.dumps(project_status)}")
    lines += [
        "",
        "[[check]]",
        f"id = {json.dumps(key + '-gate')}",
        'kind = "command"',
        'severity = "P0"',
        'description = "the fixture behavioural gate"',
        f"command = {json.dumps(BEHAVIOURAL_COMMAND)}",
    ]
    if closure_gate_id:
        lines += [
            "",
            "[[check]]",
            f"id = {json.dumps(closure_gate_id)}",
            'check = "closure_gate"',
            'severity = "P0"',
            'description = "the fixture closure gate"',
        ]
    return "\n".join(lines) + "\n"


def write_receipt(
    root: pathlib.Path,
    key: str,
    *,
    verdict: str = "green",
    generated_at: str = RECEIPT_TIME,
    failures: list[str] | None = None,
    check_result: str = "pass",
) -> pathlib.Path:
    path = root / "docs" / "evidence" / "rework" / f"{key}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    document = {
        "schema": "project-acceptance/v1",
        "project": key,
        "name": key,
        "gate": "the fixture gate",
        "generated_at": generated_at,
        "snapshot": {
            "path": "docs/design/data",
            "git_sha": "0" * 40,
            "generated_at": generated_at,
        },
        "manifest": f"acceptance/programme/{key}.toml",
        "kind": "all",
        "checks": [
            {
                "id": f"{key}-project",
                "check": "project",
                "kind": "snapshot",
                "severity": "P0",
                "description": "the fixture project row",
                "result": check_result,
                "detail": "project row",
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
        ],
        "failures": failures or [],
        "warnings": [],
        "verdict": verdict,
    }
    path.write_text(json.dumps(document, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def closure_review_html(
    open_items: str = "<p>None.</p>",
    decision: str = "Close the project on its acceptance evidence.",
    *,
    draft: bool = False,
    provenance_status: str = "active",
) -> str:
    front = ""
    if draft:
        front = (
            "<h2>artefact: FIXTURE\ntype: closure-review\ncategory: closure-review\n"
            "status: draft\nowner: programme-manager\nreviewer: Architecture Board</h2>"
        )
    return (
        '<!doctype html><html><body><main class="doc-body">'
        f'<dl class="output-provenance" data-provenance-kind="closure-review" '
        f'data-provenance-status="{provenance_status}"><div><dt>Status</dt>'
        f"<dd>{provenance_status}</dd></div></dl>"
        f"<h1>Closure review</h1>{front}"
        f"<h2>Open items</h2>{open_items}"
        f"<h2>Decision</h2><p>{decision}</p>"
        "</main></body></html>"
    )


def build_fixture(
    tmp: str,
    key: str = "FIXTURE",
    *,
    manifest: str | None = None,
    receipt_verdict: str = "green",
    receipt_generated_at: str = RECEIPT_TIME,
    receipt: bool = True,
    project_status: str = "closed",
    measured_status: str = "built",
    review_html: str | None = None,
    include_review: bool = True,
    review_published: bool = True,
    review_output_status: str = "active",
    include_gate: bool = True,
    gate_status: str = "approved",
    gate_requested_by: str = "requester-1",
    gate_approver: str = "approver-1",
    gate_target: str | None = None,
    project_id: str = "project-1",
) -> pathlib.Path:
    root = pathlib.Path(tmp)
    script = root / "scripts" / "ci" / "tests" / "verify_claims_proof.sh"
    script.parent.mkdir(parents=True, exist_ok=True)
    script.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    manifest_path = root / "acceptance" / "programme" / f"{key}.toml"
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(manifest if manifest is not None else manifest_text(key), encoding="utf-8")
    if receipt:
        write_receipt(
            root,
            key,
            verdict=receipt_verdict,
            generated_at=receipt_generated_at,
        )
    data = root / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    row = {
        "key": key,
        "id": project_id,
        "status": project_status,
        "meta": {"measured_status": measured_status, "closure_outputs": ["closure-review"]},
    }
    (data / "programme.json").write_text(
        json.dumps({"projects": [row]}), encoding="utf-8"
    )
    approvals: list[dict] = []
    decisions: list[dict] = []
    if include_gate:
        gate = {
            "id": "gate-closure-1",
            "project_id": project_id,
            "gate": "closure",
            "status": gate_status,
            "requested_by": gate_requested_by,
            "created_at": "2026-12-01T00:00:00+00:00",
            "meta": {"target": gate_target or f"project/{project_id}/close"},
        }
        approvals.append(gate)
        decisions.append(
            {
                "approval_id": gate["id"],
                "decision": "approve",
                "approver_id": gate_approver,
                "created_at": "2026-12-01T01:00:00+00:00",
            }
        )
    (data / "work.json").write_text(
        json.dumps({"approvals": approvals, "approval_decisions": decisions}),
        encoding="utf-8",
    )
    for name in ("architecture", "msp", "artefacts"):
        (data / f"{name}.json").write_text(json.dumps({}), encoding="utf-8")
    (data / "manifest.json").write_text(
        json.dumps({"git_sha": "0" * 40, "generated_at": RECEIPT_TIME}), encoding="utf-8"
    )
    docs_dir = root / "docs" / "design" / "docs"
    docs_dir.mkdir(parents=True, exist_ok=True)
    outputs: list[dict] = []
    if include_review:
        outputs.append(
            {
                "id": f"out-{key}-review",
                "category": "closure-review",
                "project_key": key,
                "project_id": project_id,
                "title": f"{key} closure review",
                "published_at": "2026-12-10T00:00:00+00:00" if review_published else None,
                "path": "docs/output-review.html",
                "provenance": {"status": review_output_status},
            }
        )
        if review_html is not None:
            (docs_dir / "output-review.html").write_text(review_html, encoding="utf-8")
    (docs_dir / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = " + json.dumps({"schema": "v1", "outputs": outputs}) + ";\n",
        encoding="utf-8",
    )
    seed_dir = root / "seed"
    seed_dir.mkdir(parents=True, exist_ok=True)
    (seed_dir / "programme.json").write_text(
        json.dumps({"projects": [row]}), encoding="utf-8"
    )
    return root


def project_ledger(key: str = "FIXTURE") -> dict:
    return {
        "schema": "claims/v1",
        "evidence_window_days": 30,
        "rows": [
            {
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
        ],
    }


def probe(root: pathlib.Path, key: str = "FIXTURE") -> tuple[dict, int]:
    module = load_verify_claims()
    ledger = project_ledger(key)
    unproven = module.probe_projects(ledger, root, now=NOW)
    return ledger["rows"][0], unproven


def run_verify_project(root: pathlib.Path, key: str = "FIXTURE") -> dict:
    module = load_verify_project()
    return module.run_project(
        key,
        root / "docs" / "design" / "data",
        root / "acceptance" / "programme" / f"{key}.toml",
        root / "docs" / "evidence" / "rework",
        quiet=True,
    )


# --------------------------------------------------------------------------- T0-CLAIM.1


class ClaimOpenAcceptance(unittest.TestCase):
    """T0-CLAIM.1 — an open acceptance blocks PROVEN and names the open item."""

    def test_structured_open_manifest_blocks_proven(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                manifest=manifest_text(
                    "FIXTURE",
                    acceptance_open=["P7's live half was not exercised (owner ruling 2026-11-24)"],
                ),
                review_html=closure_review_html(),
            )
            row, unproven = probe(root)
            ct = load_claim_truth()
            self.assertEqual(
                ct.manifest_open_acceptance(
                    {"project": {"gate": "clean", "acceptance_open": ["P7's live half was not exercised"]}}
                ),
                ["P7's live half was not exercised"],
            )
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("P7's live half was not exercised", row["reason"])

    def test_legacy_gate_text_blocks_proven(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            legacy = (
                "the harness drives the loop; its acceptance remains open on four recorded items: "
                "P7's live half was not exercised (owner ruling 2026-11-24), the rollback exercise "
                "was not run, the budget refusal observed is the inference router's rather than a "
                "conveyor-side spend gate, and no live benefit delta is claimed. This text states "
                "the delivered capability and the open acceptance; it does not claim the acceptance met."
            )
            root = build_fixture(
                tmp,
                manifest=manifest_text("FIXTURE", legacy_gate=legacy),
                review_html=closure_review_html(),
            )
            row, unproven = probe(root)
            ct = load_claim_truth()
            open_items = ct.manifest_open_acceptance(
                {"project": {"gate": legacy}}
            )
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertTrue(open_items, "legacy open-acceptance gate text was not recognised")
        self.assertIn("remains open", " ".join(open_items).lower())
        self.assertTrue(
            "open acceptance" in row["reason"].lower() or "remains open" in row["reason"].lower(),
            row["reason"],
        )

    def test_closure_review_open_item_blocks_closed_claim(self) -> None:
        open_review = closure_review_html(
            "<ul><li>the rollback exercise was not run</li></ul>"
        )
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(tmp, review_html=open_review)
            row, unproven = probe(root)
            receipt = run_verify_project(root)
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("the rollback exercise was not run", row["reason"])
        self.assertEqual(receipt["verdict"], "red")
        self.assertTrue(
            any("the rollback exercise was not run" in str(c.get("detail")) for c in receipt["checks"]),
            receipt["checks"],
        )

    def test_none_statements_are_no_open_items(self) -> None:
        ct = load_claim_truth()
        for body in (
            "<p>None.</p>",
            "<p>None recorded.</p>",
            "<p>no open items</p>",
            "<p>&nbsp;None.&nbsp;</p>",
        ):
            self.assertEqual(
                ct.closure_review_open_items(closure_review_html(body)),
                [],
                body,
            )
        self.assertEqual(
            ct.closure_review_open_items(closure_review_html("<ul><li>an item</li></ul>")),
            ["an item"],
        )
        # Strict parser: an empty section is not an explicit none.
        self.assertNotEqual(
            ct.closure_review_open_items(closure_review_html("")),
            [],
            "an empty Open items section is not none",
        )
        # A comment line inside the section is content, not a skipped line.
        self.assertTrue(
            ct.closure_review_open_items(closure_review_html("<!-- owner: PM -->")),
            "a comment line is an open item",
        )
        # Every ## Open items section is read; a second section's item is open.
        two = (
            '<!doctype html><html><body><main class="doc-body">'
            "<h2>Open items</h2><p>None.</p>"
            "<h2>Notes</h2><p>Recorded.</p>"
            "<h2>Open items</h2><ul><li>the leftover item</li></ul>"
            "</main></body></html>"
        )
        self.assertEqual(
            ct.closure_review_open_items(two),
            ["the leftover item"],
        )

    def test_every_open_items_section_counts_whatever_its_heading_adds(self) -> None:
        ct = load_claim_truth()
        table = (
            "| Open item | Carrier | Status | Evidence |\n|---|---|---|---|\n"
            "| the settled item | #1 (CLOSED) | discharged — done | `proof.json` |\n"
        )
        open_row = "| the leftover item | #2 | open | - |\n"
        record = "## Open items of the earlier review — discharged\n\n"
        none = "\n## Open items\n\nNone.\n"
        html_table = (
            "<table><tr><th>Open item</th><th>Status</th><th>Evidence</th></tr>"
            "<tr><td>the settled item</td><td>discharged</td><td><code>proof.json</code></td></tr>"
            "{row}</table>"
        )
        html_open = "<tr><td>the leftover item</td><td>open</td><td>-</td></tr>"
        html_record = "<h2>Open items of the earlier review — discharged</h2>"
        html_none = "<h2>Open items</h2><p>None.</p>"
        cases = {
            "a suffixed heading": (
                "## Open items for the next tranche\n\n1. the leftover item\n" + none,
                ["1. the leftover item"],
            ),
            "a proved discharge record": (record + table + none, []),
            "an unproved row": (record + table + open_row + none, ["the leftover item"]),
            "a list of unresolved items": (
                "## Open items — unresolved\n\n- the leftover item\n" + none,
                ["- the leftover item"],
            ),
            "two sections that state none": (none + "\n## Notes\n\nEnd.\n" + none, []),
            "a suffixed heading in a page": (
                "<h2>Open items for the next tranche</h2><ul><li>the leftover item</li></ul>"
                + html_none,
                ["the leftover item"],
            ),
            "a proved discharge record in a page": (
                html_record + html_table.format(row="") + html_none,
                [],
            ),
            "an unproved row in a page": (
                html_record + html_table.format(row=html_open) + html_none,
                ["the leftover item"],
            ),
            "a numbered heading": (
                "## 7. Open items\n\n- the leftover item\n" + none,
                ["- the leftover item"],
            ),
            "a numbered heading in a page": (
                "<h2>7.2 Open items</h2><ul><li>the leftover item</li></ul>" + html_none,
                ["the leftover item"],
            ),
            "an item wrapped over two lines": (
                "## Open items\n\n1. the leftover\n   item\n2. a second\n\nA paragraph\nin two lines.\n",
                ["1. the leftover item", "2. a second", "A paragraph in two lines."],
            ),
            "a none statement with a second sentence": (
                "## Open items\n\nNone.\nThe receipt is missing.\n",
                ["None. The receipt is missing."],
            ),
            "a wrapped entry with its proof on the second line": (
                record + "- the settled item — closed,\n  see `proof.json`\n" + none,
                [],
            ),
            "a wrapped entry taken back on the second line": (
                record + "- the leftover item — closed, `proof.json`,\n  still unsigned\n" + none,
                ["- the leftover item — closed, proof.json, still unsigned"],
            ),
            "prose under an unsettled subheading": (
                record + table + "\n### Still open\n\nThe leftover item.\n" + none,
                ["The leftover item."],
            ),
            "prose under a settled subheading": (
                record + table + "\n### Notes\n\nThe table is complete.\n" + none,
                [],
            ),
            "none under an unsettled subheading": (
                record + table + "\n### Still open\n\nNone.\n" + none,
                [],
            ),
            "an unsettled subheading with nothing under it": (
                record + table + "\n### The receipt is still missing\n" + none,
                ["### The receipt is still missing"],
            ),
            "a piped code span in a listed entry": (
                record + table + "\n- the `a|b` probe is missing\n" + none,
                ["- the a|b probe is missing"],
            ),
            "prose under an unsettled subheading in a page": (
                html_record
                + html_table.format(row="")
                + "<h3>Still open</h3><p>The leftover item.</p>"
                + html_none,
                ["The leftover item."],
            ),
        }
        for name, (source, expected) in cases.items():
            with self.subTest(name):
                self.assertEqual(ct.closure_review_open_items(source), expected)

    def test_t12_fixture_false_green_before_refuse_after(self) -> None:
        # The fixture manifest carries the four open items T12 recorded before the 2026-12-20
        # acceptance decision (issue #3132); it is a fixture copy, not the live T12.toml, so
        # this rule test does not move when the project's own record is corrected.
        legacy_manifest = (
            '[project]\n'
            'key = "T12"\n'
            'name = "One organisation loop"\n'
            'gate = "T12 is built and measured built: the acceptance harness '
            '`apps/server/tests/organisation_loop.rs` drives request → PM → delivery jobs. '
            'Its acceptance — `SPEC_V2` §12: one tenant runs request → PM → delivery jobs, '
            'all audited, within budget; one benefit is baselined before its transition and '
            'measured after it, with the delta attributable to the operational area — '
            'remains open on four recorded items: P7\'s live half was not exercised '
            '(owner ruling 2026-11-24), the rollback exercise was not run, the budget '
            'refusal observed is the inference router\'s rather than a conveyor-side spend '
            'gate, and no live benefit delta is claimed. This text states the delivered '
            'capability and the open acceptance; it does not claim the acceptance met."\n'
            "acceptance_open = [\n"
            '  "P7\'s live half was not exercised (owner ruling 2026-11-24)",\n'
            '  "the rollback exercise was not run",\n'
            '  "the budget refusal observed is the inference router\'s rather than a conveyor-side spend gate",\n'
            '  "no live benefit delta is claimed",\n'
            "]\n"
        )
        t12_review = closure_review_html(
            "<p>Four items are open and carried, not resolved. First, P7's live half was not "
            "exercised (owner ruling 2026-11-24). Second, the rollback exercise was not run. "
            "Third, the budget binding is open and the observed refusal is the inference "
            "router's 429 budget_exceeded, not a conveyor-side spend gate. Fourth, no live "
            "benefit delta is claimed.</p>"
        )
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(tmp, "T12", manifest=legacy_manifest, review_html=t12_review)
            row, unproven = probe(root, "T12")
            ct = load_claim_truth()
            manifest = __import__("tomllib").loads(legacy_manifest)
            open_items = ct.manifest_open_acceptance(manifest)
        self.assertEqual(unproven, 1, "T12 reproduced the false green: " + row["reason"])
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertTrue(open_items, "T12's manifest declares no open acceptance")
        self.assertTrue(
            any("P7" in item or "rollback" in item for item in open_items),
            open_items,
        )
        self.assertIn("P7", row["reason"])


# --------------------------------------------------------------------------- T0-CLAIM.2


class ClaimClosureTruth(unittest.TestCase):
    """T0-CLAIM.2 — row status alone does not prove closure."""

    def test_status_only_closed_pin_cannot_carry_a_closed_claim(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                manifest=manifest_text("FIXTURE", project_status="closed"),
                include_review=False,
                include_gate=False,
            )
            row, unproven = probe(root)
            receipt = run_verify_project(root)
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("closure review", row["reason"].lower())
        self.assertEqual(receipt["verdict"], "red")
        details = " ".join(str(c.get("detail")) for c in receipt["checks"])
        self.assertIn("closure review", details.lower())

    def test_missing_published_closure_review_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                manifest=manifest_text("FIXTURE", project_status="closed"),
                review_html=closure_review_html(),
                review_published=False,
            )
            row, unproven = probe(root)
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("closure review", row["reason"].lower())

    def test_same_approver_closure_gate_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                manifest=manifest_text("FIXTURE", project_status="closed"),
                review_html=closure_review_html(),
                gate_requested_by="same-person",
                gate_approver="same-person",
            )
            row, unproven = probe(root)
            receipt = run_verify_project(root)
            ct = load_claim_truth()
            gate = ct.closure_gate_result(
                "project-1",
                [
                    {
                        "id": "gate-1",
                        "project_id": "project-1",
                        "gate": "closure",
                        "status": "approved",
                        "requested_by": "same-person",
                        "created_at": "2026-12-01T00:00:00+00:00",
                    }
                ],
                [
                    {
                        "approval_id": "gate-1",
                        "decision": "approve",
                        "approver_id": "same-person",
                    }
                ],
            )
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("distinct", row["reason"].lower())
        self.assertEqual(receipt["verdict"], "red")
        self.assertFalse(gate.ok)
        self.assertIn("requester", gate.problem.lower())

    def test_none_review_and_distinct_gate_allows_proven(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                manifest=manifest_text("FIXTURE", project_status="closed"),
                review_html=closure_review_html("<p>None.</p>"),
                gate_requested_by="requester-1",
                gate_approver="approver-1",
            )
            row, unproven = probe(root)
            receipt = run_verify_project(root)
        self.assertEqual(unproven, 0, row["reason"])
        self.assertEqual(row["verdict"], "PROVEN")
        self.assertEqual(receipt["verdict"], "green", receipt.get("failures"))

    def test_closed_row_with_open_review_or_self_approval_is_refused_by_verify_project(self) -> None:
        cases = {
            "open-review": dict(review_html=closure_review_html("<ul><li>an open item</li></ul>")),
            "no-review": dict(include_review=False),
            "self-approved": dict(
                review_html=closure_review_html(),
                gate_requested_by="requester-1",
                gate_approver="requester-1",
            ),
        }
        for name, overrides in cases.items():
            with self.subTest(case=name), tempfile.TemporaryDirectory() as tmp:
                root = build_fixture(
                    tmp,
                    manifest=manifest_text("FIXTURE", project_status="closed"),
                    **overrides,
                )
                receipt = run_verify_project(root)
                self.assertEqual(receipt["verdict"], "red", f"{name} cleared verify-project")
                details = " ".join(
                    str(c.get("detail")) for c in receipt["checks"] if c.get("result") == "fail"
                ).lower()
                self.assertIn("closure", details)

    def test_t18_closed_row_with_proposed_measured_status_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                "T18",
                manifest=manifest_text(
                    "T18", project_status="closed", legacy_gate="clean fixture gate"
                ),
                review_html=closure_review_html("<p>None.</p>"),
                project_status="closed",
                measured_status="proposed",
            )
            row, unproven = probe(root, "T18")
            receipt = run_verify_project(root, "T18")
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("proposed", row["reason"])
        self.assertEqual(receipt["verdict"], "red")
        details = " ".join(str(c.get("detail")) for c in receipt["checks"])
        self.assertIn("proposed", details)

    def test_t18_seed_closed_with_proposed_is_refused_even_if_snapshot_active(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                "T18",
                manifest=manifest_text("T18"),
                review_html=closure_review_html("<p>None.</p>"),
                project_status="active",
                measured_status="proposed",
            )
            (root / "seed" / "programme.json").write_text(
                json.dumps(
                    {
                        "projects": [
                            {
                                "key": "T18",
                                "id": "project-1",
                                "status": "closed",
                                "meta": {"measured_status": "proposed"},
                            }
                        ]
                    }
                ),
                encoding="utf-8",
            )
            row, unproven = probe(root, "T18")
        self.assertEqual(unproven, 1)
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("proposed", row["reason"])

    def test_gemba_walk_fixture_false_green_before_refuse_after(self) -> None:
        gemba_review = closure_review_html(
            "<ul>"
            "<li><strong>Primacy is not claimed — it is the owner's decision (D-S4-3).</strong> "
            "Closed by the owner's recorded decision.</li>"
            "<li>GW-A8 and GW-A9 are unpublished. Closed by the live publish and a hash-equal "
            "read-back.</li>"
            "<li>#910 and #912 are open follow-ons. Closed by the owning wings' units.</li>"
            "</ul>",
            decision="pending — the closure requires a distinct seat (the requester cannot "
            "approve) and a published, hash-equal body. No approval is recorded here.",
            draft=True,
        )
        with tempfile.TemporaryDirectory() as tmp:
            root = build_fixture(
                tmp,
                "GEMBA-WALK",
                manifest=manifest_text("GEMBA-WALK", project_status="closed"),
                review_html=gemba_review,
                project_status="closed",
                measured_status="planned",
                gate_requested_by="requester-1",
                gate_approver="approver-1",
            )
            row, unproven = probe(root, "GEMBA-WALK")
            receipt = run_verify_project(root, "GEMBA-WALK")
        self.assertEqual(unproven, 1, "GEMBA-WALK reproduced the false green: " + row["reason"])
        self.assertEqual(row["verdict"], "UNPROVEN")
        reason = row["reason"].lower()
        self.assertTrue(
            "draft" in reason or "pending" in reason or "planned" in reason or "open item" in reason,
            row["reason"],
        )
        self.assertEqual(receipt["verdict"], "red")
        details = " ".join(str(c.get("detail")) for c in receipt["checks"]).lower()
        self.assertTrue(
            "draft" in details or "pending" in details or "planned" in details,
            details,
        )


# --------------------------------------------------------------------------- runner

SCENARIO_TESTS = {
    "T0-CLAIM.1": [
        "ClaimOpenAcceptance.test_structured_open_manifest_blocks_proven",
        "ClaimOpenAcceptance.test_legacy_gate_text_blocks_proven",
        "ClaimOpenAcceptance.test_closure_review_open_item_blocks_closed_claim",
        "ClaimOpenAcceptance.test_none_statements_are_no_open_items",
        "ClaimOpenAcceptance.test_t12_fixture_false_green_before_refuse_after",
    ],
    "T0-CLAIM.2": [
        "ClaimClosureTruth.test_status_only_closed_pin_cannot_carry_a_closed_claim",
        "ClaimClosureTruth.test_missing_published_closure_review_is_refused",
        "ClaimClosureTruth.test_same_approver_closure_gate_is_refused",
        "ClaimClosureTruth.test_none_review_and_distinct_gate_allows_proven",
        "ClaimClosureTruth.test_closed_row_with_open_review_or_self_approval_is_refused_by_verify_project",
        "ClaimClosureTruth.test_t18_closed_row_with_proposed_measured_status_is_refused",
        "ClaimClosureTruth.test_t18_seed_closed_with_proposed_is_refused_even_if_snapshot_active",
        "ClaimClosureTruth.test_gemba_walk_fixture_false_green_before_refuse_after",
    ],
}


def main() -> int:
    args = [arg for arg in sys.argv[1:] if not arg.startswith("-")]
    if args:
        scenario = args[0]
        if scenario not in SCENARIO_TESTS:
            print(
                f"unknown scenario {scenario!r}; known: {', '.join(SCENARIO_TESTS)}",
                file=sys.stderr,
            )
            return 2
        loader = unittest.TestLoader()
        suite = unittest.TestSuite()
        module = sys.modules[__name__]
        for name in SCENARIO_TESTS[scenario]:
            suite.addTest(loader.loadTestsFromName(name, module=module))
        result = unittest.TextTestRunner(verbosity=2).run(suite)
        return 0 if result.wasSuccessful() else 1
    result = unittest.main(argv=[sys.argv[0]], exit=False, verbosity=2).result
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    sys.exit(main())
