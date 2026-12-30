#!/usr/bin/env python3
"""Verify one programme project against its executable acceptance manifest.

The manifest is `acceptance/programme/<KEY>.toml`. Each `[[check]]` is either a named
snapshot check from the shared registry below or a shell `command`; the verifier runs it,
captures the exit and output, and writes `docs/evidence/rework/<KEY>.json` with the
snapshot's SHA. A project closes only on a green manifest (`--project <KEY>` exits 0).

Usage:
    python3 scripts/verify-project.py --self-test
    python3 scripts/verify-project.py --project P0
    python3 scripts/verify-project.py --all
    python3 scripts/verify-project.py --project P0 --snapshot /tmp/u5a-snapshot/data
    python3 scripts/verify-project.py --project P0 --kind all|snapshot|command

Manifest shape:

    [project]
    key = "P0"
    name = "..."
    gate = "the project's declared acceptance, in one sentence"
    gate_checks = ["P0-closure-outputs", "P0-charter"]   # ids that must run and pass

    [[check]]
    id = "P0-closure-outputs"
    check = "closure_outputs"          # a registry name, or omit and give `command`
    description = "..."
    severity = "P0"                   # P0 | P1 | P2
    kind = "snapshot"                 # snapshot | command
    # command = "..."                 # required when kind = "command"

A `[[allow]]` block is refused as a finding: no deferral, waiver or residual is a
disposition for programme work (docs/decisions/0012-no-deferrals.md). An active or
closed project's `gate` must be discharged by its `gate_checks`: each named id must
resolve to a check in this manifest, and that check must run and pass.

Behavioural acceptance (2026-12-25 remediation U3.1). A gate is discharged only by
behavioural evidence — a scenario run keyed by the spec's `@verify` id (`scenario_keys`),
a live-probe receipt for a live surface, CI evidence pinned to the merge/snapshot SHA, or a
content-bound test gate. File-shape / file-existence command checks are paperwork and are
refused as gate evidence (page existence proves a page, not a behaviour); a document-only
deliverable declares `evidence_class = "document"` explicitly and is exempt.

    [project]
    evidence_class = "behavioural"        # or "document" (explicit legacy allowance)
    gate_checks = ["X-scope", ...]

    [[scenario]]                          # the spec's @verify scenarios
    verify = "X.1"
    surface = "code"                      # code | live (live needs a probe receipt)
    # probe = "docs/evidence/rework/X/live-probe.json"

    [[scope]]                             # every baseline requirement/output/benefit
    kind = "requirement"                  # requirement | output | benefit
    id = "R1"                             # baseline id or code
    scenarios = ["X.1"]

    [[check]]
    id = "X-scope"
    check = "scope_coverage"              # also scenario_runs / live_probe

Receipts are tree-relative JSON recorded against the snapshot's data pin (`snapshot.git_sha`);
an older receipt is stale, not green. A scenario-run receipt also records the source tree
commit (`source_sha`) where the commands actually ran — the data pin is not a source tree:
  * `docs/evidence/rework/<KEY>/scenario-runs.json` (`scenario-runs/v1`) — `snapshot.git_sha`
    equals the installed design-pack data pin; `source_sha` is the 40-hex source commit whose
    tree was tested (provenance only — squash merges rewrite ancestry and may drop the branch
    commit, so ancestry is NOT required); `scenario_files` binds sha256 digests at HEAD of the
    scripts each `runs[].command` invokes, the acceptance manifest, the checker scripts its
    command checks reference and the files all these declare (`_bind_scripts`; the enforced content binding that survives squash and archive
    verification; every required entry must be present and match); `runs[]` carry `command`,
    `status` passing, `exit` 0 and non-empty `scenario_keys` naming the declared `@verify` ids;
  * `docs/evidence/rework/<KEY>/live-probe.json` (`live-probe/v1`) — `proven: true`, a
    non-null `read_back`, the live `surface` and its `scenario_keys`;
  * `docs/evidence/rework/<KEY>/ci-evidence.json` (`gate-evidence/v1`) — its `commit` /
    `head_sha` must equal the snapshot/merge SHA (or `--merge-sha` on the CLI).
A project acceptance receipt itself is fresh only when its `snapshot.git_sha` equals the
snapshot manifest's `git_sha` (also enforced by `check-tranche-exit.py`).

The shared registry is deliberately small: a check that needs the live engine is a
`command` clause (usually `programme-record.py --check`), so the static verdict is always
reproducible from the checked-in snapshot.
"""

from __future__ import annotations

import argparse
import copy
import hashlib
import importlib.util
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable, NoReturn

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from rework_register import RegisterError, build as build_rework_register  # noqa: E402


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", ROOT / "scripts" / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()

DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
MANIFEST_DIR = ROOT / "acceptance" / "programme"
DEFAULT_EVIDENCE = ROOT / "docs" / "evidence" / "rework"
PLACEHOLDER = re.compile(
    r"(?<![A-Za-z0-9])"
    r"(not measured|no instrument|unknown|tbd|to be determined|n/?a|placeholder|none)"
    r"(?![A-Za-z0-9])",
    re.IGNORECASE,
)
SEVERITY = ("P0", "P1", "P2")
OPEN_PROJECT_STATES = ("active", "closed")
UNRESOLVED_PACKAGE_STATES = ("open", "suppressed")

# ── behavioural acceptance (2026-12-25 remediation U3.1) ──────────────────────────────
# A project gate is discharged only by behavioural evidence: a scenario run keyed by the
# spec's `@verify` id (`scenario_keys`), a live-probe receipt for a live surface, CI evidence
# pinned to the merge/snapshot SHA, or a content-bound test gate. File-shape and
# file-existence checks are paperwork: page existence proves a page, not a behaviour.
SCENARIO_RUNS_SCHEMA = "scenario-runs/v1"
GIT_SHA_RE = re.compile(r"^[0-9a-f]{40}$")
LIVE_PROBE_SCHEMA = "live-probe/v1"
PASSING_RUN_STATUSES = frozenset(
    {"passed", "pass", "success", "succeeded", "ok", "green", "exit 0"}
)
BEHAVIOURAL_SNAPSHOT_CHECKS = frozenset({"scope_coverage", "scenario_runs", "live_probe"})
# Page-existence / artefact-existence checks prove a document, not a behaviour: they are
# allowed as governance checks but never as the behavioural evidence of a gate.
DOCUMENT_SNAPSHOT_CHECKS = frozenset(
    {"published_proof", "closure_outputs", "artefact_standard"}
)
# The explicit legacy allowance for a non-behavioural deliverable (a document, a governance
# artefact): such a manifest declares exactly `evidence_class = "document"` and may carry
# document checks; every other manifest is judged at the behavioural standard. `legacy` and
# `governance` are NOT aliases — any value outside {"document", "behavioural"} is a manifest
# finding.
DOCUMENT_EVIDENCE_CLASSES = frozenset({"document"})
VALID_EVIDENCE_CLASSES = frozenset({"document", "behavioural"})
# One explicit, tested exception from the scope_coverage mandate: the 2026-12-25 audit's one
# FULLY DONE reference was measured before U3.1 and predates the [[scope]]/[[scenario]] tables
# and the scenario-runs receipt. Its approved scope baseline exists and its gate is bound by
# T15-tool-gate to 20 @verify-tagged tests, so it stays the green reference under the strict
# behavioural rules; no other key qualifies.
SCOPE_COVERAGE_EXCEPTIONS = {
    "T15": (
        "the 2026-12-25 audit's FULLY DONE reference: its approved scope baseline exists and "
        "its gate is content-bound to 20 @verify-tagged tests by T15-tool-gate; it predates "
        "the [[scope]]/[[scenario]] tables and the scenario-runs receipt"
    )
}
VERIFY_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._:/-]*$")
_TEST_RUNNER_RE = re.compile(
    r"\bcargo\s+(?:nextest|test)\b|\bpytest\b|\bplaywright\b|\bnode\s+--test\b|"
    r"\bnpm\s+test\b|\bbun\s+test\b|\bvitest\b",
    re.IGNORECASE,
)
_FILE_SHAPE_RE = re.compile(
    r"\.is_file\(\)|\.exists\(\)|\bread_text\(|\bopen\(|\btest\s+-[efd]\b|"
    r"\bwc\s+-l\b|\bgrep\b|\brg\b|os\.path\.exists|"
    r"len\(\[line for line in|lines\)\s*>=|\blen\(t\.splitlines\(\)\)",
    re.IGNORECASE,
)


def fail(message: str, code: int = 2) -> NoReturn:
    print(f"verify-project: {message}", file=sys.stderr)
    raise SystemExit(code)


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        fail(f"{path} is missing")
    except json.JSONDecodeError as error:
        fail(f"{path} is not JSON: {error}")


def read_outputs(path: Path) -> dict[str, Any]:
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        fail(f"{path} is missing (the snapshot's output index)")
    start = text.find("{")
    end = text.rfind("}")
    if start < 0 or end < start:
        fail(f"{path} carries no JSON object")
    try:
        value = json.loads(text[start : end + 1])
    except json.JSONDecodeError as error:
        fail(f"{path} is not JSON: {error}")
    if not isinstance(value, dict) or not isinstance(value.get("outputs"), list):
        fail(f"{path} does not carry an `outputs` array")
    return value


class Snapshot:
    """The read-only public record the verifier reads."""

    def __init__(self, path: Path) -> None:
        self.path = path
        self.programme = read_json(path / "programme.json")
        self.architecture = read_json(path / "architecture.json")
        self.work = read_json(path / "work.json")
        self.msp = read_json(path / "msp.json")
        self.artefacts = read_json(path / "artefacts.json")
        self.manifest = read_json(path / "manifest.json")
        self.outputs = read_outputs(path.parent / "docs" / "outputs.js").get("outputs", [])
        self.projects = {
            str(row.get("key")): row for row in self.programme.get("projects", [])
        }

    def project(self, key: str) -> dict[str, Any]:
        row = self.projects.get(key)
        if row is None:
            fail(f"the snapshot has no project {key!r}")
        return row

    def contracts(self, project_id: str) -> list[dict[str, Any]]:
        return [
            row
            for row in self.architecture.get("contracts", [])
            if row.get("project_id") == project_id
        ]

    def reviews(self, project_id: str) -> list[dict[str, Any]]:
        contracts = {row.get("id") for row in self.contracts(project_id)}
        return [
            row
            for row in self.architecture.get("compliance_reviews", [])
            if row.get("contract_id") in contracts or row.get("project_id") == project_id
        ]

    def approvals(self, project_id: str, gate: str | None = None) -> list[dict[str, Any]]:
        return [
            row
            for row in self.work.get("approvals", [])
            if row.get("project_id") == project_id and (gate is None or row.get("gate") == gate)
        ]

    def decisions(self, approval_id: str) -> list[dict[str, Any]]:
        return [
            row
            for row in self.work.get("approval_decisions", [])
            if row.get("approval_id") == approval_id
        ]

    def approval_by_id(self, approval_id: str) -> dict[str, Any] | None:
        for row in self.work.get("approvals", []):
            if row.get("id") == approval_id:
                return row
        return None

    def waivers(self, project_id: str) -> list[dict[str, Any]]:
        review_ids = {row.get("id") for row in self.reviews(project_id)}
        return [
            row
            for row in self.architecture.get("waivers", [])
            if row.get("review_id") in review_ids
        ]

    def published(self, project_id: str, category: str) -> bool:
        return any(
            row.get("project_id") == project_id
            and row.get("category") == category
            and row.get("published_at")
            for row in self.outputs
        )

    def published_id(self, document_id: str) -> bool:
        return any(
            row.get("id") == document_id and row.get("published_at") for row in self.outputs
        )


# ── the shared check registry ────────────────────────────────────────────────────────


_CLAIM_TRUTH_MODULE = None


def load_claim_truth():
    """The shared pure claim-truth rules (also used by `scripts/verify-claims.py`)."""
    global _CLAIM_TRUTH_MODULE
    if _CLAIM_TRUTH_MODULE is None:
        import importlib.util

        path = ROOT / "scripts" / "ci" / "claim_truth.py"
        spec = importlib.util.spec_from_file_location("claim_truth_verify_project", path)
        if spec is None or spec.loader is None:  # pragma: no cover - defensive
            fail(f"cannot import {path}")
        module = importlib.util.module_from_spec(spec)
        # Register before exec: Python 3.14 dataclasses/typing resolve cls.__module__ via
        # sys.modules during class creation; an unregistered module raises AttributeError.
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        _CLAIM_TRUTH_MODULE = module
    return _CLAIM_TRUTH_MODULE


def closure_reviews_for_snapshot(
    snapshot: Snapshot, key: str, row: dict[str, Any]
) -> list[dict[str, Any]]:
    """The project's closure-review records from the snapshot's output index."""
    claim_truth = load_claim_truth()
    snapshot_path = getattr(snapshot, "path", None)
    base = Path(snapshot_path).parent if snapshot_path is not None else None

    def load_page(path: str) -> str | None:
        if not path or base is None:
            return None
        candidate = Path(path)
        for option in (base / candidate, base / "docs" / candidate.name):
            if option.is_file():
                try:
                    return option.read_text(encoding="utf-8")
                except OSError:
                    return None
        return None

    return claim_truth.collect_closure_reviews(
        getattr(snapshot, "outputs", None) or [], key, row.get("id"), load_page
    )


def closure_truth_problems(
    snapshot: Snapshot, key: str, row: dict[str, Any]
) -> list[str]:
    """Why a closed project row lacks truthful closure evidence (row, review, closure gate)."""
    claim_truth = load_claim_truth()
    work = getattr(snapshot, "work", None) or {}
    return claim_truth.closure_truth_problems(
        project_row=row,
        closure_reviews=closure_reviews_for_snapshot(snapshot, key, row),
        approvals=work.get("approvals") or [],
        decisions=work.get("approval_decisions") or [],
        project_id=str(row.get("id")) if row.get("id") else None,
    )


def check_project(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """The project's live status agrees with its manifest status pin.

    Any contradiction between the manifest pin and the measured row — a stale `active` pin
    against a `closed` row, a `closed` pin against an `active` row, or any other mismatch —
    fails unless an active, evidenced `architecture_waiver` attached to the project's
    architecture review records the deviation.

    A `status = "closed"` pin (or a closed row with no pin) proves the row status only; it
    cannot by itself carry a closed claim. The closure review must list no open items and the
    closure gate must be decided by a distinct approver (`scripts/ci/claim_truth.py`).
    """
    row = snapshot.project(key)
    actual = row.get("status")
    expected = params.get("status")
    if expected and actual != expected:
        waiver = _active_pin_waiver(snapshot, str(row.get("id") or ""))
        if waiver is not None:
            return True, (
                f"project {key} is {actual!r}, the manifest pins {expected!r}; deviation "
                f"waived by architecture_waiver {waiver.get('id')}"
            )
        return False, (
            f"status is {actual!r}, expected {expected!r}; the manifest pin contradicts the "
            f"measured row and no active evidenced architecture_waiver records the deviation "
            f"for project {key}"
        )
    claim_closed = expected == "closed" or (not expected and actual == "closed")
    if claim_closed:
        problems = closure_truth_problems(snapshot, key, row)
        if problems:
            return False, "; ".join(problems)
    return True, f"project {key} is {actual}"


def check_closure_outputs(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    categories = row.get("meta", {}).get("closure_outputs") or []
    if not categories:
        if params.get("allow_empty"):
            return True, "no closure outputs declared (allowed for this row)"
        return False, "the project declares no closure_outputs"
    missing = [name for name in categories if not snapshot.published(row["id"], name)]
    if missing:
        return False, "declared closure outputs are not published: " + ", ".join(missing)
    return True, f"{len(categories)} closure outputs published"


def check_project_baseline(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    baselines = [
        baseline
        for baseline in snapshot.msp.get("project_baselines", [])
        if baseline.get("project_id") == row["id"]
    ]
    if not baselines:
        return False, "no project baseline"
    approved = [baseline for baseline in baselines if baseline.get("approved_by")]
    if not params.get("require_approved", False):
        return True, f"{len(baselines)} project baseline(s); {len(approved)} approved"
    for baseline in approved:
        taken_by = baseline.get("taken_by")
        if taken_by and baseline.get("approved_by") == taken_by:
            continue
        if not (baseline.get("snapshot") or {}).get("frozen"):
            continue
        return True, (
            f"baseline {baseline.get('id')} approved by {baseline.get('approved_by')}, "
            f"taken by {taken_by or 'no recorded taker'}, snapshot frozen"
        )
    return False, (
        "no approved baseline is a frozen snapshot approved by someone other than its taker"
    )


def _latest_scope_baseline(
    snapshot: Snapshot, key: str, project_id: Any
) -> tuple[dict[str, Any] | None, str]:
    """The project's latest approved scope baseline, or why it cannot be judged.

    The order is the engine's (`store::spine::latest_approved_baseline_tx`: `taken_at`, then
    id). An unusable latest baseline is refused; an older one is never used instead of it.
    """
    approved = [
        baseline
        for baseline in snapshot.msp["project_baselines"]
        if isinstance(baseline, dict)
        and baseline.get("project_id") == project_id
        and baseline.get("kind") == "scope"
        and baseline.get("approved_by")
    ]
    if not approved:
        return None, f"project {key} has no approved scope baseline"
    for baseline in approved:
        if not baseline.get("id") or _timestamp(baseline.get("taken_at")) == _timestamp(None):
            return None, (
                f"approved scope baseline {baseline.get('id')} carries no id or no readable "
                "`taken_at`, so the latest one cannot be determined"
            )
    latest = max(
        approved, key=lambda row: (_timestamp(row.get("taken_at")), str(row.get("id")))
    )
    if latest.get("taken_by") and latest.get("taken_by") == latest.get("approved_by"):
        return None, f"scope baseline {latest['id']} was approved by its own taker"
    document = latest.get("snapshot")
    if not isinstance(document, dict) or document.get("frozen") is not True:
        return None, f"scope baseline {latest['id']} is not a frozen snapshot"
    if not isinstance(document.get("wbs"), list):
        return None, f"scope baseline {latest['id']} carries no `wbs` list"
    return latest, ""


def check_scope_covers_open_packages(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """The latest approved scope baseline lists every open or accepted work package.

    `project_baseline` passes any frozen approved baseline and never reads its WBS list: T0's
    baseline 01a1ff47-5043 listed none of its four packages and still passed. An approved
    change does not cover a package by itself; the approved baseline taken after it does.
    Missing or unreadable data fails.
    """
    project_id = snapshot.project(key).get("id")
    if not project_id:
        return False, f"project {key} carries no id"
    for field in ("wbs_nodes", "project_baselines"):
        if not isinstance(snapshot.msp.get(field), list):
            return False, f"the record carries no `{field}` list, so scope cannot be measured"
    packages = [
        node
        for node in snapshot.msp["wbs_nodes"]
        if isinstance(node, dict)
        and node.get("project_id") == project_id
        and node.get("kind") == "work_package"
        and node.get("status") != "cancelled"
    ]
    if not packages:
        return False, (
            f"the record carries no open or accepted work package for project {key}; "
            "nothing was measured"
        )
    if any(not node.get("id") for node in packages):
        return False, f"a work package of project {key} carries no id"
    baseline, problem = _latest_scope_baseline(snapshot, key, project_id)
    if baseline is None:
        return False, problem
    listed = {
        str(node.get("id"))
        for node in baseline["snapshot"]["wbs"]
        if isinstance(node, dict) and node.get("id")
    }
    uncovered = [
        f"{node['id']} ({node.get('title') or 'untitled'}, {node.get('status')})"
        for node in packages
        if str(node["id"]) not in listed
    ]
    if uncovered:
        return False, (
            f"{len(uncovered)} of {len(packages)} work package(s) are not in the latest approved "
            f"scope baseline {baseline['id']}: " + "; ".join(uncovered)
        )
    return True, (
        f"scope baseline {baseline['id']} lists all {len(packages)} open or accepted "
        "work package(s)"
    )


def check_contract(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    # A project carries a Statement of Architecture Work and a delivery contract, both live and
    # both approved; the check is the DELIVERY contract, so selecting the first live row let the
    # SoAW pass as the contract (measured on T14, 2026-11-28: 01a2239b-652b is the SoAW, the
    # contract is 01a2239f-6915). The kind is explicit and may be overridden per manifest.
    kind = str(params.get("kind") or "delivery_contract")
    live = [
        c for c in snapshot.contracts(row["id"])
        if c.get("status") == "live" and str(c.get("kind") or "") == kind
    ]
    if not live:
        if params.get("required", True):
            return False, f"no live board-approved {kind.replace('_', ' ')}"
        return True, f"no {kind.replace('_', ' ')} required for this row"
    for contract in live:
        approval_id = contract.get("approval_id")
        requester = contract.get("requested_by")
        approver = contract.get("approved_by")
        if approval_id:
            approval = snapshot.approval_by_id(str(approval_id))
            if approval is None or approval.get("status") != "approved":
                continue
            # `architecture.contracts_approve` accepts only an approved `architecture_board`
            # decision ABOUT THIS CONTRACT (meta subject_kind/subject_id). The check mirrors the
            # action, so a pasted id or another contract's decision cannot pass.
            meta = approval.get("meta") or {}
            if approval.get("gate") != "architecture_board":
                continue
            if meta.get("subject_kind") != "contract":
                continue
            if str(meta.get("subject_id")) != str(contract.get("id")):
                continue
            # `decide_board_tx` writes the board decision as an APPROVED approval row with no
            # separate decision row (its `requested_by` is the deciding actor). The action's
            # distinctness rule is therefore the contract's requester vs the actor who approved
            # the contract, not an approval_decision — requiring one would fail every lawful
            # board decision.
            if requester and approver and requester != approver:
                return True, (
                    f"contract {contract.get('id')} approved by board decision {approval_id} "
                    f"about this contract; approver {approver} distinct from requester {requester}"
                )
            continue
        # Mirrors the action's other lawful path: a contract with a recorded requester and a kind
        # other than `delivery_contract` may be approved directly by a distinct actor.
        if (
            contract.get("kind") != "delivery_contract"
            and requester
            and approver
            and requester != approver
        ):
            return True, (
                f"contract {contract.get('id')} approved by {approver}, "
                f"requested by {requester} (a distinct actor)"
            )
    return False, (
        "the live contract has no approved board decision about this contract and no distinct "
        "requester/approver pair"
    )


def _timestamp(value: Any) -> datetime:
    """Parse an ISO-8601 column for ordering; an unparseable value sorts first."""
    try:
        parsed = datetime.fromisoformat(str(value).replace("Z", "+00:00"))
    except (TypeError, ValueError):
        return datetime.min.replace(tzinfo=timezone.utc)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed


def _active_waiver(snapshot: Snapshot, project_id: str) -> dict[str, Any] | None:
    """The active TOGAF architecture waiver on a compliance review, if one exists.

    Only an `architecture_waiver` may suppress a non-conformant architecture review. A
    programme waiver (any other kind) never suppresses a programme finding (ADR 0012).
    """
    now = datetime.now(timezone.utc)
    for waiver in snapshot.waivers(project_id):
        if waiver.get("status") != "active":
            continue
        kind = str(
            waiver.get("kind") or waiver.get("waiver_type") or "architecture_waiver"
        )
        if kind != "architecture_waiver" or not waiver.get("review_id"):
            continue
        if _timestamp(waiver.get("reassessment_at")) <= now:
            continue
        return waiver
    return None


def _active_pin_waiver(
    snapshot: Snapshot, project_id: str
) -> dict[str, Any] | None:
    """An active, evidenced architecture_waiver on the project's compliance review, if any.

    A status-pin contradiction is only suppressed by an `architecture_waiver` that is active
    and carries its evidence: a named owner and reason, and a reassessment date in the future.
    A programme or other-kind waiver never suppresses it; an expired waiver, or one whose
    status is no longer active, does not either (ADR 0012).
    """
    now = datetime.now(timezone.utc)
    # A minimal snapshot fixture (a test double with only `project()`) carries no waivers:
    # the contradiction stays unwaived rather than failing with an AttributeError.
    waivers = getattr(snapshot, "waivers", None)
    if waivers is None:
        return None
    for waiver in waivers(project_id):
        if waiver.get("status") != "active":
            continue
        kind = str(
            waiver.get("kind") or waiver.get("waiver_type") or "architecture_waiver"
        )
        if kind != "architecture_waiver" or not waiver.get("review_id"):
            continue
        if not str(waiver.get("owner_user_id") or "").strip():
            continue
        if not str(waiver.get("reason") or "").strip():
            continue
        if _timestamp(waiver.get("reassessment_at")) <= now:
            continue
        return waiver
    return None


def check_review(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    live = {
        contract.get("id")
        for contract in snapshot.contracts(row["id"])
        if contract.get("status") == "live"
    }
    reviews = [
        review
        for review in snapshot.architecture.get("compliance_reviews", [])
        if review.get("contract_id") in live
    ]
    if not reviews:
        if params.get("required", True):
            return False, "no Phase-G compliance review for the project's live contract"
        return True, "no compliance review required for this row"
    waiver = _active_waiver(snapshot, row["id"])
    for review in reviews:
        evidence = review.get("evidence") or {}
        reference = evidence.get("delegation_ref")
        if not reference or not snapshot.published_id(str(reference)):
            continue
        level = review.get("level")
        if level in ("non_conformant", "irrelevant") and waiver is None:
            continue
        return True, (
            f"review {review.get('id')} ({level}) of the live contract cites "
            f"the published delegation {reference}"
        )
    return False, (
        "the live contract's review's delegation_ref is missing or unpublished, "
        "or its level is non-conformant/irrelevant without an active waiver"
    )


def check_closure_gate(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    work = getattr(snapshot, "work", None) or {}
    result = load_claim_truth().closure_gate_result(
        str(row.get("id") or ""),
        work.get("approvals") or [],
        work.get("approval_decisions") or [],
    )
    if not result.ok:
        return False, result.problem or "no approved closure gate for the project"
    return True, result.detail


def check_waivers(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    reviews = {r.get("id"): r for r in snapshot.reviews(row["id"])}
    now = datetime.now(timezone.utc)
    active = []
    for waiver in snapshot.waivers(row["id"]):
        if waiver.get("status") != "active":
            continue
        active.append(waiver)
        reassessment = waiver.get("reassessment_at")
        try:
            expires = datetime.fromisoformat(str(reassessment).replace("Z", "+00:00"))
        except (TypeError, ValueError):
            return False, f"waiver {waiver.get('id')} has no valid reassessment date"
        if expires <= now:
            return False, f"waiver {waiver.get('id')} is expired"
        review = reviews.get(waiver.get("review_id"))
        if review and waiver.get("owner_user_id") == review.get("reviewed_by"):
            return False, f"waiver {waiver.get('id')} is owned by its reviewer"
    return True, f"{len(active)} active waiver(s), all dated and distinct from the reviewer"


def check_benefit_baseline(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    profiles = snapshot.msp.get("benefit_profiles", [])
    if not profiles:
        return False, "the programme has no benefit profiles"
    for profile in profiles:
        baseline = profile.get("baseline")
        # A baseline is a measurement, not a sentence: a string carries no value, unit,
        # date, method or evidence, so it cannot prove the benefit was measured — whether
        # or not it happens to read like a placeholder.
        if not isinstance(baseline, dict):
            return False, (
                f"benefit {profile.get('id')} baseline is not a structured measurement: "
                f"{baseline!r}"
            )
        missing = [
            field
            for field in ("value", "unit", "measured_at", "method", "evidence")
            if baseline.get(field) is None
            or (isinstance(baseline.get(field), str) and not baseline.get(field).strip())
        ]
        if missing:
            return False, f"benefit {profile.get('id')} baseline is missing {', '.join(missing)}"
    return True, f"{len(profiles)} benefit baselines are measured"



def _utc_timestamp(value: Any) -> datetime | None:
    """Parse an ISO-8601 date or timestamp into an aware UTC datetime, or None."""
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        parsed = datetime.fromisoformat(value.strip().replace("Z", "+00:00"))
    except ValueError:
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed.astimezone(timezone.utc)


def _maintained_benefit_declared(evidence: Any, post_value: Any) -> bool:
    """D9 (owner ruling 2026-12-29): a documented maintained-benefit declaration.

    The declaration is the evidence object:
      {"maintained": true,
       "rule": "<text naming the maintained-benefit rule>",
       "reading": <value, or {"value": <value>}> equal to post_value,
       "source": "<non-empty text>" | [<non-empty source refs>]}

    A bare `post_value == baseline_value` is never accepted; the declaration must say the
    value is held under the D9 maintained-benefit rule and carry the reading that proves it.
    """
    if not isinstance(evidence, dict):
        return False
    if evidence.get("maintained") is not True:
        return False
    rule = evidence.get("rule")
    if not isinstance(rule, str) or "maintained" not in rule.lower():
        return False
    source = evidence.get("source")
    if isinstance(source, str):
        if not source.strip():
            return False
    elif isinstance(source, (list, dict)):
        if not source:
            return False
    else:
        return False
    reading = evidence.get("reading")
    if isinstance(reading, dict):
        reading = reading.get("value")
    if isinstance(reading, bool) or not isinstance(reading, (int, float)):
        return False
    if isinstance(post_value, bool) or not isinstance(post_value, (int, float)):
        return reading == post_value
    return float(reading) == float(post_value)


def _maintained_benefit_proof(
    transition: dict[str, Any],
    measurements: list[Any],
    benefit_id: str,
    post_value: Any,
) -> bool:
    """D9: a fresh post-transition reading and a documented maintained-benefit declaration.

    Fresh means `benefit_transition.post_measured_at` is dated strictly after `enacted_at` and
    the transition carries non-empty evidence. The declaration may sit on the transition's
    evidence or on the evidence of a `post` measurement for this benefit dated after the
    enactment whose actual value is `post_value`.
    """
    enacted_at = _utc_timestamp(transition.get("enacted_at"))
    post_measured_at = _utc_timestamp(transition.get("post_measured_at"))
    if enacted_at is None or post_measured_at is None or post_measured_at <= enacted_at:
        return False
    if transition.get("evidence") in (None, "", [], {}):
        return False
    if _maintained_benefit_declared(transition.get("evidence"), post_value):
        return True
    for measurement in measurements:
        if not isinstance(measurement, dict):
            continue
        if str(measurement.get("benefit_id") or "") != benefit_id:
            continue
        if str(measurement.get("kind") or "") != "post":
            continue
        measured_at = _utc_timestamp(measurement.get("measured_at"))
        if measured_at is None or measured_at <= enacted_at:
            continue
        if measurement.get("actual_value") != post_value:
            continue
        if _maintained_benefit_declared(measurement.get("evidence"), post_value):
            return True
    return False


def check_benefit_measurement(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """G9: the project's own benefit is measured through a recorded transition (#4290).

    `check_benefit_baseline` validates every benefit profile globally; this per-project gate
    filters `benefit_profiles` to the project's row id and requires a structured baseline and a
    recorded `benefit_transitions` row with a measured baseline, enactment, a post-transition
    measurement carrying evidence, and a post value distinct from the baseline value.

    D9 maintained-benefit rule (owner ruling 2026-12-29): a benefit whose fresh BCM reading
    still equals the baseline is accepted only when the recorded transition carries a fresh
    post-transition measurement (`post_measured_at` strictly after `enacted_at`, evidence
    non-empty) AND a documented maintained-benefit declaration on the transition's evidence or
    on a fresh `post` measurement's evidence: `{"maintained": true, "rule": "<names the
    maintained-benefit rule>", "reading": <value or {"value": ...}> == post_value, "source":
    <non-empty>}` (see `_maintained_benefit_declared`). A `post_value` that merely equals the
    baseline without that evidence is still refused.
    """
    row = snapshot.project(key)
    project_id = str(row.get("id") or "")
    profiles = [
        profile
        for profile in snapshot.msp.get("benefit_profiles", [])
        if isinstance(profile, dict) and str(profile.get("project_id") or "") == project_id
    ]
    if not profiles:
        return False, (
            f"project {key} ({project_id or 'no id'}) has no benefit profile bound to it; "
            "G9 cannot measure the project's benefit"
        )
    transitions = [
        transition
        for transition in snapshot.msp.get("benefit_transitions", [])
        if isinstance(transition, dict)
    ]
    raw_measurements = snapshot.msp.get("benefit_measurements", [])
    measurements = raw_measurements if isinstance(raw_measurements, list) else []
    measured: list[str] = []
    for profile in profiles:
        benefit_id = str(profile.get("id") or "")
        baseline = profile.get("baseline")
        if not isinstance(baseline, dict):
            return False, (
                f"benefit {benefit_id} baseline is not a structured measurement: {baseline!r}"
            )
        missing = [
            field
            for field in ("value", "unit", "measured_at", "method", "evidence")
            if baseline.get(field) is None
            or (isinstance(baseline.get(field), str) and not baseline.get(field).strip())
        ]
        if missing:
            return False, f"benefit {benefit_id} baseline is missing {', '.join(missing)}"
        rows = [
            transition
            for transition in transitions
            if str(transition.get("benefit_id") or "") == benefit_id
        ]
        if not rows:
            return False, (
                f"benefit {benefit_id} has no recorded benefit_transitions row; the project's "
                "benefit has no measured transition"
            )
        recorded = [
            transition
            for transition in rows
            if transition.get("baseline_measured_at")
            and transition.get("enacted_at")
            and transition.get("post_measured_at")
            and transition.get("post_value") is not None
            and transition.get("evidence") not in (None, "", [], {})
        ]
        if not recorded:
            return False, (
                f"benefit {benefit_id} has no transition carrying baseline_measured_at, "
                "enacted_at, post_measured_at, post_value and evidence"
            )
        baseline_value = baseline.get("value")
        transition = recorded[-1]
        post_value = transition.get("post_value")
        if post_value == baseline_value:
            if not _maintained_benefit_proof(
                transition, measurements, benefit_id, post_value
            ):
                return False, (
                    f"benefit {benefit_id} post_value {post_value!r} re-claims the baseline "
                    "value; no post-transition measurement is recorded"
                )
            measured.append(
                f"{benefit_id} {baseline_value!r} held at {post_value!r} "
                f"(D9 maintained benefit; fresh post reading {transition.get('post_measured_at')})"
            )
            continue
        measured.append(f"{benefit_id} {baseline_value!r} -> {post_value!r}")
    return True, (
        f"{len(profiles)} benefit profile(s) for {key} measured through a recorded transition: "
        + "; ".join(measured)
    )


# ── SAFe §8.2 — the cadence, the plan, the demo and the retro ─────────────────────────


def _tranche_period(snapshot: Snapshot, key: str) -> tuple[dict[str, Any], int | None]:
    """The project's snapshot row and its tranche number, or None when the row names no tranche.

    A project registered on the A3 plan but not yet recorded in a tranche on the live row (the
    A4 recording gap) has no tranche in the snapshot. The cadence checks then fail with a named
    reason instead of aborting the whole receipt: the receipt is the evidence, and a gap is
    recorded, never hidden.
    """
    row = snapshot.project(key)
    tranche = (row.get("meta") or {}).get("tranche")
    if tranche is None:
        return row, None
    return row, int(tranche)


def _no_tranche(key: str) -> tuple[bool, str]:
    return False, f"{key}: the project names no tranche; the SAFe cadence cannot be resolved"


def _tranche_row(snapshot: Snapshot, number: int) -> dict[str, Any] | None:
    for tranche in snapshot.msp.get("tranches", []):
        if tranche.get("number") == number:
            return tranche
    return None


def _cadences(
    snapshot: Snapshot, row: dict[str, Any], tranche_number: int, kind: str
) -> list[dict[str, Any]]:
    """The cadence rows for this tranche, linked by the row's meta or its period.

    The product's own link is the cadence row's `meta` (`tranche_id`/`tranche_number`); a
    period of `tranche-<n>` or `<n>` is accepted too, because `period` is free text and the
    retrospective batch writes it that way.
    """
    tranche = _tranche_row(snapshot, tranche_number) or {}
    tranche_id = tranche.get("id")
    accepted_periods = {f"tranche-{tranche_number}", str(tranche_number)}
    found = []
    for cadence in snapshot.msp.get("cadences", []):
        if cadence.get("programme_id") != row.get("programme_id"):
            continue
        if cadence.get("kind") != kind:
            continue
        meta = cadence.get("meta") if isinstance(cadence.get("meta"), dict) else {}
        linked = (
            (tranche_id is not None and cadence.get("tranche_id") == tranche_id)
            or (tranche_id is not None and meta.get("tranche_id") == tranche_id)
            or cadence.get("tranche_number") == tranche_number
            or meta.get("tranche_number") == tranche_number
            or cadence.get("period") in accepted_periods
            or meta.get("period") in accepted_periods
        )
        if linked:
            found.append(cadence)
    return found


def _wbs_nodes(snapshot: Snapshot, row: dict[str, Any]) -> list[dict[str, Any]]:
    return [
        node
        for node in snapshot.msp.get("wbs_nodes", [])
        if node.get("project_id") == row.get("id")
    ]


def check_pi_cadence(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row, tranche = _tranche_period(snapshot, key)
    if tranche is None:
        return _no_tranche(key)
    period = f"tranche-{tranche}"
    pi = _cadences(snapshot, row, tranche, "pi")
    refinement = _cadences(snapshot, row, tranche, "refinement")
    if not pi:
        return False, f"no PI cadence row for {period}"
    if not refinement:
        return False, f"no backlog-refinement cadence row for {period}"
    return True, f"PI cadence {pi[0].get('id')} and refinement {refinement[0].get('id')} for {period}"


WSJF_INPUTS = ("business_value", "time_criticality", "risk_reduction", "job_size")


def _wsjf_integer(value: Any) -> int | None:
    """The value when it is a JSON integer, else None (a bool or float is not an input)."""
    if isinstance(value, bool) or not isinstance(value, int):
        return None
    return value


def check_wsjf(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    nodes = _wbs_nodes(snapshot, row)
    if not nodes:
        return False, "no WBS deliverable carries the plan"
    bad = []
    for node in nodes:
        values = {field: _wsjf_integer(node.get(field)) for field in WSJF_INPUTS}
        absent = [field for field in WSJF_INPUTS if values[field] is None]
        if absent:
            bad.extend(f"{node.get('id')}: {field}" for field in absent)
            continue
        if values["job_size"] < 1:
            bad.append(f"{node.get('id')}: job_size")
            continue
        if all(
            values[field] == 0
            for field in ("business_value", "time_criticality", "risk_reduction")
        ):
            bad.append(f"{node.get('id')}: every value input is zero")
    if bad:
        return False, "WBS nodes without WSJF inputs: " + ", ".join(bad)
    return True, f"{len(nodes)} WBS node(s) carry the four WSJF inputs"


def _evidence_text(evidence: Any) -> str:
    """The credit's evidence as text, for the placeholder guard.

    The store copies the WBS node's evidence array onto the credit, but a snapshot may carry a
    single string; both shapes (and a stray object) are read so a placeholder cannot hide.
    """
    if isinstance(evidence, dict):
        return " ".join(str(value) for value in evidence.values())
    if isinstance(evidence, (list, tuple)):
        return " ".join(_evidence_text(item) for item in evidence)
    return str(evidence)


def check_demo_credits(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row = snapshot.project(key)
    # #2411: only a `deliverable` can be credited — `credit_demo_tx` selects
    # `kind = 'deliverable'`, and the conformance audit's own demo rule filters the same way.
    # Counting an accepted `work_package` here demanded a credit no legal action could write.
    accepted = [
        node
        for node in _wbs_nodes(snapshot, row)
        if node.get("kind") == "deliverable" and node.get("status") == "accepted"
    ]
    if not accepted:
        return False, "no accepted deliverable to demo"
    credits = {
        credit.get("deliverable_id"): credit
        for credit in snapshot.msp.get("demo_credits", [])
    }
    problems = []
    for node in accepted:
        evidence = (credits.get(node.get("id")) or {}).get("evidence")
        if not evidence:
            problems.append(f"{node.get('id')}: no evidence")
            continue
        text = _evidence_text(evidence)
        if PLACEHOLDER.search(text):
            problems.append(f"{node.get('id')}: placeholder evidence {text!r}")
    if problems:
        return False, (
            f"{len(problems)} accepted deliverable(s) have no demo credit with real evidence: "
            + ", ".join(problems)
        )
    return True, f"{len(accepted)} accepted deliverable(s), each with a demo credit"


def check_lessons(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    row, tranche = _tranche_period(snapshot, key)
    if tranche is None:
        return _no_tranche(key)
    period = f"tranche-{tranche}"
    retros = _cadences(snapshot, row, tranche, "retro")
    if not retros:
        return False, f"no retro cadence row for {period}"
    retro_ids = {retro.get("id") for retro in retros}
    lessons = [
        lesson
        for lesson in snapshot.msp.get("lessons", [])
        if lesson.get("cadence_id") in retro_ids
    ]
    if not lessons:
        return False, f"the {period} retro produced no lesson"
    for lesson in lessons:
        statement = str(lesson.get("statement") or "").strip()
        evidence = lesson.get("evidence")
        if statement and isinstance(evidence, list) and evidence:
            return True, (
                f"lesson {lesson.get('id')} carries a statement and evidence "
                f"from the {period} retro"
            )
    return False, f"the {period} retro's lessons carry no statement with evidence"


def _published_for_period(
    snapshot: Snapshot, category: str, period: str, programme_key: str
) -> bool:
    """The published PI artefact names its tranche in the title or unit (`tranche-N`).

    `unit` is the output's programme unit (see `documents.compose`); the retrospective batch
    writes the planning period there, and the title repeats it for a human reader. Only a row
    with `published_at` is published, and the period must be a whole token: `tranche-30` does
    not name `tranche-3`.
    """
    pattern = re.compile(rf"(?<![0-9]){re.escape(period.lower())}(?![0-9])")
    for row in snapshot.outputs:
        if row.get("category") != category or row.get("project_key") != programme_key:
            continue
        if not str(row.get("published_at") or "").strip():
            continue
        label = f"{row.get('title') or ''} {row.get('unit') or ''}".lower()
        if pattern.search(label):
            return True
    return False


def check_pi_plan(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    _, tranche = _tranche_period(snapshot, key)
    if tranche is None:
        return _no_tranche(key)
    period = f"tranche-{tranche}"
    programme_key = params.get("programme_key") or "P0"
    if not _published_for_period(snapshot, "pi-plan", period, programme_key):
        return False, f"no published pi-plan output for {period}"
    return True, f"the {period} PI plan is published"


def check_pi_objectives(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    _, tranche = _tranche_period(snapshot, key)
    if tranche is None:
        return _no_tranche(key)
    period = f"tranche-{tranche}"
    programme_key = params.get("programme_key") or "P0"
    if not _published_for_period(snapshot, "pi-objectives", period, programme_key):
        return False, f"no published pi-objectives output for {period}"
    return True, f"the {period} PI objectives are published"


_REWORK_CACHE: dict[str, Any] | None = None
_REWORK_ERROR: str | None = None


def rework_register(snapshot: Snapshot) -> tuple[dict[str, Any] | None, str | None]:
    """Build the one rework register from the same snapshot under verification.

    The register is derived, never stored; `scripts/rework_register.py` owns the build so the
    factory's card discharge and this receipt read the same document. One build per verifier
    process is enough; every project check reads the same result.
    """
    global _REWORK_CACHE, _REWORK_ERROR
    if _REWORK_CACHE is not None:
        return _REWORK_CACHE, None
    if _REWORK_ERROR is not None:
        return None, _REWORK_ERROR
    try:
        _REWORK_CACHE = build_rework_register(
            Path(snapshot.path), Path(snapshot.path).parent / "docs"
        )
    except RegisterError as error:
        _REWORK_ERROR = str(error)
        return None, _REWORK_ERROR
    return _REWORK_CACHE, None


def check_product_findings(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """No open P0 rework package may outlive the project that owns it.

    The register is derived from this snapshot and the checked-in v1 ledger. A package is
    cleared only when its gap disappears from a fresh audit or its finding carries
    `resolved_by`; a waiver or suppression is not a disposition (ADR 0012), so a
    suppressed package counts as open. A project cannot close over an open P0 package.
    """
    register, error = rework_register(snapshot)
    if error:
        return False, error
    # A register without packages is a derivation failure, not a clean bill; reading the
    # missing key as "no P0" is the false green this guard closes.
    if not isinstance(register, dict) or "packages" not in register:
        return False, "the register carries no packages"
    row = snapshot.project(key)
    owners = {key, str(row["id"])}
    unowned: list[str] = []
    open_p0: list[str] = []
    for package in register.get("packages") or []:
        if (
            package.get("status") not in UNRESOLVED_PACKAGE_STATES
            or package.get("severity") != "P0"
        ):
            continue
        owner = package.get("owner_project")
        # An open P0 with no owner at all is not attributable to another project; it must not
        # disappear from every project's manifest.
        if not str(owner or "").strip():
            unowned.append(str(package.get("key")))
            continue
        # The register may name the owner by project key or by project id; both are this row.
        if str(owner) in owners:
            open_p0.append(str(package.get("key")))
    if unowned:
        return False, "an open P0 package has no owner: " + ", ".join(unowned)
    if open_p0:
        return False, f"{len(open_p0)} open P0 package(s): " + ", ".join(open_p0)
    return True, "no open P0 package for this project"


STANDARD_ARTEFACT_STANDARDS = ("TOGAF", "PMP", "MSP", "SAFe")


def _register(snapshot: Snapshot) -> tuple[dict[str, Any] | None, str | None]:
    register, error = rework_register(snapshot)
    if error:
        return None, error
    if not isinstance(register, dict) or not isinstance(register.get("packages"), list):
        return None, "the register carries no packages"
    return register, None


def _planned_tranches(snapshot: Snapshot) -> set[int]:
    """The tranche numbers the programme has not yet authorised.

    SPEC_V2 §8.3: a project does not start before its tranche is authorised. A rework package
    scoped to a planned tranche is therefore not yet due. The register keeps it — the honest
    worklist — but a project is not red for work the programme's own authorisation rule forbids it
    from starting. The moment the tranche is authorised the package counts in full, and the
    tranche-exit check refuses its `continue` until it is closed.
    """
    planned: set[int] = set()
    for row in (snapshot.msp or {}).get("tranches") or []:
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        if str(row.get("state")) == "planned":
            planned.add(number)
    return planned


def _tranche_states(snapshot: Snapshot) -> dict[int, str]:
    """Each tranche's recorded state, by number."""
    states: dict[int, str] = {}
    for row in (snapshot.msp or {}).get("tranches") or []:
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        states[number] = str(row.get("state") or "")
    return states


def _package_due(
    package: dict[str, Any], planned: set[int], states: dict[int, str]
) -> bool:
    """A tranche-scope package is due only once its tranche is authorised.

    A tranche's review is its closing act, not its opening one: it is due only when the
    tranche is **closed**. A review demanded for a planned or authorised tranche would
    gate every member on work the programme's own sequence forbids it from doing yet.
    """
    scope = str(package.get("scope") or "")
    match = re.fullmatch(r"tranche-(\d+)", scope)
    if str(package.get("artefact") or "") == "tranche-review":
        number: int | None = int(match.group(1)) if match else None
        if number is None:
            named = re.search(r"tranche-review-tranche-(\d+)", str(package.get("key") or ""))
            number = int(named.group(1)) if named else None
        if number is not None:
            return states.get(number) == "closed"
    if not planned:
        return True
    if not match:
        return True
    return int(match.group(1)) not in planned


def _gate_owner(package: dict[str, Any]) -> str:
    """The project whose manifest gates this package.

    A project-scope package is the project's own obligation and gates the subject the audit
    scopes it to. `owner_project` names the accountable standard owner and `apply_to` names
    where a shared card is created; neither may move a subject's package onto another project's
    manifest (that defect put every subject's `mandatory_artefacts:*` card on the standard
    owner's manifest). A tranche- or programme-scope package is shared work: `apply_to` is the
    project that must act, and gating the acting project is what makes the tranche pipeline
    executable. The accountable role stays on the package for reporting, and the final
    acceptance still sees every package.
    """
    scope = str(package.get("scope") or "")
    if scope == "programme" or scope.startswith("tranche-"):
        return str(package.get("apply_to") or package.get("owner_project") or "")
    return scope or str(package.get("owner_project") or "")


def check_artefact_standard(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """Every mandatory standard artefact this project owns is evidenced.

    A standard package (TOGAF, PMP, MSP, SAFe) is cleared only when its gap disappears from the
    fresh audit; severity does not exempt it and a suppressed package counts as open (ADR 0012).
    The owner may be named by project key or by project id.
    """
    register, error = _register(snapshot)
    if error:
        return False, error
    row = snapshot.project(key)
    owners = {key, str(row["id"])}
    planned = _planned_tranches(snapshot)
    states = _tranche_states(snapshot)
    open_keys: list[str] = []
    not_due: list[str] = []
    for package in register["packages"]:
        if (
            package.get("standard") not in STANDARD_ARTEFACT_STANDARDS
            or package.get("status") not in UNRESOLVED_PACKAGE_STATES
            or _gate_owner(package) not in owners
        ):
            continue
        target = open_keys if _package_due(package, planned, states) else not_due
        target.append(str(package.get("key")))
    if open_keys:
        preview = ", ".join(open_keys[:8])
        more = "" if len(open_keys) <= 8 else f", +{len(open_keys) - 8} more"
        suffix = f" ({len(not_due)} not yet due: tranche planned)" if not_due else ""
        return False, f"{len(open_keys)} mandatory artefact package(s) open: {preview}{more}{suffix}"
    if not_due:
        return True, (
            f"no due mandatory artefact package; {len(not_due)} not yet due (tranche planned)"
        )
    return True, "no open standard artefact package for this project"


def check_rework_resolution(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """Fail every unresolved P0/P1 rework package.

    An open P2 is advisory and passes. No disposition — waiver, deferral, suppression or a
    dated residual — resolves a P0/P1 package (ADR 0012): it closes when the work lands.
    """
    register, error = _register(snapshot)
    if error:
        return False, error
    row = snapshot.project(key)
    owners = {key, str(row["id"])}
    planned = _planned_tranches(snapshot)
    states = _tranche_states(snapshot)
    blocking: list[str] = []
    not_due: list[str] = []
    for package in register["packages"]:
        # The register lists unresolved packages; only an explicit resolution clears one.
        if package.get("status") in ("resolved", "closed"):
            continue
        if _gate_owner(package) not in owners:
            continue
        severity = str(package.get("severity"))
        if severity == "P2":
            continue
        entry = f"{package.get('key')} ({severity})"
        (blocking if _package_due(package, planned, states) else not_due).append(entry)
    if blocking:
        preview = ", ".join(blocking[:8])
        more = "" if len(blocking) <= 8 else f", +{len(blocking) - 8} more"
        suffix = f" ({len(not_due)} not yet due: tranche planned)" if not_due else ""
        return False, f"{len(blocking)} unresolved P0/P1 package(s): {preview}{more}{suffix}"
    if not_due:
        return True, (
            f"no due unresolved P0/P1 package; {len(not_due)} not yet due (tranche planned)"
        )
    return True, "no unresolved P0/P1 package for this project"


def check_delegation_provenance(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """Every approval the project relies on is a rule decision under a published delegation.

    A historical `service` decision is tolerated only when the project's accepted provenance
    residual (a `change` register item with `meta.provenance_residual`) names its approval id.
    """
    row = snapshot.project(key)
    work = snapshot.work or {}
    approvals = [
        approval
        for approval in work.get("approvals") or []
        if approval.get("project_id") == row["id"] and approval.get("status") == "approved"
    ]
    by_approval: dict[str, list[dict[str, Any]]] = {}
    for decision in work.get("approval_decisions") or []:
        by_approval.setdefault(str(decision.get("approval_id")), []).append(decision)
    residual: set[str] = set()
    for item in snapshot.msp.get("register_items") or []:
        if (
            item.get("project_id") == row["id"]
            and item.get("kind") == "change"
            and str(item.get("status")) == "accepted"
        ):
            meta = item.get("meta") or {}
            for ref in meta.get("provenance_residual") or []:
                residual.add(str(ref))
    rule_seen = 0
    exempt = 0
    offending: list[str] = []
    for approval in approvals:
        approval_id = str(approval.get("id"))
        decisions = by_approval.get(approval_id, [])
        lawful = False
        for decision in decisions:
            via = decision.get("via")
            if (
                decision.get("decision") == "approve"
                and decision.get("decided_by_kind") == "rule"
                and isinstance(via, dict)
                and via.get("delegation_ref")
                and snapshot.published_id(str(via["delegation_ref"]))
            ):
                lawful = True
                break
        if lawful:
            rule_seen += 1
            continue
        if approval_id in residual:
            exempt += 1
            continue
        offending.append(f"{approval_id} ({approval.get('gate')})")
    if offending:
        preview = ", ".join(offending[:6])
        more = "" if len(offending) <= 6 else f", +{len(offending) - 6} more"
        return False, (
            f"{len(offending)} approval(s) not decided as a rule under a published delegation: "
            f"{preview}{more}"
        )
    return True, f"{rule_seen} approval(s) decided as rule under a published delegation ({exempt} exempt)"


def check_published_proof(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """The snapshot's output index is whole, and the project's closure outputs are in it.

    Every indexed output's file must exist under the snapshot's docs root (a broken export
    manifest is a red check, never a skipped one), and every declared closure output must be an
    indexed output of THIS project with its file present.
    """
    row = snapshot.project(key)
    docs_root = snapshot.path.parent
    outputs = snapshot.outputs
    broken = []
    for output in outputs:
        path = output.get("path")
        if not path or not (docs_root / str(path)).exists():
            broken.append(str(output.get("id")))
    if broken:
        return False, f"{len(broken)} indexed output(s) carry no file under docs/: " + ", ".join(broken[:6])
    categories = (row.get("meta") or {}).get("closure_outputs") or []
    if not categories:
        return True, f"{len(outputs)} indexed outputs; no closure outputs declared"
    missing = [
        category
        for category in categories
        if not any(
            output.get("project_id") == row["id"]
            and output.get("category") == category
            and output.get("path")
            and (docs_root / str(output["path"])).exists()
            for output in outputs
        )
    ]
    if missing:
        return False, "declared closure outputs are not published: " + ", ".join(missing)
    return True, (
        f"{len(outputs)} indexed outputs; {len(categories)} closure output(s) published with their file"
    )


# ── behavioural evidence: scope coverage, scenario runs, live probes (U3.1) ────────────────


def _snapshot_sha(snapshot: Snapshot) -> str:
    manifest = snapshot.manifest if isinstance(snapshot.manifest, dict) else {}
    return str(manifest.get("git_sha") or "").strip()


def _acceptance_manifest(snapshot: Snapshot, key: str) -> dict[str, Any]:
    manifest = getattr(snapshot, "acceptance_manifest", None)
    if isinstance(manifest, dict) and manifest:
        return manifest
    path = MANIFEST_DIR / f"{key}.toml"
    if path.is_file():
        try:
            return load_manifest(path)
        except SystemExit:
            return {}
    return {}


def _acceptance_manifest_path(snapshot: Snapshot, key: str) -> Path | None:
    """The manifest file the run is judged against (the run's own path, else the repo's)."""
    path = getattr(snapshot, "acceptance_manifest_path", None)
    if isinstance(path, (str, Path)) and str(path):
        return Path(path)
    candidate = MANIFEST_DIR / f"{key}.toml"
    return candidate if candidate.is_file() else None


def _evidence_root(snapshot: Snapshot) -> Path:
    """The repository root that holds committed evidence receipts for this snapshot."""
    base = Path(snapshot.path).resolve()
    candidates: list[Path] = []
    for depth in range(min(len(base.parents), 5)):
        candidates.append(base.parents[depth])
    for candidate in candidates:
        # The design pack directory (``.../docs/design``) carries docs/design/docs/evidence/
        # including rendered rework/ pages; it is never the repository evidence root.
        if candidate.parts[-2:] == ("docs", "design"):
            continue
        # The repository evidence root is the tree that holds both the acceptance manifests
        # and the docs/evidence/rework JSON receipts.
        if (
            (candidate / "docs" / "evidence" / "rework").is_dir()
            and (candidate / "acceptance" / "programme").is_dir()
        ):
            return candidate
    for candidate in candidates:
        if candidate.parts[-2:] == ("docs", "design"):
            continue
        if (candidate / "docs" / "evidence" / "rework").is_dir():
            return candidate
    return ROOT


def _load_evidence_receipt(
    snapshot: Snapshot, relative: str, label: str
) -> tuple[dict[str, Any] | None, str, str]:
    """Load one JSON evidence receipt under the repository root.

    Returns (document, display path, problem). A receipt lives in the tree (never an absolute
    path outside it); a missing, escaping or unreadable receipt is a named problem, never green.
    """
    root = _evidence_root(snapshot).resolve()
    if not isinstance(relative, str) or not relative.strip():
        return None, "", f"{label} names no receipt path"
    raw = Path(relative)
    if raw.is_absolute():
        return None, relative, f"{label} path {relative!r} is absolute; receipts must be tree-relative"
    try:
        path = (root / raw).resolve()
    except OSError as error:
        return None, relative, f"{label} path {relative!r} cannot be resolved: {error}"
    try:
        path.relative_to(root)
    except ValueError:
        return None, relative, f"{label} path {relative!r} escapes the repository root"
    if not path.is_file():
        return None, relative, f"{label} {relative} does not exist"
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        return None, relative, f"{label} {relative} is not readable JSON: {error}"
    if not isinstance(document, dict):
        return None, relative, f"{label} {relative} is not a JSON object"
    return document, relative, ""


def _verify_id(value: Any) -> str:
    """The `@verify` id of a manifest scenario row (strip a leading `@verify=`)."""
    text = str(value or "").strip().strip("`")
    if re.search(r"^@verify\s*[=:]", text, flags=re.IGNORECASE):
        text = re.split(r"[=:]", text, maxsplit=1)[1].strip()
    return text.strip()


def _manifest_scenarios(manifest: dict[str, Any]) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    for index, raw in enumerate(manifest.get("scenario") or [], start=1):
        if not isinstance(raw, dict):
            rows.append({"id": "", "surface": "code", "probe": "", "problem": f"[[scenario]] row {index} is not a table"})
            continue
        identifier = _verify_id(raw.get("id") or raw.get("verify") or raw.get("tag") or raw.get("key"))
        surface = str(raw.get("surface") or "code").strip().lower() or "code"
        probe = str(raw.get("probe") or raw.get("receipt") or "").strip()
        rows.append({"id": identifier, "surface": surface, "probe": probe})
    return rows


def _manifest_scope_rows(manifest: dict[str, Any]) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    raw_scope = manifest.get("scope")
    if isinstance(raw_scope, dict):
        for kind_key, kind in (
            ("requirement", "requirement"), ("requirements", "requirement"),
            ("output", "output"), ("outputs", "output"),
            ("benefit", "benefit"), ("benefits", "benefit"),
        ):
            mapping = raw_scope.get(kind_key)
            if isinstance(mapping, dict):
                for ref, listed in mapping.items():
                    if isinstance(listed, str):
                        listed = [listed]
                    ids = [_verify_id(item) for item in (listed or []) if _verify_id(item)]
                    rows.append({"kind": kind, "ref": str(ref), "scenarios": ids})
        return rows
    for index, raw in enumerate(raw_scope or [], start=1):
        if not isinstance(raw, dict):
            rows.append({"kind": "", "ref": "", "scenarios": [], "problem": f"[[scope]] row {index} is not a table"})
            continue
        kind = str(raw.get("kind") or "").strip().lower()
        if kind in ("requirements",):
            kind = "requirement"
        if kind in ("outputs",):
            kind = "output"
        if kind in ("benefits",):
            kind = "benefit"
        ref = ""
        for field in ("id", "ref", "code"):
            value = raw.get(field)
            if isinstance(value, (str, int)) and str(value).strip():
                ref = str(value).strip()
                break
        raw_scenarios = raw.get("scenarios")
        if isinstance(raw_scenarios, str):
            raw_scenarios = [raw_scenarios]
        scenarios = [_verify_id(item) for item in (raw_scenarios or []) if _verify_id(item)]
        rows.append({"kind": kind, "ref": ref, "scenarios": scenarios})
    return rows


def scope_baseline_items(
    snapshot: Snapshot, key: str
) -> tuple[list[dict[str, Any]], str]:
    """Every requirement, output and benefit in the project's approved scope baseline.

    The scope baseline is the project's approved, frozen `project_baselines` snapshot:
    `kind = "scope"` where present, else every approved frozen baseline. Benefits are its
    `register` rows with `kind = "benefit"`; requirements are register rows with
    `kind = "requirement"` plus `project.meta.requirements`; outputs are its `wbs` nodes
    (declared deliverables). Each item's identifiers match a `[[scope]]` row by id or code.
    """
    row = snapshot.project(key)
    project_id = row.get("id")
    baselines = [
        baseline
        for baseline in (snapshot.msp.get("project_baselines") or [])
        if baseline.get("project_id") == project_id
        and baseline.get("approved_by")
        and isinstance(baseline.get("snapshot"), dict)
        and baseline["snapshot"].get("frozen")
    ]
    scope_baselines = [
        baseline for baseline in baselines if str(baseline.get("kind") or "") == "scope"
    ]
    if scope_baselines:
        baselines = scope_baselines
    if not baselines:
        return [], (
            f"no approved, frozen scope baseline exists for project {key} "
            "(an approved baseline is required to measure scope coverage)"
        )
    items: list[dict[str, Any]] = []
    seen: set[tuple[str, str]] = set()

    def add(kind: str, identifiers: set[str], label: str) -> None:
        identifiers = {value.strip() for value in identifiers if isinstance(value, str) and value.strip()}
        if not identifiers:
            return
        marker = (kind, sorted(identifiers)[0])
        if marker in seen:
            return
        seen.add(marker)
        items.append({"kind": kind, "identifiers": identifiers, "label": label})

    for baseline in baselines:
        snapshot_doc = baseline.get("snapshot") or {}
        for entry in snapshot_doc.get("register") or []:
            if not isinstance(entry, dict):
                continue
            raw_kind = str(entry.get("kind") or "").strip().lower()
            mapped = {
                "benefit": "benefit", "benefits": "benefit",
                "requirement": "requirement", "requirements": "requirement",
                "output": "output", "outputs": "output",
            }.get(raw_kind)
            if not mapped:
                continue
            identifiers = {
                str(entry.get(field)).strip()
                for field in ("id", "code")
                if isinstance(entry.get(field), (str, int)) and str(entry.get(field)).strip()
            }
            name = str(entry.get("code") or entry.get("id") or entry.get("title") or "?").strip()
            add(mapped, identifiers, f"{mapped} {name}: {entry.get('title') or ''}".strip())
        for node in snapshot_doc.get("wbs") or []:
            if not isinstance(node, dict):
                continue
            identifiers = {
                str(node.get(field)).strip()
                for field in ("id", "code")
                if isinstance(node.get(field), (str, int)) and str(node.get(field)).strip()
            }
            name = str(node.get("code") or node.get("id") or "?").strip()
            add("output", identifiers, f"output {name}: {node.get('title') or ''}".strip())
        # A baseline that lists its requirement/output/benefit items directly is read too.
        for kind_key, plural in (
            ("requirements", "requirement"),
            ("outputs", "output"),
            ("benefits", "benefit"),
        ):
            for raw in snapshot_doc.get(kind_key) or []:
                if isinstance(raw, dict):
                    identifiers = {
                        str(raw.get(field)).strip()
                        for field in ("id", "code")
                        if isinstance(raw.get(field), (str, int)) and str(raw.get(field)).strip()
                    }
                    name = str(raw.get("code") or raw.get("id") or "?").strip()
                    add(plural, identifiers, f"{plural} {name}: {raw.get('title') or ''}".strip())
                elif isinstance(raw, (str, int)) and str(raw).strip():
                    add(plural, {str(raw).strip()}, f"{plural} {raw}")
    meta = row.get("meta") or {}
    for index, raw in enumerate(meta.get("requirements") or [], start=1):
        if isinstance(raw, dict):
            identifiers = {
                str(raw.get(field)).strip()
                for field in ("id", "code")
                if isinstance(raw.get(field), (str, int)) and str(raw.get(field)).strip()
            }
            label = f"requirement {raw.get('id') or raw.get('code') or index}: {raw.get('title') or ''}".strip()
        else:
            identifiers = {str(raw).strip()} if str(raw).strip() else set()
            label = f"requirement {raw}"
        add("requirement", identifiers, label)
    return items, ""


def _source_sha_problems(document: dict[str, Any], root: Path) -> list[str]:
    """Problems with a scenario-run receipt's `source_sha` provenance.

    `snapshot.git_sha` is the design-pack DATA pin; it is not a source tree. A scenario run
    names the 40-hex source commit whose tree was tested, but the merge queue squashes PRs,
    so that commit is NOT required to be an ancestor of HEAD (or even to survive as a branch
    object after squash). The enforced binding is `scenario_files` (checked separately):
    content digests of the scenario commands at HEAD. An exported archive with no `.git`
    cannot verify source provenance at all and is refused fail-closed.
    """
    raw = document.get("source_sha")
    if not isinstance(raw, str) or not raw.strip():
        return [
            "records no source_sha for the source tree where the scenarios ran "
            "(snapshot.git_sha is the design-pack data pin, not a source tree)"
        ]
    value = raw.strip()
    if not GIT_SHA_RE.fullmatch(value):
        return [f"source_sha {value!r} is not a 40-hex commit sha"]
    if not (Path(root) / ".git").exists():
        return [
            "cannot verify source_sha provenance: no git repository (.git) at the evidence "
            "root (an exported archive is refused fail-closed)"
        ]
    return []


_SCRIPT_PATH_SUFFIXES = (".sh", ".bash", ".py", ".cjs", ".mjs", ".js", ".ts", ".rb", ".pl")


def _command_script_paths(command: str) -> list[str]:
    """Repository script paths a shell command line invokes, in order.

    Recognises `bash`/`sh` wrapper scripts, `python3 [-I ...] <script>` (never `-c`/`-m`),
    node/bun/deno script arguments and directly executed `./scripts/...` scripts. Leading shell
    keywords, env assignments and `exec`/`env` wrappers are stripped by `_command_segments`.
    Absolute paths and `..` tokens are ignored here; the binding check refuses anything outside
    the tree.
    """
    scripts: list[str] = []

    def add(token: str, *, interpreter_arg: bool = False) -> None:
        candidate = token.strip().strip("'\"")
        if not candidate or candidate == "-":
            return
        if candidate.startswith("./"):
            candidate = candidate[2:]
        if not candidate or candidate.startswith("/") or ".." in Path(candidate).parts:
            return
        is_script = candidate.endswith(_SCRIPT_PATH_SUFFIXES) or candidate.startswith("scripts/")
        if not is_script and interpreter_arg and "/" in candidate:
            is_script = True
        if is_script and candidate not in scripts:
            scripts.append(candidate)

    for tokens in _command_segments(command):
        while tokens and (
            tokens[0] in ("exec", "env", "command", "nohup")
            or _ENV_ASSIGN_RE.match(tokens[0])
        ):
            tokens = tokens[1:]
        if not tokens:
            continue
        executable = Path(tokens[0]).name
        rest = tokens[1:]
        if executable in ("bash", "sh", "zsh", "dash"):
            index = 0
            while index < len(rest):
                if rest[index] in ("-c",):
                    break
                if rest[index] == "-o":
                    index += 2
                    continue
                if rest[index].startswith("-"):
                    index += 1
                    continue
                add(rest[index], interpreter_arg=True)
                break
        elif executable in ("python", "python3") or re.fullmatch(r"python3\.\d+", executable):
            if any(token in ("-c", "-m") for token in rest):
                continue
            script, _tail = _python_script_token(tokens)
            if script:
                add(script, interpreter_arg=True)
        elif executable in ("node", "nodejs", "deno", "bun"):
            index = 0
            while index < len(rest) and rest[index].startswith("-"):
                index += 1
            if index < len(rest):
                add(rest[index], interpreter_arg=True)
        else:
            add(tokens[0])
    return scripts


def _manifest_command_scripts(manifest: dict[str, Any]) -> list[tuple[str, str]]:
    """(script path, source) for scripts invoked by the manifest's command rows."""
    found: list[tuple[str, str]] = []
    for kind_key in ("check", "scenario"):
        rows = manifest.get(kind_key) or []
        if not isinstance(rows, list):
            continue
        for index, row in enumerate(rows, start=1):
            if not isinstance(row, dict):
                continue
            command = row.get("command")
            if not isinstance(command, str) or not command.strip():
                continue
            identifier = str(
                row.get("id")
                or row.get("verify")
                or row.get("tag")
                or row.get("key")
                or f"{kind_key}-{index}"
            ).strip()
            for script in _command_script_paths(command):
                found.append(
                    (script, f"acceptance manifest {kind_key} {identifier} command script")
                )
    return found


# A repository script named in a shell script: bare, or after `./`, `$ROOT/`, `"$ROOT"/`, `$(…)/`.
_NAMED_SCRIPT_RE = re.compile(
    r"""(?:(?<![\w./-])(?:\./|\$\{?\w+\}?"?/)?|(?<=\)/)|(?<=\)"/))"""
    r"""((?:(?:docs/design/)?scripts|\.claude)/[\w./-]+\.(?:sh|bash|py|cjs|mjs|js))(?![\w/-])"""
)
# ` # …` to the end of the line, when no quote follows that could make the `#` part of a string.
_SHELL_COMMENT_RE = re.compile(r"""(?:^|\s)#[^"']*$""")
# A line that only prints: no substitution, second command, pipe or file it writes.
_SHELL_PRINT_RE = re.compile(r"""^\s*(?:echo|printf)\b(?!.*(?:\$\(|`|[|;<]|&&|>(?!&\d)))""")


# These name every CI fixture. A script that reads or runs one of them binds that file alone, or its
# receipt would go stale with any CI change; a fixture it really starts is bound by the producer.
_ROLL_UPS = frozenset(
    {
        "scripts/ci/early-gate.sh",
        "scripts/ci/gate-affected.sh",
        "scripts/ci/tests/ci_wiring.sh",
    }
)
_PYTHON_IMPORT_RE = re.compile(r"^[ \t]*(?:from[ \t]+(\w+)[ \t]+import|import[ \t]+(\w[\w, \t]*))", re.M)


def _declared_scripts(root: Path, start: list[str]) -> list[str]:
    """The files the scripts in `start` declare by a whole path or an import, at any depth.

      * A shell script declares a file by its whole repository path (a dispatch-table row,
        `bash scripts/…`, `source "$ROOT/scripts/…"`). Comments and lines that only print do not
        count. A path put together at run time is not a declaration.
      * A Python script declares the modules of `scripts/` and `scripts/ci/` that it imports.

    This is no parser of either language. In doubt a name counts: one digest too many only makes a receipt
    stale earlier.
    """
    found: list[str] = []
    queue = list(start)
    while queue:
        relative = queue.pop(0)
        source = root / relative
        if relative in _ROLL_UPS or not source.is_file():
            continue
        named: list[str] = []
        if relative.endswith((".sh", ".bash")):
            for line in source.read_text(encoding="utf-8", errors="replace").splitlines():
                line = _SHELL_COMMENT_RE.sub("", line)
                if not _SHELL_PRINT_RE.search(line):
                    named += _NAMED_SCRIPT_RE.findall(line)
        elif relative.endswith(".py"):
            text = source.read_text(encoding="utf-8", errors="replace")
            modules = [
                name.split()[0]
                for one, many in _PYTHON_IMPORT_RE.findall(text)
                for name in ([one] if one else many.split(","))
                if name.strip()
            ]
            folders = dict.fromkeys((Path(relative).parent.as_posix(), "scripts/ci", "scripts"))
            named = [f"{folder}/{name}.py" for name in modules for folder in folders]
        for item in named:
            if item in start or item in found or ".." in Path(item).parts:
                continue
            if (root / item).is_file():
                found.append(item)
                queue.append(item)
    return found


# How far `_bind_scripts` follows a name: the scripts a command runs name helpers (1), which name
# helpers of their own (2). Followed without a limit, nearly every project binds the same ~175 files,
# and any change to a script makes every receipt stale.
_NAME_DEPTH = 2
_SCRIPT_SUFFIXES = (".sh", ".bash", ".py", ".cjs", ".mjs", ".js")
_SCRIPT_FOLDERS = ("scripts/", "docs/design/scripts/", ".claude/", "archive/")
_SHELL_VARIABLE_RE = re.compile(r"\$\{?\w+\}?")
_SCRIPT_NAME_RE = re.compile(r"[\w./-]+\.(?:sh|bash|py|cjs|mjs|js)(?![\w-])")
# The repository modules this verifier itself loads: its rules decide every receipt.
_VERIFIER = "scripts/verify-project.py"
_VERIFIER_MODULES = (
    "scripts/rework_register.py",
    "scripts/ci/claim_truth.py",
    "scripts/ci/gate_evidence.py",
)


def _script_index(root: Path) -> dict[str, list[str]]:
    """File name → the repository's script files of that name (as git lists them)."""
    listed = subprocess.run(
        ["git", "-C", str(root), "ls-files", "--full-name", "-co", "--exclude-standard"],
        capture_output=True, text=True, check=False,
    )
    if listed.returncode == 0 and (root / ".git").exists():
        files = listed.stdout.splitlines()
    else:  # an exported tree or a fixture
        files = [
            path.relative_to(root).as_posix()
            for folder in _SCRIPT_FOLDERS
            for path in (root / folder).rglob("*")
        ]
    index: dict[str, list[str]] = {}
    for item in sorted(set(files)):
        if item.startswith(_SCRIPT_FOLDERS) and item.endswith(_SCRIPT_SUFFIXES):
            if (root / item).is_file():
                index.setdefault(item.rsplit("/", 1)[-1], []).append(item)
    return index


def _names_in(root: Path, relative: str, index: dict[str, list[str]]) -> tuple[set[str], set[str]]:
    """The script files a script names in any way, and the names that fit more than one file.

    A name is a path, the end of a path or a file name, anywhere in the text (also in a string);
    only lines that are a `#` comment do not count. For Python an imported module counts too.
    """
    lines = (root / relative).read_text(encoding="utf-8", errors="replace").splitlines()
    text = "\n".join(line for line in lines if not line.lstrip().startswith("#"))
    # `$HERE/x.sh` names x.sh: a variable is not a part of the path.
    names = [name.lstrip("./") for name in _SCRIPT_NAME_RE.findall(_SHELL_VARIABLE_RE.sub("", text))]
    if relative.endswith(".py"):
        for one, many in _PYTHON_IMPORT_RE.findall(text):
            modules = [one] if one else [part.split()[0] for part in many.split(",") if part.strip()]
            names += [f"{module}.py" for module in modules]
    found: set[str] = set()
    ambiguous: set[str] = set()
    for name in names:
        same_name = index.get(name.rsplit("/", 1)[-1], [])
        # The longest end of the name that fits a file: a leading folder may be another one's.
        parts, fits = name.split("/"), []
        while parts and same_name and not fits:
            end = "/".join(parts)
            fits = [end] if end in same_name else [f for f in same_name if f.endswith(f"/{end}")]
            parts = parts[1:]
        if len(fits) == 1:
            found.add(fits[0])
        elif fits:
            ambiguous.add(name)
    return found - {relative}, ambiguous


def _bind_scripts(
    root: Path, start: list[str], *, deeper: bool = False
) -> tuple[list[str], list[str], list[str]]:
    """(the files a receipt binds beside `start`, unclear names, helpers that are not bound).

    This is the one reading of the binding: the producer (`scripts/ci/scenario_runs.py`) records a
    digest for each file and `_scenario_files_problems` requires it. Bound are:

      * every file declared by a whole path or an import, at any depth (`_declared_scripts`);
      * every script file named in any way, to depth 2 (`_NAME_DEPTH`);
      * the modules this verifier loads, when a command runs it.

    NOT everything is bound. A helper that is only named at depth 3 or deeper is not, unless the
    producer saw it start; it then has to be declared. The third list holds those files; it is
    filled only with `deeper`.
    """
    index = _script_index(root)
    declared = _declared_scripts(root, start)
    if _VERIFIER in {*start, *declared}:
        declared += [m for m in _VERIFIER_MODULES if (root / m).is_file() and m not in declared]
    reached = dict.fromkeys(start, 0)
    unclear: list[str] = []
    queue = list(start)
    while queue:
        relative = queue.pop(0)
        # The verifier names the checkers of all projects; its own modules are added above.
        if relative in _ROLL_UPS or relative == _VERIFIER or not (root / relative).is_file():
            continue
        if reached[relative] >= _NAME_DEPTH and not deeper:
            continue
        found, ambiguous = _names_in(root, relative, index)
        if reached[relative] < _NAME_DEPTH:
            unclear += [
                f"{relative} names {name}, which fits "
                f"{', '.join(index[name.rsplit('/', 1)[-1]])}: "
                "write the whole path"
                for name in sorted(ambiguous)
            ]
        for item in sorted(found - reached.keys()):
            reached[item] = reached[relative] + 1
            queue.append(item)
    bound = {*declared, *(item for item, depth in reached.items() if 0 < depth <= _NAME_DEPTH)}
    return sorted(bound - set(start)), unclear, sorted(reached.keys() - bound - set(start))


# The scenario-runs.json files recorded before the named scripts were bound (#4451): project key →
# sha256 of the file. They stay valid without those digests until they are recorded again; the
# entry then no longer matches and must be removed. Remove entries, never add one. No tranche-0
# project may be here (scenario_runs_producer.sh, SRP.6).
RUNS_WITHOUT_NAMED_SCRIPTS: dict[str, str] = {
    "S09": "4eaeaa230384dbffa99e1978637893a228d7eef07acc7b23497ba4885bb43906",
    "S17": "09f6806bb5e5543ba1e98cee56f59b6986df74b3ad21966440e90cea44c29282",
    "T10": "766501aafd7a0d7c5bc109987460e4efc35682204e89e493fc4fbf829fcb391e",
    "T13": "2155a9b41b7c3510db97cd6b6b64c39081b195f00b76155a9439a2a327bcba4f",
    "T15": "3937ea3277eab4c533847f642969e9cdd7ebabcd80f67369766d7f131aeefbeb",
    "T16": "38c7b2edf24d6c6da0550a3019601a93cf4cded6ebf47888f0e62b7caca58f34",
    "T19": "772dde9fe92d79938e0e0f19ff9f55aea8ea21ed41733bd96a433c1801d5f769",
    "T3": "8b5ec668e72f534ce387ad3bbd81698e8589e3e7a2399f1c95004ed9deb45b32",
    "T4": "fd3ac4ee2bce6ec7c371011990bdd2029de9158236d36122f55622f5d101fd76",
    "T5": "75f7f94fd106a9f7d07559f694c1bea1c315dac473725db10b2dcef0e95bde11",
    "T6": "3fbf8d9ee9b6e7022bc4b881d421d2d7b9a5c67541441c67a477408c3adfce05",
    "T7": "a4559b591d6c227ef68f8fef24045530e9ebc82db0d5500a9232ada2f0ddb89f",
    "T8": "a9e622726b7005c811697734d47a453523417c783b0fed6030b9641e8a9c7168",
    "T9": "4aa393d735ecb90452669291bc49da724c6059d7245f2ea42c71d7f98b01a31c",
}


def _document_digest(document: dict[str, Any]) -> str:
    """The sha256 of a scenario-run receipt in the form its producer writes it."""
    return hashlib.sha256((json.dumps(document, indent=2) + "\n").encode()).hexdigest()


def _scenario_files_problems(
    document: dict[str, Any],
    root: Path,
    *,
    manifest: dict[str, Any] | None = None,
    manifest_relative: str | None = None,
) -> list[str]:
    """Problems with the scenario-run receipt's HEAD content binding.

    `scenario_files` maps repo-relative scenario command script / manifest paths to their
    `sha256:...` digest in the tree being verified. The required entries are derived from the
    recorded evidence itself: every script invoked by `runs[].command`, the acceptance manifest,
    the checker scripts referenced by manifest command checks, and the helpers of those scripts
    that `_bind_scripts` finds, which are not all helpers: see its limit. Each is required in the
    map with its sha256 at HEAD. This is the binding that survives a squash merge and binds the
    recorded runs to the actual scenario definitions at HEAD.
    """
    raw = document.get("scenario_files")
    if not isinstance(raw, dict) or not raw:
        return [
            "records no scenario_files content digests for the scenario commands at HEAD"
        ]
    problems: list[str] = []
    root = Path(root).resolve()

    required: dict[str, str] = {}
    if manifest is not None:
        if isinstance(manifest_relative, str) and manifest_relative.strip():
            required.setdefault(
                manifest_relative.strip().removeprefix("./"), "the acceptance manifest"
            )
        else:
            problems.append(
                "the acceptance manifest path is outside the evidence root, so scenario_files "
                "cannot bind it"
            )
        for script, source in _manifest_command_scripts(manifest):
            required.setdefault(script, source)

    runs = document.get("runs")
    for index, run in enumerate(runs if isinstance(runs, list) else [], start=1):
        if not isinstance(run, dict):
            continue
        command = run.get("command")
        if not isinstance(command, str) or not command.strip():
            problems.append(
                f"run {index} records no command (the scenario command that ran is unbound)"
            )
            continue
        scripts = _command_script_paths(command)
        if not scripts:
            problems.append(
                f"run {index} command {command.strip()!r} invokes no repository scenario "
                "script to bind"
            )
            continue
        for script in scripts:
            required.setdefault(script, f"run {index} command script")

    allowed = RUNS_WITHOUT_NAMED_SCRIPTS.get(str(document.get("project") or ""))
    if allowed is None or allowed != _document_digest(document):
        helpers, unclear, _unbound = _bind_scripts(root, list(required))
        problems += unclear
        for script in helpers:
            required.setdefault(script, "named by a scenario command script")

    for relative, expected in sorted(raw.items()):
        if (
            not isinstance(relative, str)
            or not relative.strip()
            or Path(relative).is_absolute()
            or ".." in Path(relative).parts
        ):
            problems.append(
                f"scenario_files entry {relative!r} is not a tree-relative path"
            )
            continue
        path = (root / relative).resolve()
        try:
            path.relative_to(root)
        except ValueError:
            problems.append(f"scenario file {relative} escapes the repository root")
            continue
        if not path.is_file():
            problems.append(f"scenario file {relative} does not exist at HEAD")
            continue
        actual = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
        if expected != actual:
            problems.append(
                f"a scenario file has changed since the receipt was recorded: {relative}"
            )

    for relative, source in sorted(required.items()):
        if relative in raw:
            continue
        if not (root / relative).is_file():
            problems.append(
                f"required scenario file {relative} ({source}) does not exist at HEAD"
            )
        problems.append(
            f"scenario_files omits required scenario command file: {relative} ({source})"
        )
    return problems


def evaluate_scenario_runs(
    document: dict[str, Any],
    *,
    project_key: str,
    snapshot_sha: str,
    source_root: Path | None = None,
    declared_ids: set[str] | None = None,
    manifest: dict[str, Any] | None = None,
    manifest_relative: str | None = None,
    label: str = "scenario-run receipt",
) -> tuple[set[str], set[str], list[str]]:
    """(passed keys, failed keys, problems) for a `scenario-runs/v1` receipt.

    A run is keyed by the spec's `@verify` ids in `scenario_keys`; it passes only when its
    status/result is passing (and any recorded exit is 0). `snapshot.git_sha` must equal the
    installed design-pack data pin, while `source_sha` names the source commit whose tree
    actually ran the scenarios; a receipt recorded against another data snapshot is stale,
    never green.
    """
    problems: list[str] = []
    passed: set[str] = set()
    failed: set[str] = set()
    if document.get("schema") != SCENARIO_RUNS_SCHEMA:
        problems.append(
            f"{label}: schema is {document.get('schema')!r}, not {SCENARIO_RUNS_SCHEMA!r}"
        )
    if project_key and str(document.get("project") or "") != project_key:
        problems.append(
            f"{label}: names project {document.get('project')!r}, not {project_key!r}"
        )
    recorded_sha = ""
    if isinstance(document.get("snapshot"), dict):
        recorded_sha = str(document["snapshot"].get("git_sha") or "").strip()
    if not snapshot_sha:
        problems.append(f"{label}: the snapshot carries no git_sha to compare")
    elif recorded_sha != snapshot_sha:
        problems.append(
            f"{label}: stale — recorded at snapshot {recorded_sha or 'no git sha'}, "
            f"not the snapshot {snapshot_sha}"
        )
    source_problems = _source_sha_problems(document, source_root or ROOT)
    problems.extend(f"{label}: {problem}" for problem in source_problems)
    file_problems = _scenario_files_problems(
        document,
        source_root or ROOT,
        manifest=manifest,
        manifest_relative=manifest_relative,
    )
    problems.extend(f"{label}: {problem}" for problem in file_problems)
    runs = document.get("runs")
    if not isinstance(runs, list) or not runs:
        problems.append(f"{label}: records no scenario runs")
        runs = []
    for index, run in enumerate(runs, start=1):
        if not isinstance(run, dict):
            problems.append(f"{label}: run {index} is not an object")
            continue
        raw_keys = run.get("scenario_keys")
        if (
            not isinstance(raw_keys, list)
            or not raw_keys
            or not all(isinstance(item, str) and item.strip() for item in raw_keys)
        ):
            problems.append(
                f"{label}: run {index} carries no non-empty scenario_keys "
                "(the spec's @verify ids)"
            )
            continue
        keys = [_verify_id(item) for item in raw_keys if _verify_id(item)]
        if declared_ids is not None:
            unknown = sorted(key for key in keys if key not in declared_ids)
            if unknown:
                problems.append(
                    f"{label}: run {index} names scenario key(s) not declared by the spec: "
                    + ", ".join(unknown)
                )
        status = str(run.get("status") or run.get("result") or "").strip().lower()
        exit_code = run.get("exit")
        exit_ok = not (isinstance(exit_code, bool) or (exit_code is not None and exit_code != 0))
        ok = exit_ok and (run.get("passed") is True or status in PASSING_RUN_STATUSES)
        if ok:
            passed.update(keys)
        else:
            failed.update(keys)
    return passed, failed, problems


def evaluate_live_probe(
    document: dict[str, Any],
    *,
    project_key: str,
    snapshot_sha: str,
    required_keys: set[str] | None = None,
    label: str = "live-probe receipt",
) -> list[str]:
    """Problems for a `live-probe/v1` receipt proving a live surface at the snapshot SHA."""
    problems: list[str] = []
    if document.get("schema") != LIVE_PROBE_SCHEMA:
        problems.append(
            f"{label}: schema is {document.get('schema')!r}, not {LIVE_PROBE_SCHEMA!r}"
        )
    if project_key and str(document.get("project") or "") != project_key:
        problems.append(
            f"{label}: names project {document.get('project')!r}, not {project_key!r}"
        )
    recorded_sha = ""
    if isinstance(document.get("snapshot"), dict):
        recorded_sha = str(document["snapshot"].get("git_sha") or "").strip()
    if not snapshot_sha:
        problems.append(f"{label}: the snapshot carries no git_sha to compare")
    elif recorded_sha != snapshot_sha:
        problems.append(
            f"{label}: stale — recorded at snapshot {recorded_sha or 'no git sha'}, "
            f"not the snapshot {snapshot_sha}"
        )
    if document.get("proven") is not True:
        problems.append(f"{label}: is not proven (proven is not true)")
    if not document.get("read_back"):
        problems.append(f"{label}: carries no read-back")
    status = str(document.get("status") or "").strip().lower()
    if status and status not in PASSING_RUN_STATUSES:
        problems.append(f"{label}: status is {status!r}, not passing")
    surface = (
        document.get("surface") or document.get("action") or document.get("endpoint")
    )
    if not (isinstance(surface, str) and surface.strip()):
        problems.append(f"{label}: names no live surface")
    raw_keys = document.get("scenario_keys")
    keys: list[str] = []
    if raw_keys is not None:
        if (
            not isinstance(raw_keys, list)
            or not raw_keys
            or not all(isinstance(item, str) and item.strip() for item in raw_keys)
        ):
            problems.append(f"{label}: scenario_keys is not a non-empty list of @verify ids")
        else:
            keys = [_verify_id(item) for item in raw_keys if _verify_id(item)]
    if required_keys:
        missing = sorted(required_keys - set(keys))
        if missing:
            problems.append(
                f"{label}: does not carry scenario_keys for " + ", ".join(missing)
            )
    return problems


def _scenario_runs_result(
    snapshot: Snapshot,
    key: str,
    manifest: dict[str, Any],
    params: dict[str, Any],
    required: set[str],
    declared_ids: set[str],
) -> tuple[bool, str]:
    relative = str(
        params.get("receipt")
        or f"docs/evidence/rework/{key}/scenario-runs.json"
    )
    document, display, problem = _load_evidence_receipt(
        snapshot, relative, f"scenario-run receipt for {key}"
    )
    if problem:
        return False, problem
    evidence_root = _evidence_root(snapshot)
    manifest_relative: str | None = None
    manifest_path = _acceptance_manifest_path(snapshot, key)
    if manifest_path is not None:
        try:
            manifest_relative = (
                manifest_path.resolve().relative_to(evidence_root.resolve()).as_posix()
            )
        except ValueError:
            manifest_relative = None
    passed, failed, problems = evaluate_scenario_runs(
        document,
        project_key=key,
        snapshot_sha=_snapshot_sha(snapshot),
        source_root=evidence_root,
        declared_ids=declared_ids or None,
        manifest=manifest,
        manifest_relative=manifest_relative,
        label=display,
    )
    failed_required = sorted(failed & required)
    if failed_required:
        problems.append(
            "scenario run failed or did not pass for @verify id(s): "
            + ", ".join(failed_required)
        )
    missing = sorted(required - passed)
    if missing:
        problems.append(
            "no passing scenario_keys run for @verify id(s): " + ", ".join(missing)
        )
    if problems:
        return False, "; ".join(problems)
    return True, (
        f"{len(passed & required)} passing keyed scenario run(s) at source "
        f"{str(document.get('source_sha') or '').strip()} for data snapshot "
        f"{_snapshot_sha(snapshot)} for {', '.join(sorted(required))}"
    )


def check_scenario_runs(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """Every scenario has a passing run whose `scenario_keys` carry its `@verify` id, fresh at
    the snapshot `git_sha`."""
    manifest = _acceptance_manifest(snapshot, key)
    declared_rows = _manifest_scenarios(manifest)
    bad_rows = [row.get("problem") for row in declared_rows if row.get("problem")]
    if bad_rows:
        return False, "; ".join(str(item) for item in bad_rows)
    declared_ids = {row["id"] for row in declared_rows if row.get("id")}
    if len(declared_ids) != len([row for row in declared_rows if row.get("id")]):
        return False, "two [[scenario]] rows declare the same @verify id"
    for identifier in declared_ids:
        if not VERIFY_ID_RE.fullmatch(identifier):
            return False, f"scenario id {identifier!r} is not a valid @verify id"
    raw_required = params.get("scenario_keys") or params.get("scenarios")
    if isinstance(raw_required, str):
        raw_required = [raw_required]
    requested = {_verify_id(item) for item in (raw_required or []) if _verify_id(item)}
    required = requested | declared_ids
    if not required:
        return False, "no scenario is declared or requested for the scenario run check"
    return _scenario_runs_result(snapshot, key, manifest, params, required, declared_ids)


def check_live_probe(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """A live surface has a proven live-probe receipt at the snapshot `git_sha`."""
    manifest = _acceptance_manifest(snapshot, key)
    declared_rows = _manifest_scenarios(manifest)
    live_rows = [row for row in declared_rows if row.get("surface") == "live"]
    required_param = params.get("scenario_keys") or params.get("scenarios") or []
    if isinstance(required_param, str):
        required_param = [required_param]
    default_relative = str(
        params.get("receipt") or f"docs/evidence/rework/{key}/live-probe.json"
    )
    targets: dict[str, set[str]] = {}
    if live_rows:
        for row in live_rows:
            relative = str(row.get("probe") or default_relative)
            keys = targets.setdefault(relative, set())
            if row.get("id"):
                keys.add(row["id"])
            keys.update(_verify_id(item) for item in required_param if _verify_id(item))
    else:
        targets.setdefault(default_relative, set()).update(
            _verify_id(item) for item in required_param if _verify_id(item)
        )
    problems: list[str] = []
    checked: list[str] = []
    for relative, keys in sorted(targets.items()):
        document, display, problem = _load_evidence_receipt(
            snapshot, relative, f"live-probe receipt for {key}"
        )
        if problem:
            problems.append(problem)
            continue
        found = evaluate_live_probe(
            document,
            project_key=key,
            snapshot_sha=_snapshot_sha(snapshot),
            required_keys=keys or None,
            label=display,
        )
        problems.extend(found)
        if not found:
            checked.append(display)
    if problems:
        return False, "; ".join(problems)
    if not checked:
        return False, "no live-probe receipt was checked"
    return True, (
        f"{len(checked)} live-probe receipt(s) proven at {_snapshot_sha(snapshot)}: "
        + ", ".join(checked)
    )


def check_scope_coverage(
    snapshot: Snapshot, key: str, params: dict[str, Any]
) -> tuple[bool, str]:
    """Every baseline requirement/output/benefit maps to a `@verify` scenario, and every
    scenario has a passing keyed run (and a fresh live-probe receipt on a live surface)."""
    manifest = _acceptance_manifest(snapshot, key)
    problems: list[str] = []
    scenario_rows = _manifest_scenarios(manifest)
    for row in scenario_rows:
        if row.get("problem"):
            problems.append(str(row["problem"]))
    for row in scenario_rows:
        identifier = str(row.get("id") or "")
        if not identifier:
            problems.append("a [[scenario]] row carries no @verify id")
        elif not VERIFY_ID_RE.fullmatch(identifier):
            problems.append(f"scenario id {identifier!r} is not a valid @verify id")
    declared_ids = {row["id"] for row in scenario_rows if row.get("id")}
    duplicates = [
        identifier
        for identifier in declared_ids
        if sum(1 for row in scenario_rows if row.get("id") == identifier) > 1
    ]
    if duplicates:
        problems.append("duplicate [[scenario]] @verify id(s): " + ", ".join(sorted(duplicates)))
    scope_rows = _manifest_scope_rows(manifest)
    valid_rows: list[dict[str, Any]] = []
    for row in scope_rows:
        if row.get("problem"):
            problems.append(str(row["problem"]))
            continue
        kind = str(row.get("kind") or "")
        ref = str(row.get("ref") or "")
        if kind not in ("requirement", "output", "benefit"):
            problems.append(
                f"[[scope]] row {ref or '(no ref)'} names kind {kind!r}; expected requirement, output or benefit"
            )
            continue
        if not ref:
            problems.append(f"[[scope]] {kind} row carries no id/ref")
            continue
        if not row.get("scenarios"):
            problems.append(f"scope {kind} {ref} maps to no @verify scenario")
            continue
        unknown = sorted(item for item in row["scenarios"] if item not in declared_ids)
        if unknown:
            problems.append(
                f"scope {kind} {ref} names @verify scenario(s) no [[scenario]] declares: "
                + ", ".join(unknown)
            )
        valid_rows.append(row)
    items, baseline_problem = scope_baseline_items(snapshot, key)
    if baseline_problem:
        problems.append(baseline_problem)
    elif not items:
        problems.append(
            "the approved scope baseline declares no requirement, output or benefit to cover"
        )
    else:
        for item in items:
            matching = [
                row
                for row in valid_rows
                if row["kind"] == item["kind"]
                and set(row.get("scenarios") or [])
                and (not item["identifiers"] or item["identifiers"] & {row["ref"]})
            ]
            if not matching:
                problems.append(
                    f"baseline {item['label']} maps to no @verify scenario "
                    "(no matching [[scope]] row with scenarios)"
                )
    required = set(declared_ids)
    for row in valid_rows:
        required.update(row.get("scenarios") or [])
    runs_summary = ""
    if not required:
        problems.append("no @verify scenario is declared or mapped by the manifest")
    else:
        runs_ok, runs_detail = _scenario_runs_result(
            snapshot, key, manifest, params, required, declared_ids
        )
        if not runs_ok:
            problems.append(runs_detail)
        else:
            runs_summary = runs_detail
        live_rows = [row for row in scenario_rows if row.get("surface") == "live"]
        if live_rows:
            live_ok, live_detail = check_live_probe(snapshot, key, params)
            if not live_ok:
                problems.append(live_detail)
    if problems:
        return False, "; ".join(problems)
    live_count = sum(1 for row in scenario_rows if row.get("surface") == "live")
    return True, (
        f"{len(items)} baseline item(s) map to {len(required)} @verify scenario(s); "
        f"{runs_summary or f'{len(required)} passing keyed scenario run(s) at {_snapshot_sha(snapshot)}'}"
        + (f"; {live_count} live-surface scenario(s) backed by a fresh live-probe receipt" if live_count else "")
    )


CHECKS: dict[str, Callable[[Snapshot, str, dict[str, Any]], tuple[bool, str]]] = {
    "project": check_project,
    "project_baseline": check_project_baseline,
    "scope_covers_open_packages": check_scope_covers_open_packages,
    "closure_outputs": check_closure_outputs,
    "contract": check_contract,
    "review": check_review,
    "closure_gate": check_closure_gate,
    "waivers": check_waivers,
    "benefit_baseline": check_benefit_baseline,
    "benefit_measurement": check_benefit_measurement,
    "pi_cadence": check_pi_cadence,
    "pi_plan": check_pi_plan,
    "pi_objectives": check_pi_objectives,
    "wsjf": check_wsjf,
    "demo_credits": check_demo_credits,
    "lessons": check_lessons,
    "product_findings": check_product_findings,
    "artefact_standard": check_artefact_standard,
    "rework_resolution": check_rework_resolution,
    "delegation_provenance": check_delegation_provenance,
    "published_proof": check_published_proof,
    "scope_coverage": check_scope_coverage,
    "scenario_runs": check_scenario_runs,
    "live_probe": check_live_probe,
}


# ── CI-evidence pins in acceptance manifests (issue #3336) ────────────────────────────────
#
# A manifest check whose tests or web e2e cannot run locally may consult a recorded CI
# evidence pin by manifest key. The pin lives at
# docs/evidence/rework/<KEY>/ci-evidence.json and reuses the gate-evidence/v1 schema and its
# validation (scripts/ci/gate_evidence.py): schema, filters, exit 0, tests_passed,
# test_files/source_files sha256 digests and output_digest. The pin additionally records the
# CI run id and head sha (gate-evidence/v1's `commit`) and, when present, its recorded output
# (stdout/stderr) is cross-checked against output_digest.

CI_EVIDENCE_PIN_SUBDIR = Path("docs") / "evidence" / "rework"
PIN_MARKER = "CI-EVIDENCE-PIN: "
_SHA1_RE = re.compile(r"^[0-9a-f]{40}$")
_SAFE_KEY_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")


def ci_evidence_pin_path(key: str, root: Path | None = None) -> Path:
    """Default CI-evidence pin location for one acceptance manifest key."""
    base = Path(root) if root is not None else ROOT
    return base / CI_EVIDENCE_PIN_SUBDIR / key / "ci-evidence.json"


def parse_ci_evidence_pin_outputs(stdout: str) -> list[dict[str, Any]]:
    """Every pin summary printed by successful `--ci-evidence-pin` invocations."""
    payloads: list[dict[str, Any]] = []
    for line in str(stdout or "").splitlines():
        if not line.startswith(PIN_MARKER):
            continue
        try:
            payload = json.loads(line[len(PIN_MARKER) :])
        except json.JSONDecodeError:
            continue
        if isinstance(payload, dict):
            payloads.append(payload)
    return payloads


def parse_ci_evidence_pin_output(stdout: str) -> dict[str, Any] | None:
    """The last pin summary printed by a successful `--ci-evidence-pin` invocation."""
    payloads = parse_ci_evidence_pin_outputs(stdout)
    return payloads[-1] if payloads else None


def ci_evidence_pin_summary(
    pin: dict[str, Any], pin_path: Path, root: Path
) -> dict[str, Any]:
    head = pin.get("commit")
    if not (isinstance(head, str) and head.strip()):
        head = pin.get("head_sha")
    return {
        "path": gate_evidence.display_path(pin_path, root),
        "schema": pin.get("schema"),
        "project": pin.get("project"),
        "check_id": pin.get("check_id"),
        "run_id": pin.get("run_id"),
        "commit": head,
        "ran_at": pin.get("ran_at"),
        "filters": list(pin.get("filters") or []),
        "test_files": dict(pin.get("test_files") or {}),
        "source_files": dict(pin.get("source_files") or {}),
        "output_digest": pin.get("output_digest"),
    }


def _ci_pin_contained_path(root: Path, relative: str) -> tuple[Path | None, str | None]:
    """Resolve a pin path inside ``root``; refuse absolute paths and escapes."""
    if not isinstance(relative, str) or not relative.strip():
        return None, "path is empty"
    raw = Path(relative)
    if raw.is_absolute():
        return None, f"{relative!r} is absolute; pin paths must be relative to the tree root"
    root_resolved = root.resolve()
    try:
        candidate = (root_resolved / raw).resolve()
    except OSError as error:
        return None, f"{relative!r} cannot be resolved under the tree root: {error}"
    try:
        candidate.relative_to(root_resolved)
    except ValueError:
        return None, f"{relative!r} escapes the tree root {root_resolved}"
    return candidate, None


def _ci_pin_target_problems(
    required_filters: list[str], recorded_test_files: dict[str, Any], root: Path
) -> list[str]:
    """Every named target the check asks for must be bound by the pin's test_files."""
    problems: list[str] = []
    root_resolved = root.resolve()
    for required in required_filters:
        if not isinstance(required, str) or not required.strip():
            problems.append(f"a required filter is empty: {required!r}")
            continue
        if "::" in required:
            relative = required.split("::", 1)[0].strip()
            _, containment = _ci_pin_contained_path(root, relative)
            if containment:
                problems.append(
                    f"the filter target {relative!r} is not a contained tree path: {containment}"
                )
            elif relative not in recorded_test_files:
                problems.append(
                    f"the CI evidence pin does not record a test_files digest for {relative!r} "
                    f"(required by filter {required!r})"
                )
            continue
        if required.endswith("/"):
            directory, containment = _ci_pin_contained_path(root, required)
            if containment or directory is None:
                problems.append(
                    f"the directory target {required!r} is not a contained tree path: "
                    f"{containment}"
                )
                continue
            current = (
                sorted(
                    path.relative_to(root_resolved).as_posix()
                    for path in directory.rglob("*")
                    if path.is_file()
                )
                if directory.is_dir()
                else []
            )
            if not current:
                problems.append(f"the target directory {required!r} has no files to bind")
            for relative in current:
                if relative not in recorded_test_files:
                    problems.append(
                        f"the CI evidence pin does not record a test_files digest for "
                        f"{relative!r} (required by directory target {required!r})"
                    )
            continue
        _, containment = _ci_pin_contained_path(root, required)
        if containment:
            problems.append(
                f"the filter target {required!r} is not a contained tree path: {containment}"
            )
        elif required not in recorded_test_files:
            problems.append(
                f"the CI evidence pin does not record a test_files digest for {required!r}"
            )
    return problems


def _ci_pin_digest_changes(
    recorded: dict[str, Any], root: Path, label: str
) -> tuple[dict[str, str], list[str]]:
    """Current-tree digests for the recorded files, plus a named drift list.

    A missing, absolute or escaping path is never added to ``expected`` (there is no
    satisfiable sentinel digest), so it always fails validation.
    """
    expected: dict[str, str] = {}
    changes: list[str] = []
    for relative, recorded_digest in recorded.items():
        if not isinstance(relative, str) or not relative or not isinstance(recorded_digest, str):
            changes.append(f"invalid {label} entry {relative!r}: {recorded_digest!r}")
            continue
        path, containment = _ci_pin_contained_path(root, relative)
        if containment or path is None:
            changes.append(
                f"{relative} is not a valid tree path: {containment or 'path is empty'}"
            )
            continue
        if not path.is_file():
            changes.append(f"{relative} is missing from the tree (pin {recorded_digest})")
            continue
        current = gate_evidence.sha256_file(path)
        expected[relative] = current
        if current != recorded_digest:
            changes.append(f"{relative} (pin {recorded_digest}, tree {current})")
    return expected, changes


def ci_evidence_pin_problems(
    pin: dict[str, Any],
    pin_path: Path,
    *,
    root: Path,
    required_filters: list[str],
    project_key: str = "",
    check_id: str = "",
    merge_sha: str = "",
) -> list[str]:
    """Validate a recorded CI evidence pin against the current tree using gate_evidence."""
    problems: list[str] = []
    if not required_filters:
        problems.append("no check filter was supplied to consult the pin")

    project = pin.get("project")
    if project not in (None, "") and project_key and str(project) != project_key:
        problems.append(
            f"the CI evidence pin names project {project!r}, not {project_key!r}"
        )
    pin_check = pin.get("check_id")
    if pin_check not in (None, "") and check_id and str(pin_check) != check_id:
        problems.append(
            f"the CI evidence pin is for check {pin_check!r}, not {check_id!r}"
        )

    pin_filters = pin.get("filters")
    if not isinstance(pin_filters, list) or not pin_filters or not all(
        isinstance(item, str) and item.strip() for item in pin_filters
    ):
        problems.append("the CI evidence pin carries no non-empty filters list")
        pin_filters = []
    else:
        passed = pin.get("tests_passed")
        passed_list = passed if isinstance(passed, list) else []
        for required in required_filters:
            if isinstance(required, str) and required.strip():
                if required not in pin_filters:
                    problems.append(
                        f"the CI evidence pin does not cover the check's filter {required!r}"
                    )
                elif required not in passed_list:
                    problems.append(
                        f"the CI evidence pin did not record the filter {required!r} as passed"
                    )

    recorded_test = pin.get("test_files")
    recorded_source = pin.get("source_files")
    if not isinstance(recorded_test, dict) or not recorded_test:
        problems.append("the CI evidence pin records no test file digests (test_files)")
        recorded_test_dict: dict[str, Any] = {}
    else:
        recorded_test_dict = recorded_test
    if not isinstance(recorded_source, dict) or not recorded_source:
        problems.append("the CI evidence pin records no tested source file digests (source_files)")
        recorded_source_dict: dict[str, Any] = {}
    else:
        recorded_source_dict = recorded_source

    expected_test, test_changes = _ci_pin_digest_changes(recorded_test_dict, root, "test file")
    expected_source, source_changes = _ci_pin_digest_changes(
        recorded_source_dict, root, "source file"
    )
    if isinstance(recorded_test, dict):
        problems.extend(_ci_pin_target_problems(required_filters, recorded_test_dict, root))

    raw = gate_evidence.validation_problems(
        pin,
        filters=pin_filters,
        test_files=expected_test,
        source_files=expected_source,
    )
    for problem in raw:
        if problem == "a test file has changed since the recorded run":
            detail = (
                "; ".join(test_changes)
                if test_changes
                else "the recorded digest no longer matches the tree"
            )
            problems.append(f"the CI evidence pin is stale: {problem}: {detail}")
        elif problem == "a tested source file has changed since the recorded run":
            detail = (
                "; ".join(source_changes)
                if source_changes
                else "the recorded digest no longer matches the tree"
            )
            problems.append(f"the CI evidence pin is stale: {problem}: {detail}")
        elif problem == "the evidence carries no sha256 output digest":
            problems.append(
                "the CI evidence pin's output_digest is missing or not a sha256 content hash"
            )
        else:
            problems.append(problem)

    run_id = pin.get("run_id")
    if (
        isinstance(run_id, bool)
        or not isinstance(run_id, (str, int))
        or not str(run_id).strip()
    ):
        problems.append("the CI evidence pin records no CI run id (run_id metadata is required)")
    commit = pin.get("commit")
    head = commit if isinstance(commit, str) and commit.strip() else pin.get("head_sha")
    if not (isinstance(head, str) and _SHA1_RE.fullmatch(head.strip())):
        problems.append(
            "the CI evidence pin records no 40-hex head sha (commit/head_sha metadata is required)"
        )
    if (
        isinstance(commit, str)
        and isinstance(pin.get("head_sha"), str)
        and commit.strip() != str(pin.get("head_sha")).strip()
    ):
        problems.append("the CI evidence pin's commit and head_sha disagree")
    merge = str(merge_sha or "").strip()
    if merge and isinstance(head, str) and head.strip() and head.strip() != merge:
        problems.append(
            f"the CI evidence pin's head {head.strip()} is not the merge SHA {merge}: "
            "CI evidence at another commit does not prove this snapshot"
        )

    if "stdout" not in pin and "stderr" not in pin:
        problems.append(
            "the CI evidence pin records no output content (stdout/stderr) to bind output_digest"
        )
    else:
        output_ok = True
        for field in ("stdout", "stderr"):
            if field in pin and pin.get(field) is not None and not isinstance(pin.get(field), str):
                problems.append(f"the CI evidence pin's recorded {field} is not a string")
                output_ok = False
        if output_ok:
            recorded_output = gate_evidence.output_digest(
                str(pin.get("stdout") or "") + str(pin.get("stderr") or "")
            )
            if str(pin.get("output_digest") or "") != recorded_output:
                problems.append(
                    "the CI evidence pin's content/output hash is wrong: output_digest "
                    f"{pin.get('output_digest')!r} does not match the recorded output "
                    f"{recorded_output}"
                )
    return problems


def merge_sha_from_command(command: str) -> str:
    """The value a manifest check command passes to `--merge-sha`, or '' when it passes none.

    A manifest that names the implementation merge SHA (`--merge-sha <sha>` or
    `--merge-sha=<sha>`) is compared against that SHA, not against the design-pack snapshot's
    `git_sha`; a manifest that names none keeps the snapshot comparison.
    """
    try:
        tokens = shlex.split(str(command or ""), posix=True)
    except ValueError:
        tokens = str(command or "").split()
    for index, token in enumerate(tokens):
        if token == "--merge-sha" and index + 1 < len(tokens):
            return tokens[index + 1].strip()
        if token.startswith("--merge-sha="):
            return token.split("=", 1)[1].strip()
    return ""


def ci_evidence_pin_cli(
    key: str,
    filters: list[str],
    check_id: str,
    tree_root: Path | None,
    merge_sha: str | None = None,
) -> int:
    """Validate one manifest key's CI evidence pin; 0 pass, 1 invalid/stale, 3 absent."""
    if not _SAFE_KEY_RE.fullmatch(str(key or "")):
        print(
            f"verify-project: invalid manifest key {key!r} for a CI evidence pin",
            file=sys.stderr,
        )
        return 2
    if not filters:
        print(
            "verify-project: --ci-evidence-pin needs at least one --filter <target>",
            file=sys.stderr,
        )
        return 2
    if tree_root is not None:
        root = Path(tree_root)
        root = root if root.is_absolute() else (ROOT / root)
    else:
        root = ROOT
    pin_path = ci_evidence_pin_path(key, root)
    if not pin_path.is_file():
        # exit 3: no pin recorded; the manifest branch keeps its honest "no CI evidence pin
        # is recorded" message and stays red.
        return 3
    display = gate_evidence.display_path(pin_path, root)
    try:
        pin = json.loads(pin_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print(f"verify-project: CI evidence pin {display} is unreadable: {error}", file=sys.stderr)
        return 1
    if not isinstance(pin, dict):
        print(f"verify-project: CI evidence pin {display} is not a JSON object", file=sys.stderr)
        return 1
    resolved_merge = str(merge_sha or "").strip()
    if not resolved_merge:
        resolved_merge = str(os.environ.get("VERIFY_MERGE_SHA") or "").strip()
    if not resolved_merge:
        snapshot_env = os.environ.get("VERIFY_SNAPSHOT")
        if snapshot_env:
            snapshot_manifest = Path(snapshot_env) / "manifest.json"
            if snapshot_manifest.is_file():
                try:
                    snapshot_doc = json.loads(
                        snapshot_manifest.read_text(encoding="utf-8")
                    )
                except (OSError, UnicodeDecodeError, json.JSONDecodeError):
                    snapshot_doc = {}
                if isinstance(snapshot_doc, dict):
                    resolved_merge = str(snapshot_doc.get("git_sha") or "").strip()
    problems = ci_evidence_pin_problems(
        pin,
        pin_path,
        root=root,
        required_filters=list(filters),
        project_key=key,
        check_id=check_id,
        merge_sha=resolved_merge,
    )
    if problems:
        for problem in problems:
            print(f"verify-project: CI evidence pin {display}: {problem}", file=sys.stderr)
        return 1
    summary = ci_evidence_pin_summary(pin, pin_path, root)
    print(
        f"verify-project: CI evidence pin {summary['path']} valid — run {summary['run_id']}, "
        f"head {summary['commit']}, filters {len(summary['filters'])}, "
        f"test_files {len(summary['test_files'])}, source_files {len(summary['source_files'])}, "
        f"output_digest {summary['output_digest']}"
    )
    print(PIN_MARKER + json.dumps(summary, sort_keys=True))
    return 0


def run_command(
    command: str, key: str, snapshot: Path, merge_sha: str = ""
) -> tuple[bool, str, int, str, str]:
    env = dict(os.environ)
    env.update(
        {
            "VERIFY_PROJECT": key,
            "VERIFY_SNAPSHOT": str(snapshot),
            "VERIFY_ROOT": str(ROOT),
        }
    )
    if str(merge_sha or "").strip():
        env["VERIFY_MERGE_SHA"] = str(merge_sha).strip()
    try:
        completed = subprocess.run(
            command,
            shell=True,
            cwd=ROOT,
            env=env,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=300,
        )
    except subprocess.TimeoutExpired:
        return False, "the command timed out after 300s", 124, "", ""
    stdout = completed.stdout[-4000:]
    stderr = completed.stderr[-4000:]
    if completed.returncode != 0:
        detail = (stderr.strip() or stdout.strip() or "no output")[-500:]
        return False, f"exit {completed.returncode}: {detail}", completed.returncode, stdout, stderr
    return True, "exit 0", 0, stdout, stderr


def load_manifest(path: Path) -> dict[str, Any]:
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        fail(f"{path} is missing")
    except tomllib.TOMLDecodeError as error:
        fail(f"{path} is not TOML: {error}")


def snapshot_label(path: Path, manifest: dict[str, Any]) -> str:
    """Where the evidence says the snapshot was: repo-relative, or a retained one named by SHA.

    A snapshot built outside the repository (the live batch keeps its retained directory under
    the operator's home) must not leak an absolute path into a committed or published artefact.
    """
    try:
        return str(path.resolve().relative_to(ROOT))
    except ValueError:
        return f"retained-snapshot/{manifest.get('git_sha') or 'unknown'}"


def gate_problem(
    manifest: dict[str, Any], row: dict[str, Any], checks: list[dict[str, Any]]
) -> tuple[bool, str | None]:
    """Whether the gate is required, and why it is not discharged by executable checks.

    An active or closed project's `[project].gate` is prose; `gate_checks` names the check ids
    that discharge it. Each id must resolve to a check in the same manifest, and that check
    must have run and passed in this verdict. A gate with no `gate_checks` names no executable
    checks and therefore fails.
    """
    if str(row.get("status")) not in OPEN_PROJECT_STATES:
        return False, None
    declared = manifest.get("project", {})
    gate_checks = declared.get("gate_checks")
    if not isinstance(gate_checks, list) or not gate_checks:
        return True, "the gate names no executable checks"
    declared_ids = {str(check.get("id")) for check in manifest.get("check", [])}
    ran = {str(record.get("id")): record for record in checks}
    problems: list[str] = []
    for raw in gate_checks:
        identifier = str(raw)
        if identifier not in declared_ids:
            problems.append(f"the gate check {identifier!r} resolves to no check in the manifest")
        elif identifier not in ran:
            problems.append(f"the gate check {identifier!r} did not run")
        elif ran[identifier].get("result") != "pass":
            problems.append(f"the gate check {identifier!r} did not pass")
    if problems:
        return True, "; ".join(problems)
    return True, None


def missing_project_evidence(
    key: str,
    snapshot: "Snapshot",
    snapshot_dir: Path,
    manifest_path: Path,
    evidence_dir: Path,
    kind_filter: str,
) -> dict[str, Any]:
    """A declared project with no snapshot row is a red project, not a stopped board.

    `--all` must reach every manifest: one absent project row (a project created on main but
    not yet in the restored copy) previously raised out of `Snapshot.project` and ended the
    whole run, silently dropping every manifest after it. The board records the miss as a red
    evidence row and continues, so the count of reds is the truth and no project disappears.
    """
    detail = f"the snapshot has no project {key!r}"
    checks = [
        {
            "id": f"{key}-project",
            "check": None,
            "kind": "snapshot",
            "severity": "P0",
            "description": "the snapshot carries the project",
            "result": "fail",
            "detail": detail,
        }
    ]
    evidence: dict[str, Any] = {
        "schema": "project-acceptance/v1",
        "project": key,
        "name": None,
        "gate": None,
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "snapshot": {
            "path": snapshot_label(snapshot_dir, snapshot.manifest),
            "git_sha": snapshot.manifest.get("git_sha"),
            "generated_at": snapshot.manifest.get("generated_at"),
        },
        "manifest": str(manifest_path.relative_to(ROOT))
        if manifest_path.is_relative_to(ROOT)
        else str(manifest_path),
        "kind": kind_filter,
        "checks": checks,
        "failures": [f"{key}-project (P0): {detail}"],
        "warnings": [],
        "verdict": "red",
    }
    evidence_dir.mkdir(parents=True, exist_ok=True)
    (evidence_dir / f"{key}.json").write_text(
        json.dumps(evidence, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    return evidence


# ── behavioural evidence classification and paperwork refusal (U3.1) ─────────────────────

_GATE_BINDING_CACHE: dict[str, bool] = {}


def _gate_script_is_behavioural(command: str) -> bool:
    """Whether the command invokes a `scripts/check-*-gate.py` whose binding names tests."""
    try:
        script = gate_evidence.gate_script_from_command(ROOT, command)
    except Exception:
        return False
    if script is None:
        return False
    cache_key = str(Path(script).resolve())
    if cache_key in _GATE_BINDING_CACHE:
        return _GATE_BINDING_CACHE[cache_key]
    try:
        binding = gate_evidence.binding_from_script(ROOT, script)
    except Exception:
        _GATE_BINDING_CACHE[cache_key] = False
        return False
    filters = binding.get("filters") if isinstance(binding, dict) else None
    result = isinstance(filters, list) and bool(filters)
    _GATE_BINDING_CACHE[cache_key] = result
    return result


_SHELL_PREFIX_KEYWORDS = frozenset(
    {"if", "then", "else", "elif", "fi", "do", "done", "!", "{", "}", "case", "esac",
     "while", "for", "until"}
)
_ENV_ASSIGN_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*=")
_HARNESS_PATH_RE = re.compile(r"^(?:\./)?scripts/ci/tests/[A-Za-z0-9_.-]+\.sh$")
_GATE_SCRIPT_PATH_RE = re.compile(r"^(?:\./)?scripts/check-[A-Za-z0-9_.-]+-gate\.py$")


def _command_segments(command: str) -> list[list[str]]:
    """Simple commands of a shell command line, with leading keywords/env assignments removed."""
    segments: list[list[str]] = []
    for raw in re.split(r"\n|;|&&|\|\||\|", str(command or "")):
        text = raw.strip()
        if not text:
            continue
        try:
            tokens = shlex.split(text, posix=True)
        except ValueError:
            tokens = text.split()
        while tokens and (
            tokens[0] in _SHELL_PREFIX_KEYWORDS or _ENV_ASSIGN_RE.match(tokens[0])
        ):
            tokens = tokens[1:]
        if tokens:
            segments.append(tokens)
    return segments


def _python_script_token(tokens: list[str]) -> tuple[str, list[str]]:
    """(script path, tail tokens) for a `python3 [-I ...] <script>` simple command, else ('', [])."""
    if not tokens:
        return "", []
    executable = Path(tokens[0]).name
    if executable not in ("python", "python3") and not re.fullmatch(
        r"python3\.\d+", executable
    ):
        return "", []
    rest = tokens[1:]
    index = 0
    while index < len(rest) and rest[index].startswith("-"):
        if rest[index] == "-c":
            return "", rest
        index += 1
    if index >= len(rest):
        return "", rest
    return rest[index], rest[index + 1 :]


def _segment_behavioural(tokens: list[str]) -> bool:
    """Whether one simple command actually invokes a behavioural runner/gate/CI pin."""
    if not tokens:
        return False
    executable = Path(tokens[0]).name
    rest = tokens[1:]
    if _HARNESS_PATH_RE.fullmatch(tokens[0]):
        return True
    if executable in ("bash", "sh"):
        return bool(rest and _HARNESS_PATH_RE.fullmatch(rest[0]))
    script, tail = _python_script_token(tokens)
    if script:
        if _HARNESS_PATH_RE.fullmatch(script):
            return True
        if script.rstrip("/") == "scripts/verify-project.py" and "--ci-evidence-pin" in tail:
            return True
        if _GATE_SCRIPT_PATH_RE.fullmatch(script):
            return _gate_script_is_behavioural(" ".join(tokens))
    if executable == "cargo" and rest and rest[0] in ("nextest", "test"):
        return True
    if executable in ("pytest", "playwright", "vitest"):
        return True
    if executable in ("npx", "bun") and rest and rest[0] in ("playwright", "test", "vitest"):
        return True
    if executable in ("node", "npm") and rest and rest[0] in ("--test", "test"):
        return True
    return False


def _segment_governance(tokens: list[str]) -> bool:
    script, _tail = _python_script_token(tokens)
    return script.rstrip("/") == "scripts/programme-record.py"


def command_evidence_class(command: str) -> str:
    """Classify a command check: behavioural | paperwork | governance | other.

    behavioural: a real execution binding at a command position — a CI evidence pin script,
    a test runner (`cargo nextest`, `pytest`, …), a `scripts/ci/tests/*.sh` harness, or a
    `scripts/check-*-gate.py` instrument whose binding names tests.
    paperwork: any remaining file-shape / file-existence command (reads a file and asserts
    existence, line count or needles): a token such as `pytest`, `--ci-evidence-pin` or a
    harness path appearing inside `grep`/`echo` is NOT an execution binding and is refused as
    paperwork. Page existence proves a page, not a behaviour.
    governance: a live-engine record query (`programme-record.py`).
    """
    text = str(command or "")
    segments = _command_segments(text)
    if any(_segment_behavioural(tokens) for tokens in segments):
        return "behavioural"
    if _FILE_SHAPE_RE.search(text):
        return "paperwork"
    if any(_segment_governance(tokens) for tokens in segments):
        return "governance"
    return "other"


def classify_manifest_check(check: dict[str, Any]) -> str:
    """The evidence class of one manifest check row."""
    kind = str(check.get("kind") or ("command" if "command" in check else "snapshot"))
    if kind == "command":
        return command_evidence_class(str(check.get("command") or ""))
    name = str(check.get("check") or "")
    if name in BEHAVIOURAL_SNAPSHOT_CHECKS:
        return "behavioural"
    if name in DOCUMENT_SNAPSHOT_CHECKS:
        return "document"
    if name in CHECKS:
        return "governance"
    return "other"


def run_project(
    key: str,
    snapshot_dir: Path,
    manifest_path: Path,
    evidence_dir: Path,
    kind_filter: str = "all",
    quiet: bool = False,
    exclude: set[str] | None = None,
    merge_sha: str = "",
) -> dict[str, Any]:
    snapshot = Snapshot(snapshot_dir)
    row = snapshot.project(key)
    manifest = load_manifest(manifest_path)
    snapshot.acceptance_manifest = manifest
    snapshot.acceptance_manifest_path = manifest_path
    declared = manifest.get("project", {})
    if str(declared.get("key", key)) != key:
        fail(f"the manifest names {declared.get('key')!r}, not {key!r}")
    disallowed = manifest.get("allow") or []
    excluded = exclude or set()
    checks: list[dict[str, Any]] = []
    failures: list[str] = []
    warnings: list[str] = []
    # A `[[allow]]` block is refused as a finding, never applied: no deferral, waiver or
    # residual is a disposition for programme work (ADR 0012). The named check must execute.
    if disallowed:
        detail = (
            f"{len(disallowed)} [[allow]] block(s) in the manifest; programme work permits "
            "no allow — execute the check"
        )
        checks.append(
            {
                "id": "allow",
                "check": None,
                "kind": "manifest",
                "severity": "P0",
                "description": "no [[allow]] block is permitted in an acceptance manifest",
                "result": "fail",
                "detail": detail,
            }
        )
        failures.append(f"allow (P0): {detail}")
        if not quiet:
            print(f"FAIL  allow  {detail}")
    # An acceptance manifest that records open acceptance items cannot certify acceptance met:
    # the structured `[project].acceptance_open` declaration (when present) or legacy gate text
    # naming open items is a P0 finding, never a pass.
    claim_truth = load_claim_truth()
    open_acceptance = claim_truth.manifest_open_acceptance(manifest)
    if open_acceptance:
        detail = f"the acceptance manifest declares open acceptance: {open_acceptance[0]}"
        checks.append(
            {
                "id": "acceptance-open",
                "check": None,
                "kind": "manifest",
                "severity": "P0",
                "description": "the acceptance manifest declares no open acceptance items",
                "result": "fail",
                "detail": detail,
            }
        )
        failures.append(f"acceptance-open (P0): {detail}")
        if not quiet:
            print(f"FAIL  acceptance-open  {detail}")
    # An active project cannot gate on closure: the rework factory records no closure for a
    # project it keeps active, so such a manifest is unsatisfiable by construction (measured
    # 2026-11-24: 16 manifests, 15 red). A project that truly closes declares status = "closed".
    closure_gated = [
        str(check.get("id") or "?")
        for check in manifest.get("check", [])
        if str(check.get("check") or "") in {"closure_outputs", "closure_gate"}
    ]
    declared_status = next(
        (
            str(check.get("status") or "")
            for check in manifest.get("check", [])
            if str(check.get("check") or "") == "project"
        ),
        "",
    )
    # A closed project row must carry closure evidence: a published closure review with no
    # open items and a distinct-approver closure gate, and no planned/proposed measured status.
    # Manifests that declare a `project` check enforce the same rule inside `check_project`.
    closure_relevant = declared_status == "closed" or any(
        str(check.get("check") or "") in {"project", "closure_gate", "closure_outputs"}
        for check in manifest.get("check", [])
    )
    has_project_check = any(
        str(check.get("check") or "") == "project"
        for check in manifest.get("check", [])
    )
    if row.get("status") == "closed" and closure_relevant and not has_project_check:
        closure_problems = closure_truth_problems(snapshot, key, row)
        if closure_problems:
            detail = "; ".join(closure_problems)
            checks.append(
                {
                    "id": "closure-truth",
                    "check": None,
                    "kind": "snapshot",
                    "severity": "P0",
                    "description": "a closed project row needs a clean closure review and a distinct-approver closure gate",
                    "result": "fail",
                    "detail": detail,
                }
            )
            failures.append(f"closure-truth (P0): {detail}")
            if not quiet:
                print(f"FAIL  closure-truth  {detail}")
    if declared_status == "active" and closure_gated:
        detail = (
            "the manifest declares an active project but gates on "
            f"{', '.join(closure_gated)}; an active project records no closure — "
            'declare status = "closed" or drop the closure checks'
        )
        checks.append(
            {
                "id": "manifest-status",
                "check": None,
                "kind": "manifest",
                "severity": "P0",
                "description": "an active project does not gate on closure",
                "result": "fail",
                "detail": detail,
            }
        )
        failures.append(f"manifest-status (P0): {detail}")
        if not quiet:
            print(f"FAIL  manifest-status  {detail}")
    for index, check in enumerate(manifest.get("check", []), start=1):
        identifier = str(check.get("id") or f"check-{index}")
        name = str(check.get("check") or "")
        kind = str(check.get("kind") or ("command" if "command" in check else "snapshot"))
        if kind_filter != "all" and kind != kind_filter:
            continue
        if identifier in excluded or name in excluded:
            continue
        severity = str(check.get("severity") or "P0").upper()
        if severity not in SEVERITY:
            fail(f"{identifier}: severity must be one of {', '.join(SEVERITY)}")
        description = str(check.get("description") or "")
        record: dict[str, Any] = {
            "id": identifier,
            "check": name or None,
            "kind": kind,
            "severity": severity,
            "description": description,
        }
        if kind in ("command", "probe"):
            command = str(check.get("command") or "")
            if not command:
                fail(f"{identifier}: a command check needs `command`")
            ok, detail, exit_code, stdout, stderr = run_command(
                command, key, snapshot_dir, merge_sha
            )
            record.update(
                {"command": command, "exit": exit_code, "stdout": stdout, "stderr": stderr}
            )
            pin_evidence = parse_ci_evidence_pin_outputs(stdout)
            snapshot_manifest = snapshot.manifest if isinstance(snapshot.manifest, dict) else {}
            snapshot_sha = str(snapshot_manifest.get("git_sha") or "").strip()
            command_merge = merge_sha_from_command(command)
            if pin_evidence and command_merge and not _SHA1_RE.fullmatch(command_merge):
                ok = False
                detail = (
                    f"the manifest command names --merge-sha {command_merge!r}, which is not a "
                    "40-hex merge SHA"
                )
            elif pin_evidence and ok:
                # A manifest that names --merge-sha compares the pin against that merge SHA;
                # a manifest that names none keeps the snapshot/merge comparison.
                named_merge = command_merge or str(merge_sha or "").strip()
                expected_head = named_merge or snapshot_sha
                label = "merge SHA" if named_merge else "snapshot/merge SHA"
                mismatched = [
                    pinned
                    for pinned in pin_evidence
                    if expected_head
                    and str(pinned.get("commit") or "").strip() != expected_head
                ]
                if mismatched:
                    ok = False
                    detail = (
                        f"the CI evidence pin head {mismatched[0].get('commit') or 'no sha'} "
                        f"is not the {label} {expected_head}: CI evidence at another "
                        "commit does not prove this snapshot"
                    )
                else:
                    record["ci_evidence_pins"] = pin_evidence
                    if len(pin_evidence) == 1:
                        record["ci_evidence_pin"] = pin_evidence[0]
                    detail = "exit 0 — pinned CI evidence " + "; ".join(
                        f"{pinned.get('path')} run {pinned.get('run_id')} "
                        f"head {pinned.get('commit')} output_digest {pinned.get('output_digest')}"
                        for pinned in pin_evidence
                    )
            content = gate_evidence.content_block_for_command(
                ROOT,
                command,
                snapshot_revision=snapshot_manifest.get("git_sha"),
                snapshot_generated_at=snapshot_manifest.get("generated_at"),
                exit_code=exit_code,
                stdout=stdout,
                stderr=stderr,
                passed=ok,
            )
            if content is not None:
                record["content"] = content
        else:
            if kind != "snapshot":
                fail(f"{identifier}: kind must be snapshot, command or probe")
            if name not in CHECKS:
                fail(f"{identifier}: no shared check named {name!r}")
            ok, detail = CHECKS[name](snapshot, key, check)
        record["result"] = "pass" if ok else "fail"
        record["detail"] = detail
        checks.append(record)
        if not ok:
            target = failures if severity in ("P0", "P1") else warnings
            target.append(f"{identifier} ({severity}): {detail}")
        if not quiet:
            print(f"{'PASS' if ok else 'FAIL'}  {identifier}  {detail}")
    # Behavioural acceptance (2026-12-25 remediation U3.1): a gate is discharged only by
    # behavioural evidence, never by file-shape/file-existence paperwork; a behavioural manifest
    # carries a scope_coverage check. A document-only deliverable says so explicitly with
    # `evidence_class = "document"`.
    evidence_class = str(declared.get("evidence_class") or "").strip().lower()
    document_only = evidence_class in DOCUMENT_EVIDENCE_CLASSES
    manifest_checks = manifest.get("check", []) or []
    check_by_id: dict[str, dict[str, Any]] = {}
    for index, check in enumerate(manifest_checks, start=1):
        identifier = str(check.get("id") or f"check-{index}")
        check_by_id[identifier] = check
    gate_ids = [str(item) for item in (declared.get("gate_checks") or [])]

    def manifest_finding(identifier: str, description: str, detail: str) -> None:
        checks.append(
            {
                "id": identifier,
                "check": None,
                "kind": "manifest",
                "severity": "P0",
                "description": description,
                "result": "fail",
                "detail": detail,
            }
        )
        failures.append(f"{identifier} (P0): {detail}")
        if not quiet:
            print(f"FAIL  {identifier}  {detail}")

    if evidence_class and evidence_class not in VALID_EVIDENCE_CLASSES:
        manifest_finding(
            "evidence-class",
            "evidence_class is behavioural or document",
            f"evidence_class {evidence_class!r} is not a recognised value; only "
            "'document' is the explicit non-behavioural allowance and 'behavioural' is the "
            "strict gate standard",
        )

    if not document_only:
        paper_ids = [
            identifier
            for identifier in gate_ids
            if identifier in check_by_id
            and classify_manifest_check(check_by_id[identifier]) == "paperwork"
        ]
        if paper_ids:
            manifest_finding(
                "paperwork",
                "no file-shape or file-existence check discharges a behavioural gate",
                "gate check(s) "
                + ", ".join(paper_ids)
                + " are file-shape/file-existence checks: page existence proves a page, not a "
                "behaviour; declare evidence_class = \"document\" for a document-only "
                "deliverable or replace them with behavioural evidence",
            )
            # The paper check is not behavioural evidence: its row cannot stay pass and
            # discharge the gate through gate_problem.
            paper_detail = (
                "file-shape/file-existence check is not behavioural evidence: "
                "page existence proves a page, not a behaviour"
            )
            for record in checks:
                if record.get("id") in paper_ids and record.get("result") == "pass":
                    record["result"] = "fail"
                    record["detail"] = paper_detail
                    failures.append(
                        f"{record.get('id')} (P0): {paper_detail}"
                    )
                    if not quiet:
                        print(f"FAIL  {record.get('id')}  {paper_detail}")
        behavioural_ids = [
            identifier
            for identifier in gate_ids
            if identifier in check_by_id
            and classify_manifest_check(check_by_id[identifier]) == "behavioural"
        ]
        if not behavioural_ids:
            manifest_finding(
                "not-behavioural",
                "the gate is discharged by behavioural evidence",
                "the gate is discharged by no behavioural check (a scenario run keyed by "
                "@verify id, a live-probe receipt for a live surface, CI evidence pinned to the "
                "merge SHA, or a content-bound test gate)"
                + (
                    ""
                    if evidence_class
                    else '; declare evidence_class = "document" for a document-only deliverable'
                ),
            )
        # scope_coverage is mandatory for every behavioural gate (only evidence_class =
        # "document" is exempt; T15 is the one explicit, tested exception below).
        scope_ids = [
            str(check.get("id") or "")
            for check in manifest_checks
            if str(check.get("check") or "") == "scope_coverage"
        ]
        if not scope_ids:
            exception = SCOPE_COVERAGE_EXCEPTIONS.get(key)
            if exception:
                checks.append(
                    {
                        "id": "scope-coverage-exception",
                        "check": None,
                        "kind": "manifest",
                        "severity": "P0",
                        "description": "the one explicit, recorded scope_coverage exception",
                        "result": "pass",
                        "detail": f"scope_coverage exception for {key}: {exception}",
                    }
                )
                if not quiet:
                    print(f"PASS  scope-coverage-exception  scope_coverage exception for {key}")
            else:
                manifest_finding(
                    "scope-coverage-missing",
                    "a behavioural gate carries a scope_coverage check",
                    "every behavioural gate requires a scope_coverage check in the manifest "
                    "and in gate_checks: every baseline requirement/output/benefit maps to a "
                    "@verify scenario and every scenario has a passing keyed run",
                )
        elif not any(identifier in gate_ids for identifier in scope_ids):
            manifest_finding(
                "scope-coverage-missing",
                "a behavioural gate carries a scope_coverage check",
                f"the scope_coverage check ({', '.join(scope_ids)}) is not listed in "
                "gate_checks, so the gate is not discharged by scope coverage",
            )
    required, gate_detail = gate_problem(manifest, row, checks)
    if required and gate_detail:
        checks.append(
            {
                "id": "gate",
                "check": None,
                "kind": "manifest",
                "severity": "P0",
                "description": "the declared gate is discharged by executable checks",
                "result": "fail",
                "detail": gate_detail,
            }
        )
        failures.append(f"gate (P0): {gate_detail}")
        if not quiet:
            print(f"FAIL  gate  {gate_detail}")
    elif required:
        discharged = ", ".join(str(item) for item in declared.get("gate_checks") or [])
        checks.append(
            {
                "id": "gate",
                "check": None,
                "kind": "manifest",
                "severity": "P0",
                "description": "the declared gate is discharged by executable checks",
                "result": "pass",
                "detail": f"gate discharged by executable checks: {discharged}",
            }
        )
    verdict = "red" if failures else "green"
    if row.get("status") == "closed" and verdict == "red":
        checks.append(
            {
                "id": "closed-on-red",
                "check": None,
                "kind": "snapshot",
                "severity": "P0",
                "description": "a closed project must not carry a red acceptance manifest",
                "result": "fail",
                "detail": "the project is closed while its manifest is red",
            }
        )
        failures.append("closed-on-red (P0): the project is closed on a red manifest")
    evidence = {
        "schema": "project-acceptance/v1",
        "project": key,
        "name": declared.get("name"),
        "gate": declared.get("gate"),
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "snapshot": {
            "path": snapshot_label(snapshot_dir, snapshot.manifest),
            "git_sha": snapshot.manifest.get("git_sha"),
            "generated_at": snapshot.manifest.get("generated_at"),
        },
        "manifest": str(manifest_path.relative_to(ROOT)) if manifest_path.is_relative_to(ROOT) else str(manifest_path),
        "kind": kind_filter,
        "checks": checks,
        "failures": failures,
        "warnings": warnings,
        "verdict": verdict,
    }
    evidence_dir.mkdir(parents=True, exist_ok=True)
    (evidence_dir / f"{key}.json").write_text(
        json.dumps(evidence, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    return evidence


def self_test() -> int:
    # A placeholder is a token, never a substring: `n/?a` inside `tenant` is an ordinary word,
    # and flagging it refused a real demo credit carrying `the_tenant_policy_sets_the_quorum`
    # (measured 2026-11-24).
    if PLACEHOLDER.search("a destructive call on the tenant is refused"):
        raise AssertionError("PLACEHOLDER matches inside 'tenant'")
    if not PLACEHOLDER.search("TBD"):
        raise AssertionError("PLACEHOLDER misses a standalone TBD")

    failures: list[str] = []
    workdir = Path(tempfile.mkdtemp(prefix="verify-project-selftest-"))
    snapshot = workdir / "snapshot"
    (snapshot / "data").mkdir(parents=True)
    (snapshot / "docs").mkdir()

    # Status pins: a contradiction between the manifest pin and the measured row fails
    # unless an active, evidenced architecture_waiver records the deviation.
    def pin_snapshot(tag: str, status: str, waivers: list[dict[str, Any]]) -> Snapshot:
        base = workdir / f"pin-{tag}"
        (base / "data").mkdir(parents=True)
        (base / "docs").mkdir()
        (base / "data" / "programme.json").write_text(
            json.dumps(
                {"projects": [
                    {
                        "key": "TEST",
                        "id": "project-1",
                        "status": status,
                        "meta": {"measured_status": "built"},
                    }
                ]}
            )
        )
        (base / "data" / "architecture.json").write_text(
            json.dumps(
                {
                    "contracts": [],
                    "compliance_reviews": [
                        {"id": "rv-1", "project_id": "project-1", "level": "compliant"}
                    ],
                    "waivers": waivers,
                }
            )
        )
        # Clean closure evidence: the status pin proves status only, so a consistent `closed`
        # pin needs a published no-open-items closure review and a distinct-approver gate.
        (base / "data" / "work.json").write_text(
            json.dumps(
                {
                    "approvals": [
                        {
                            "id": "gate-close",
                            "project_id": "project-1",
                            "gate": "closure",
                            "status": "approved",
                            "requested_by": "u-requester",
                            "created_at": "2026-11-01T00:00:00+00:00",
                        }
                    ],
                    "approval_decisions": [
                        {
                            "approval_id": "gate-close",
                            "decision": "approve",
                            "approver_id": "u-approver",
                        }
                    ],
                }
            )
        )
        (base / "data" / "msp.json").write_text(json.dumps({}))
        (base / "data" / "artefacts.json").write_text(json.dumps({"documents": []}))
        (base / "data" / "manifest.json").write_text(json.dumps({"git_sha": "self-test"}))
        (base / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = "
            + json.dumps(
                {
                    "outputs": [
                        {
                            "id": "out-review",
                            "category": "closure-review",
                            "project_key": "TEST",
                            "project_id": "project-1",
                            "title": "Closure review",
                            "published_at": "2026-11-02T00:00:00+00:00",
                            "path": "docs/output-review.html",
                        }
                    ]
                }
            )
            + ";\n"
        )
        (base / "docs" / "output-review.html").write_text(
            '<main><h2>Open items</h2><p>None.</p>'
            "<h2>Decision</h2><p>Close the project.</p></main>",
            encoding="utf-8",
        )
        return Snapshot(base / "data")

    def arch_waiver(**overrides: Any) -> dict[str, Any]:
        waiver: dict[str, Any] = {
            "id": "w-pin",
            "review_id": "rv-1",
            "kind": "architecture_waiver",
            "status": "active",
            "owner_user_id": "u-owner",
            "reason": "pin deviation accepted for this period",
            "reassessment_at": "2099-01-01T00:00:00+00:00",
        }
        waiver.update(overrides)
        return {key: value for key, value in waiver.items() if value is not None}

    pin_cases: list[tuple[str, Snapshot, str, bool, str]] = [
        ("stale-no-waiver", pin_snapshot("stale-none", "closed", []), "active", False,
         "architecture_waiver"),
        ("stale-architecture-waiver",
         pin_snapshot("stale-arch", "closed", [arch_waiver()]), "active", True, ""),
        ("stale-live-waiver-without-kind",
         pin_snapshot("stale-live", "closed", [arch_waiver(kind=None)]),
         "active", True, ""),
        ("stale-programme-waiver",
         pin_snapshot("stale-prog", "closed", [arch_waiver(kind="programme")]),
         "active", False, "architecture_waiver"),
        ("stale-waiver-type-programme",
         pin_snapshot(
             "stale-progtype", "closed",
             [arch_waiver(kind=None, waiver_type="programme")],
         ),
         "active", False, "architecture_waiver"),
        ("stale-expired-status",
         pin_snapshot("stale-expired", "closed", [arch_waiver(status="expired")]),
         "active", False, "architecture_waiver"),
        ("stale-past-reassessment",
         pin_snapshot("stale-past", "closed",
                      [arch_waiver(reassessment_at="2020-01-01T00:00:00+00:00")]),
         "active", False, "architecture_waiver"),
        ("stale-waiver-without-owner",
         pin_snapshot("stale-noowner", "closed", [arch_waiver(owner_user_id="")]),
         "active", False, "architecture_waiver"),
        ("stale-waiver-without-reason",
         pin_snapshot("stale-noreason", "closed", [arch_waiver(reason="  ")]),
         "active", False, "architecture_waiver"),
        ("closed-pin-active-row",
         pin_snapshot("closed-pin", "active", []), "closed", False, "architecture_waiver"),
        ("consistent-active",
         pin_snapshot("consistent-active", "active", []), "active", True, ""),
        ("consistent-closed",
         pin_snapshot("consistent-closed", "closed", []), "closed", True, ""),
    ]
    for name, case_snapshot, expected, expect_pass, needle in pin_cases:
        passed, detail = check_project(case_snapshot, "TEST", {"status": expected})
        if passed is not expect_pass:
            failures.append(
                f"status pin {name}: expected {'pass' if expect_pass else 'fail'}, got {detail}"
            )
        elif needle and needle not in detail:
            failures.append(f"status pin {name}: detail does not name {needle!r}: {detail}")

    (snapshot / "data" / "programme.json").write_text(
        json.dumps(
            {
                "projects": [
                    {
                        "key": "TEST",
                        "id": "project-1",
                        "programme_id": "prog-1",
                        "status": "closed",
                        "meta": {"closure_outputs": [], "tranche": 4},
                    }
                ]
            }
        )
    )
    (snapshot / "data" / "architecture.json").write_text(
        json.dumps({"contracts": [], "compliance_reviews": [], "waivers": []})
    )
    (snapshot / "data" / "work.json").write_text(
        json.dumps({"approvals": [], "approval_decisions": []})
    )
    (snapshot / "data" / "msp.json").write_text(
        json.dumps(
            {
                "benefit_profiles": [
                    {
                        "id": "bp1",
                        "baseline": {
                            "value": 5,
                            "unit": "decisions/week",
                            "measured_at": "2026-11-01",
                            "method": "action ledger count",
                            "evidence": "o1",
                        },
                    }
                ],
                "tranches": [{"id": "tr-4", "number": 4, "state": "closed"}],
                "cadences": [
                    {"id": "c-pi", "programme_id": "prog-1", "kind": "pi",
                     "period": "PI-2027.1", "meta": {"tranche_id": "tr-4"}},
                    {"id": "c-ref", "programme_id": "prog-1", "kind": "refinement",
                     "period": "PI-2027.1", "meta": {"tranche_id": "tr-4"}},
                    {"id": "c-demo", "programme_id": "prog-1", "kind": "demo",
                     "period": "PI-2027.1", "meta": {"tranche_id": "tr-4"}},
                    {"id": "c-retro", "programme_id": "prog-1", "kind": "retro",
                     "period": "PI-2027.1", "meta": {"tranche_id": "tr-4"}},
                ],
                "wbs_nodes": [
                    {"id": "w1", "project_id": "project-1", "kind": "deliverable",
                     "status": "accepted", "business_value": 5, "time_criticality": 3,
                     "risk_reduction": 2, "job_size": 2}
                ],
                "demo_credits": [
                    {"id": "dc1", "cadence_id": "c-demo", "deliverable_id": "w1",
                     "evidence": ["manifest-run"]}
                ],
                "lessons": [
                    {"id": "l1", "cadence_id": "c-retro",
                     "statement": "the plan preceded the demo",
                     "evidence": ["manifest-run"]}
                ],
            }
        )
    )
    (snapshot / "data" / "artefacts.json").write_text(json.dumps({"documents": []}))
    (snapshot / "data" / "manifest.json").write_text(
        json.dumps({"git_sha": "self-test", "generated_at": "2026-11-21T00:00:00Z"})
    )
    (snapshot / "docs" / "outputs.js").write_text(
        "window.CONVEYOR_OUTPUTS = "
        + json.dumps(
            {
                "schema": "v1",
                "outputs": [
                    {"id": "o1", "project_key": "P0", "category": "pi-plan",
                     "title": "PI plan — tranche 4", "unit": "tranche-4",
                     "published_at": "2026-11-01T00:00:00+00:00"},
                    {"id": "o2", "project_key": "P0", "category": "pi-objectives",
                     "title": "PI objectives — tranche 4", "unit": "tranche-4",
                     "published_at": "2026-11-01T00:00:00+00:00"},
                ],
            }
        )
        + ";\n"
    )
    manifest = workdir / "TEST.toml"
    manifest.write_text(
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test project"
gate = "a closed project has published closure outputs"
gate_checks = ["project", "outputs"]

[[check]]
id = "project"
check = "project"
severity = "P0"

[[check]]
id = "outputs"
check = "closure_outputs"
severity = "P0"
"""
    )

    red = run_project(
        "TEST", snapshot / "data", manifest, workdir / "evidence", quiet=True
    )
    if red["verdict"] != "red":
        failures.append("a closed project with no closure outputs was not red")
    if not any(row.get("id") == "closed-on-red" for row in red["checks"]):
        failures.append("the closed-on-red finding was not recorded")

    # A [[allow]] is refused as a finding, never applied: the failing check stays red and the
    # refusal is visible in the evidence.
    allow_manifest = workdir / "TEST-allow.toml"
    allow_manifest.write_text(
        manifest.read_text()
        + """
[[allow]]
check = "outputs"
reason = "self-test residual"
owner = "programme owner"
issue = "U6"
expires = "2027-02-18"
"""
    )
    refused = run_project(
        "TEST", snapshot / "data", allow_manifest, workdir / "evidence", quiet=True
    )
    if refused["verdict"] != "red":
        failures.append("an [[allow]] block cleared the verdict")
    if not any(
        row.get("id") == "allow" and row.get("result") == "fail"
        for row in refused["checks"]
    ):
        failures.append("the refused [[allow]] block was not recorded as a finding")

    # An active project that gates on closure is refused as a manifest error: the factory never
    # records a closure for a project it keeps active, so such a manifest is unsatisfiable.
    active_manifest = workdir / "TEST-active-closure.toml"
    active_manifest.write_text(
        manifest.read_text().replace(
            '[[check]]\nid = "project"\ncheck = "project"',
            '[[check]]\nid = "project"\ncheck = "project"\nstatus = "active"',
        )
    )
    active_refused = run_project(
        "TEST", snapshot / "data", active_manifest, workdir / "evidence", quiet=True
    )
    if active_refused["verdict"] != "red":
        failures.append("an active manifest gating on closure cleared the verdict")
    if not any(
        row.get("id") == "manifest-status" and row.get("result") == "fail"
        for row in active_refused["checks"]
    ):
        failures.append("the active/closure contradiction was not recorded as a finding")

    # The gate contract: an active or closed project's gate is discharged only by named
    # checks in the same manifest that run and pass.
    def gate_case(name: str, body: str, expect_green: bool, detail: str) -> None:
        path = workdir / f"TEST-gate-{name}.toml"
        path.write_text(body)
        result = run_project(
            "TEST", snapshot / "data", path, workdir / f"evidence-gate-{name}", quiet=True
        )
        if (result["verdict"] == "green") != expect_green:
            failures.append(
                f"gate case {name}: verdict {result['verdict']}, "
                f"expected {'green' if expect_green else 'red'}"
            )
        if detail and not any(
            detail in str(row.get("detail") or "") for row in result["checks"]
        ):
            failures.append(f"gate case {name}: no check detail names {detail!r}")

    gate_case(
        "missing",
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test gate missing"
gate = "a gate with no executable checks"

[[check]]
id = "project"
check = "project"
severity = "P0"
""",
        False,
        "the gate names no executable checks",
    )
    gate_case(
        "unknown",
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test gate unknown"
gate = "a gate naming a check that does not exist"
gate_checks = ["missing-check"]

[[check]]
id = "project"
check = "project"
severity = "P0"
""",
        False,
        "resolves to no check in the manifest",
    )
    gate_case(
        "passing",
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test gate passing"
gate = "a gate discharged by one executable check"
gate_checks = ["ok"]

[[check]]
id = "ok"
kind = "command"
command = "python3 -c 'import sys; sys.exit(0)'"
severity = "P0"
""",
        True,
        "gate discharged by executable checks: ok",
    )
    gate_case(
        "failing",
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test gate failing"
gate = "a gate whose check fails"
gate_checks = ["bad"]

[[check]]
id = "bad"
kind = "command"
command = "python3 -c 'import sys; sys.exit(3)'"
severity = "P0"
""",
        False,
        "did not pass",
    )

    command_manifest = workdir / "TEST-command.toml"
    command_manifest.write_text(
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test project"
gate = "a command check"
gate_checks = ["ok"]

[[check]]
id = "ok"
kind = "command"
command = "python3 -c 'import os,sys; sys.exit(0 if os.environ.get(\\"VERIFY_PROJECT\\") == \\"TEST\\" else 1)'"
severity = "P0"

[[check]]
id = "bad"
kind = "command"
command = "python3 -c 'import sys; sys.exit(3)'"
severity = "P2"
"""
    )
    commands = run_project(
        "TEST", snapshot / "data", command_manifest, workdir / "evidence", quiet=True
    )
    if commands["verdict"] != "green":
        failures.append("a failing P2 command made the verdict red")
    if not commands["warnings"]:
        failures.append("the failing P2 command was not recorded as a warning")
    bad = [row for row in commands["checks"] if row["id"] == "bad"]
    if not bad or bad[0]["exit"] != 3:
        failures.append("the failing command's exit was not captured")

    # ── the SAFe checks: one green case and one red case per control ──────────────────
    safe_manifest = workdir / "TEST-safe.toml"
    safe_manifest.write_text(
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test SAFe"
gate = "the SAFe cadence, plan, demo and retro"
gate_checks = ["pi-cadence", "benefit-baseline", "wsjf", "demo", "lessons", "pi-plan", "pi-objectives"]

[[check]]
id = "pi-cadence"
check = "pi_cadence"
severity = "P0"

[[check]]
id = "benefit-baseline"
check = "benefit_baseline"
severity = "P0"

[[check]]
id = "wsjf"
check = "wsjf"
severity = "P0"

[[check]]
id = "demo"
check = "demo_credits"
severity = "P0"

[[check]]
id = "lessons"
check = "lessons"
severity = "P0"

[[check]]
id = "pi-plan"
check = "pi_plan"
severity = "P0"

[[check]]
id = "pi-objectives"
check = "pi_objectives"
severity = "P0"
"""
    )
    base_msp = json.loads((snapshot / "data" / "msp.json").read_text())
    base_outputs = json.loads(
        (snapshot / "docs" / "outputs.js").read_text().split("=", 1)[1].strip().rstrip(";")
    )["outputs"]

    def safe_case(name: str, msp: dict, outputs: list, expect_green: bool) -> None:
        case = workdir / f"safe-{name}"
        (case / "data").mkdir(parents=True)
        (case / "docs").mkdir()
        for filename in (
            "programme.json", "architecture.json", "work.json", "artefacts.json",
            "manifest.json",
        ):
            shutil.copy(snapshot / "data" / filename, case / "data" / filename)
        (case / "data" / "msp.json").write_text(json.dumps(msp))
        (case / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = "
            + json.dumps({"schema": "v1", "outputs": outputs})
            + ";\n"
        )
        result = run_project(
            "TEST", case / "data", safe_manifest, workdir / f"evidence-{name}", quiet=True
        )
        if (result["verdict"] == "green") != expect_green:
            failures.append(
                f"SAFe case {name}: verdict {result['verdict']}, "
                f"expected {'green' if expect_green else 'red'}"
            )

    safe_case("ok", base_msp, base_outputs, True)
    zero_baseline = copy.deepcopy(base_msp)
    zero_baseline["benefit_profiles"][0]["baseline"]["value"] = 0
    safe_case("zero-baseline", zero_baseline, copy.deepcopy(base_outputs), True)

    def mutate(name: str, change) -> None:
        msp = copy.deepcopy(base_msp)
        outputs = copy.deepcopy(base_outputs)
        change(msp, outputs)
        safe_case(name, msp, outputs, False)

    mutate(
        "no-pi-cadence",
        lambda m, o: m.__setitem__("cadences", [c for c in m["cadences"] if c["id"] != "c-pi"]),
    )
    mutate(
        "no-refinement",
        lambda m, o: m.__setitem__("cadences", [c for c in m["cadences"] if c["id"] != "c-ref"]),
    )
    mutate(
        "zero-wsjf",
        lambda m, o: m["wbs_nodes"][0].update(
            {"business_value": 0, "time_criticality": 0, "risk_reduction": 0}
        ),
    )
    mutate("no-credit", lambda m, o: m.__setitem__("demo_credits", []))
    mutate("no-lesson", lambda m, o: m.__setitem__("lessons", []))
    mutate(
        "no-plan",
        lambda m, o: o.__setitem__(
            slice(None), [row for row in o if row["category"] != "pi-plan"]
        ),
    )
    mutate(
        "no-objectives",
        lambda m, o: o.__setitem__(
            slice(None), [row for row in o if row["category"] != "pi-objectives"]
        ),
    )

    # ── the tightened manifest rules: each crafted case greens under the old rule and reds now ─
    mutate(
        "benefit-string-baseline",
        lambda m, o: m["benefit_profiles"][0].__setitem__(
            "baseline", "five decisions a week, counted from the action ledger"
        ),
    )
    mutate(
        "wsjf-missing-input",
        lambda m, o: m["wbs_nodes"][0].pop("risk_reduction"),
    )
    mutate(
        "credit-placeholder-evidence",
        lambda m, o: m["demo_credits"][0].__setitem__("evidence", "TBD"),
    )

    def draft_other_tranche(msp, outputs) -> None:
        plan = next(row for row in outputs if row["category"] == "pi-plan")
        plan["title"] = "PI plan — tranche 40"
        plan["unit"] = "tranche-40"
        plan.pop("published_at", None)

    mutate("pi-plan-draft-tranche-40", draft_other_tranche)

    # product_findings reads a derived register; craft the register directly so the rule is
    # tested at its exact shapes without building one from the synthetic snapshot.
    product_manifest = workdir / "TEST-product.toml"
    product_manifest.write_text(
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test product findings"
gate = "no open P0 product finding remains for the project"
gate_checks = ["product"]

[[check]]
id = "product"
check = "product_findings"
severity = "P0"
"""
    )

    def product_case(name: str, register: Any, expect_green: bool) -> None:
        original = globals()["rework_register"]
        globals()["rework_register"] = lambda snapshot: (copy.deepcopy(register), None)
        try:
            result = run_project(
                "TEST", snapshot / "data", product_manifest,
                workdir / f"evidence-product-{name}", quiet=True,
            )
        finally:
            globals()["rework_register"] = original
        if (result["verdict"] == "green") != expect_green:
            failures.append(
                f"product case {name}: verdict {result['verdict']}, "
                f"expected {'green' if expect_green else 'red'}"
            )

    product_case(
        "ok",
        {
            "packages": [
                {"key": "p1", "status": "open", "severity": "P1", "owner_project": "TEST"},
                {"key": "p2", "status": "open", "severity": "P0", "owner_project": "OTHER"},
            ]
        },
        True,
    )
    product_case("no-packages", {}, False)
    product_case(
        "suppressed-p0",
        {
            "packages": [
                {"key": "p1", "status": "suppressed", "severity": "P0", "owner_project": "TEST"}
            ]
        },
        False,
    )

    # ── the hardened rules: every crafted case passes under the old rule and fails now ─
    hardening_manifest = workdir / "TEST-hardening.toml"
    hardening_manifest.write_text(
        """
[project]
key = "TEST"
evidence_class = "document"
name = "Self-test hardening"
gate = "each check proves its TOML description"
gate_checks = ["baseline", "contract", "review", "closure-gate", "lessons"]

[[check]]
id = "baseline"
check = "project_baseline"
severity = "P0"
require_approved = true

[[check]]
id = "contract"
check = "contract"
severity = "P0"

[[check]]
id = "review"
check = "review"
severity = "P0"

[[check]]
id = "closure-gate"
check = "closure_gate"
severity = "P0"

[[check]]
id = "lessons"
check = "lessons"
severity = "P0"
"""
    )
    hard_arch = {
        "contracts": [
            {"id": "ct-live", "project_id": "project-1", "status": "live",
             "kind": "delivery_contract",
             "approval_id": "ap-contract", "requested_by": "u-requester",
             "approved_by": "u-approver"},
            {"id": "ct-old", "project_id": "project-1", "status": "superseded",
             "kind": "delivery_contract",
             "approval_id": "ap-contract-old", "requested_by": "u-requester",
             "approved_by": "u-approver"},
        ],
        "compliance_reviews": [
            {"id": "rv-live", "project_id": "project-1", "contract_id": "ct-live",
             "level": "compliant", "evidence": {"delegation_ref": "o-review"}},
        ],
        "waivers": [],
    }
    hard_work = {
        "approvals": [
            {"id": "ap-contract", "project_id": "project-1", "gate": "architecture_board",
             "status": "approved", "requested_by": "u-requester",
             "meta": {"subject_kind": "contract", "subject_id": "ct-live"},
             "created_at": "2026-11-01T00:00:00+00:00"},
            {"id": "ap-contract-old", "project_id": "project-1", "gate": "contract",
             "status": "approved", "requested_by": "u-requester",
             "created_at": "2026-11-01T00:00:00+00:00"},
            {"id": "ap-close-1", "project_id": "project-1", "gate": "closure",
             "status": "approved", "requested_by": "u-requester",
             "created_at": "2026-11-02T00:00:00+00:00"},
        ],
        "approval_decisions": [
            {"approval_id": "ap-contract", "decision": "approve",
             "approver_id": "u-approver"},
            {"approval_id": "ap-contract-old", "decision": "approve",
             "approver_id": "u-approver"},
            {"approval_id": "ap-close-1", "decision": "approve",
             "approver_id": "u-approver"},
        ],
    }
    hard_msp = copy.deepcopy(base_msp)
    hard_msp["project_baselines"] = [
        {"id": "b1", "project_id": "project-1", "kind": "scope",
         "taken_by": "u-taker", "approved_by": "u-approver",
         "snapshot": {"frozen": True}}
    ]
    hard_outputs = copy.deepcopy(base_outputs) + [
        {"id": "o-review", "project_key": "P0", "category": "closure-review",
         "title": "close review", "unit": "tranche-4",
         "published_at": "2026-11-01T00:00:00+00:00"},
        # The closed TEST row's clean closure review (status alone does not prove closure).
        {"id": "o-close-review", "project_key": "TEST", "project_id": "project-1",
         "category": "closure-review", "title": "TEST closure review", "unit": "tranche-4",
         "published_at": "2026-11-01T00:00:00+00:00",
         "path": "docs/output-o-close-review.html"},
    ]

    def hardening_case(name: str, change, expect_green: bool) -> None:
        case = workdir / f"hardening-{name}"
        (case / "data").mkdir(parents=True)
        (case / "docs").mkdir()
        for filename in ("programme.json", "artefacts.json", "manifest.json"):
            shutil.copy(snapshot / "data" / filename, case / "data" / filename)
        arch = copy.deepcopy(hard_arch)
        work = copy.deepcopy(hard_work)
        msp = copy.deepcopy(hard_msp)
        outputs = copy.deepcopy(hard_outputs)
        change(arch, work, msp, outputs)
        (case / "data" / "architecture.json").write_text(json.dumps(arch))
        (case / "data" / "work.json").write_text(json.dumps(work))
        (case / "data" / "msp.json").write_text(json.dumps(msp))
        (case / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = "
            + json.dumps({"schema": "v1", "outputs": outputs})
            + ";\n"
        )
        (case / "docs" / "output-o-close-review.html").write_text(
            '<main><h2>Open items</h2><p>None.</p>'
            "<h2>Decision</h2><p>Close on the recorded evidence.</p></main>",
            encoding="utf-8",
        )
        result = run_project(
            "TEST", case / "data", hardening_manifest,
            workdir / f"evidence-hardening-{name}", quiet=True,
        )
        if (result["verdict"] == "green") != expect_green:
            failures.append(
                f"hardening case {name}: verdict {result['verdict']}, "
                f"expected {'green' if expect_green else 'red'}"
            )

    hardening_case("ok", lambda a, w, m, o: None, True)
    hardening_case(
        "baseline-self-approved",
        lambda a, w, m, o: m["project_baselines"][0].update({"approved_by": "u-taker"}),
        False,
    )
    # A board decision is an approved approval row about THIS contract; a decision row is not
    # written by decide_board_tx. The red cases are a decision about another subject and a
    # contract whose approver is its requester.
    hardening_case(
        "contract-wrong-subject",
        lambda a, w, m, o: w["approvals"][0]["meta"].__setitem__("subject_id", "ct-other"),
        False,
    )
    hardening_case(
        "contract-self-approved",
        lambda a, w, m, o: a["contracts"][0].__setitem__("approved_by", "u-requester"),
        False,
    )
    hardening_case(
        "review-non-conformant",
        lambda a, w, m, o: a["compliance_reviews"][0].update({"level": "non_conformant"}),
        False,
    )

    def review_with_waiver(kind: str):
        def mutate(arch, work, msp, outputs) -> None:
            arch["compliance_reviews"][0]["level"] = "non_conformant"
            arch["waivers"].append(
                {
                    "id": f"w-{kind}",
                    "review_id": "rv-live",
                    "kind": kind,
                    "status": "active",
                    "owner_user_id": "u-owner",
                    "reason": "self-test",
                    "reassessment_at": "2099-01-01T00:00:00+00:00",
                }
            )

        return mutate

    # Only an architecture_waiver on the compliance review may suppress a non-conformant
    # verdict; a programme waiver never does (ADR 0012).
    hardening_case(
        "review-architecture-waiver", review_with_waiver("architecture_waiver"), True
    )
    hardening_case("review-programme-waiver", review_with_waiver("programme"), False)
    hardening_case(
        "review-superseded-contract",
        lambda a, w, m, o: a["compliance_reviews"][0].update({"contract_id": "ct-old"}),
        False,
    )

    def closure_latest_self_approved(arch, work, msp, outputs) -> None:
        work["approvals"].append(
            {"id": "ap-close-2", "project_id": "project-1", "gate": "closure",
             "status": "approved", "requested_by": "u-requester",
             "created_at": "2026-11-03T00:00:00+00:00"}
        )
        work["approval_decisions"].append(
            {"approval_id": "ap-close-2", "decision": "approve",
             "approver_id": "u-requester"}
        )

    hardening_case("closure-latest-self-approved", closure_latest_self_approved, False)
    hardening_case(
        "lesson-without-evidence",
        lambda a, w, m, o: m["lessons"][0].update({"evidence": []}),
        False,
    )

    # ── the four programme-level checks ────────────────────────────────────────────────
    # Each runs on a crafted snapshot and a crafted register; every case is one property that
    # must green under the right record and red under the wrong one.
    global _REWORK_CACHE, _REWORK_ERROR
    saved_cache, saved_error = _REWORK_CACHE, _REWORK_ERROR

    def extra_snapshot(tag: str, **parts: Any) -> Snapshot:
        base = workdir / f"extra-{tag}"
        (base / "data").mkdir(parents=True)
        (base / "docs").mkdir()
        project = {
            "key": "TEST",
            "id": "project-1",
            "status": "active",
            "meta": {"closure_outputs": parts.get("closure_outputs", [])},
        }
        (base / "data" / "programme.json").write_text(json.dumps({"projects": [project]}))
        (base / "data" / "architecture.json").write_text(
            json.dumps({"contracts": [], "compliance_reviews": [], "waivers": []})
        )
        (base / "data" / "work.json").write_text(json.dumps(parts.get("work") or {}))
        (base / "data" / "msp.json").write_text(json.dumps(parts.get("msp") or {}))
        (base / "data" / "artefacts.json").write_text(json.dumps({"documents": []}))
        (base / "data" / "manifest.json").write_text(json.dumps({"git_sha": "self-test"}))
        outputs = parts.get("outputs") or []
        for output in outputs:
            if output.get("path"):
                target = base / str(output["path"])
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text("x")
        (base / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps({"outputs": outputs}) + ";\n"
        )
        return Snapshot(base / "data")

    def register_case(
        tag: str,
        packages: Any,
        check: Callable[..., tuple[bool, str]],
        expect: bool,
        *,
        msp: dict[str, Any] | None = None,
    ) -> None:
        global _REWORK_CACHE
        _REWORK_CACHE = {"packages": packages}
        snapshot_case = extra_snapshot(tag, msp=msp)
        ok, detail = check(snapshot_case, "TEST", {})
        if ok is not expect:
            failures.append(f"{tag}: expected {'pass' if expect else 'fail'}, got {detail}")

    def standard_package(key: str, severity: str, **fields: Any) -> dict[str, Any]:
        package = {
            "key": key,
            "standard": "PMP",
            "status": "open",
            "severity": severity,
            "owner_project": "TEST",
        }
        package.update(fields)
        return package

    register_case("standard-open", [standard_package("std-pmp-x", "P2")], check_artefact_standard, False)
    register_case(
        "standard-other-owner",
        [standard_package("std-pmp-x", "P0", owner_project="OTHER")],
        check_artefact_standard,
        True,
    )
    register_case(
        "standard-suppressed",
        [standard_package("std-pmp-x", "P0", status="suppressed")],
        check_artefact_standard,
        False,
    )
    _REWORK_CACHE = {"packages": None}
    ok, detail = check_artefact_standard(extra_snapshot("standard-missing"), "TEST", {})
    if ok:
        failures.append("a register without a packages array did not red the artefact-standard check")

    planned_msp = {"tranches": [{"number": 5, "state": "planned"}]}
    authorised_msp = {"tranches": [{"number": 5, "state": "authorised"}]}
    tranche_pkg = standard_package("mandatory_artefacts:tranche-5", "P1", scope="tranche-5")
    register_case(
        "standard-planned-tranche", [tranche_pkg], check_artefact_standard, True, msp=planned_msp
    )
    register_case(
        "standard-authorised-tranche",
        [tranche_pkg],
        check_artefact_standard,
        False,
        msp=authorised_msp,
    )
    register_case(
        "standard-unknown-tranche", [tranche_pkg], check_artefact_standard, False
    )
    register_case(
        "standard-project-scope-still-due",
        [standard_package(
            "mandatory_artefacts:TEST", "P1", scope="TEST", owner_project="OTHER",
        )],
        check_artefact_standard,
        False,
        msp=planned_msp,
    )
    register_case(
        "standard-tranche-gate-moved",
        [standard_package(
            "mandatory_artefacts:tranche-5", "P1",
            scope="tranche-5", owner_project="TEST", apply_to="OTHER",
        )],
        check_artefact_standard,
        True,
        msp=authorised_msp,
    )
    register_case(
        "standard-tranche-gate-acting",
        [standard_package(
            "mandatory_artefacts:tranche-5", "P1",
            scope="tranche-5", owner_project="OTHER", apply_to="TEST",
        )],
        check_artefact_standard,
        False,
        msp=authorised_msp,
    )
    register_case(
        "standard-programme-gate-acting",
        [standard_package(
            "std-pmp-programme", "P1",
            scope="programme", owner_project="TEST", apply_to="OTHER",
        )],
        check_artefact_standard,
        True,
    )
    register_case(
        "standard-project-scope-own-obligation",
        [standard_package(
            "mandatory_artefacts:TEST", "P1",
            scope="TEST", owner_project="OTHER", apply_to="OTHER",
        )],
        check_artefact_standard,
        False,
    )
    # The live defect this pins: the register writes owner_project as the standard's
    # accountable role (T9) and apply_to as the delivery track (PLATFORM); the subject is the
    # scope. Gating by either field put every subject's package on the owner's manifest.
    register_case(
        "standard-subject-not-owner",
        [standard_package(
            "mandatory_artefacts:Z9", "P1",
            scope="Z9", owner_project="TEST", apply_to="PLATFORM",
        )],
        check_artefact_standard,
        True,
    )

    register_case("resolution-open-p1", [standard_package("pkg-1", "P1")], check_rework_resolution, False)
    register_case(
        "resolution-waiver-p1",
        [standard_package(
            "pkg-1", "P1", disposition="waiver",
            owners=["programme owner"], decision_ref="01a2", earliest_expires="2099-01-01",
        )],
        check_rework_resolution,
        False,
    )
    register_case(
        "resolution-waiver-p0",
        [standard_package(
            "pkg-1", "P0", disposition="waiver",
            owners=["programme owner"], decision_ref="01a2", earliest_expires="2099-01-01",
        )],
        check_rework_resolution,
        False,
    )
    register_case(
        "resolution-suppressed-p1",
        [standard_package("pkg-1", "P1", status="suppressed", disposition="unprovable")],
        check_rework_resolution,
        False,
    )
    register_case("resolution-open-p2", [standard_package("pkg-1", "P2")], check_rework_resolution, True)
    register_case(
        "resolution-planned-tranche", [tranche_pkg], check_rework_resolution, True, msp=planned_msp
    )
    register_case(
        "resolution-authorised-tranche",
        [tranche_pkg],
        check_rework_resolution,
        False,
        msp=authorised_msp,
    )
    register_case(
        "resolution-tranche-gate-moved",
        [standard_package(
            "mandatory_artefacts:tranche-5", "P1",
            scope="tranche-5", owner_project="TEST", apply_to="OTHER",
        )],
        check_rework_resolution,
        True,
        msp=authorised_msp,
    )
    register_case(
        "resolution-tranche-gate-acting",
        [standard_package(
            "mandatory_artefacts:tranche-5", "P1",
            scope="tranche-5", owner_project="OTHER", apply_to="TEST",
        )],
        check_rework_resolution,
        False,
        msp=authorised_msp,
    )
    register_case(
        "resolution-subject-not-owner",
        [standard_package(
            "mandatory_artefacts:Z9", "P1",
            scope="Z9", owner_project="TEST", apply_to="PLATFORM",
        )],
        check_rework_resolution,
        True,
    )
    register_case(
        "resolution-project-scope-own-obligation",
        [standard_package(
            "mandatory_artefacts:TEST", "P1",
            scope="TEST", owner_project="OTHER", apply_to="OTHER",
        )],
        check_rework_resolution,
        False,
    )
    register_case(
        "resolution-expired",
        [standard_package(
            "pkg-1", "P0", disposition="deferral",
            owners=["programme owner"], decision_ref="01a2", earliest_expires="2020-01-01",
        )],
        check_rework_resolution,
        False,
    )

    def work_case(tag: str, work: dict[str, Any], msp: dict[str, Any], expect: bool) -> None:
        snapshot_case = extra_snapshot(
            tag,
            work=work,
            msp=msp,
            outputs=[{"id": "deleg-1", "published_at": "2026-11-01T00:00:00+00:00",
                      "path": "docs/deleg.html", "category": "decision",
                      "project_id": "project-1"}],
        )
        ok, detail = check_delegation_provenance(snapshot_case, "TEST", {})
        if ok is not expect:
            failures.append(f"{tag}: expected {'pass' if expect else 'fail'}, got {detail}")

    rule_approval = {"id": "ap-1", "project_id": "project-1", "gate": "charter", "status": "approved"}
    rule_decision = {
        "approval_id": "ap-1", "decision": "approve", "decided_by_kind": "rule",
        "via": {"delegation_ref": "deleg-1"},
    }
    service_decision = {
        "approval_id": "ap-1", "decision": "approve", "decided_by_kind": "service",
        "via": {"channel": "internal"},
    }
    work_case("delegation-rule", {"approvals": [rule_approval], "approval_decisions": [rule_decision]}, {}, True)
    work_case("delegation-service", {"approvals": [rule_approval], "approval_decisions": [service_decision]}, {}, False)
    work_case(
        "delegation-rule-no-via",
        {"approvals": [rule_approval], "approval_decisions": [
            {"approval_id": "ap-1", "decision": "approve", "decided_by_kind": "rule"}]},
        {},
        False,
    )
    work_case(
        "delegation-exempt",
        {"approvals": [rule_approval], "approval_decisions": [service_decision]},
        {"register_items": [{
            "id": "chg-1", "project_id": "project-1", "kind": "change", "status": "accepted",
            "meta": {"provenance_residual": ["ap-1"]},
        }]},
        True,
    )

    def proof_case(tag: str, outputs: list[dict[str, Any]], closure: list[str], expect: bool) -> None:
        snapshot_case = extra_snapshot(tag, outputs=outputs, closure_outputs=closure)
        ok, detail = check_published_proof(snapshot_case, "TEST", {})
        if ok is not expect:
            failures.append(f"{tag}: expected {'pass' if expect else 'fail'}, got {detail}")

    proof_case(
        "proof-complete",
        [{"id": "o1", "project_id": "project-1", "category": "closure-review",
          "path": "docs/out.html", "published_at": "2026-11-01T00:00:00+00:00"}],
        ["closure-review"],
        True,
    )
    proof_case("proof-missing", [], ["closure-review"], False)
    proof_case(
        "proof-other-project",
        [{"id": "o1", "project_id": "project-2", "category": "closure-review",
          "path": "docs/out.html", "published_at": "2026-11-01T00:00:00+00:00"}],
        ["closure-review"],
        False,
    )
    broken = extra_snapshot(
        "proof-broken",
        outputs=[{"id": "o1", "project_id": "project-1", "category": "closure-review",
                  "path": "docs/gone.html", "published_at": "2026-11-01T00:00:00+00:00"}],
        closure_outputs=["closure-review"],
    )
    (broken.path.parent / "docs" / "gone.html").unlink()
    ok, detail = check_published_proof(broken, "TEST", {})
    if ok:
        failures.append("an indexed output whose file is gone did not red the published-proof check")

    missing = extra_snapshot("missing-project")
    missing_evidence = missing_project_evidence(
        "NOT-A-PROJECT",
        missing,
        missing.path,
        MANIFEST_DIR / "T18.toml",
        workdir / "missing-evidence",
        "all",
    )
    if (
        missing_evidence["verdict"] != "red"
        or "no project" not in missing_evidence["failures"][0]
    ):
        failures.append("a manifest whose project is absent did not produce a red evidence row")

    # ── behavioural acceptance (U3.1): paperwork refused; scope/run/probe fresh ────────
    beh = workdir / "behavioural"
    bdata = beh / "docs" / "design" / "data"
    bdata.mkdir(parents=True)
    (beh / "docs" / "design" / "docs").mkdir(parents=True)
    (beh / "docs" / "design" / "docs" / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
    )
    bsha = "c" * 40
    (bdata / "programme.json").write_text(
        json.dumps({"projects": [{"key": "BEH", "id": "beh-1", "status": "active", "meta": {}}]}),
        encoding="utf-8",
    )
    for name in ("architecture", "work", "artefacts"):
        (bdata / f"{name}.json").write_text("{}", encoding="utf-8")
    (bdata / "msp.json").write_text(
        json.dumps(
            {
                "project_baselines": [
                    {
                        "id": "b1",
                        "project_id": "beh-1",
                        "kind": "scope",
                        "approved_by": "approver-1",
                        "snapshot": {
                            "frozen": True,
                            "register": [
                                {"id": "r1", "code": "R1", "kind": "requirement", "title": "req"},
                                {"id": "b1", "code": "B1", "kind": "benefit", "title": "benefit"},
                            ],
                            "wbs": [{"id": "o1", "code": "O1", "title": "output"}],
                        },
                    }
                ]
            }
        ),
        encoding="utf-8",
    )
    (bdata / "manifest.json").write_text(
        json.dumps({"git_sha": bsha, "generated_at": "2026-12-25T00:00:00Z"}),
        encoding="utf-8",
    )
    bev = beh / "docs" / "evidence" / "rework" / "BEH"
    bev.mkdir(parents=True)
    beh_manifest = beh / "BEH.toml"
    beh_manifest.write_text(
        """
[project]
key = "BEH"
name = "Behavioural self-test"
gate = "the behaviour is proved"
evidence_class = "behavioural"
gate_checks = ["BEH-scope", "BEH-runs"]

[[check]]
id = "BEH-scope"
check = "scope_coverage"
severity = "P0"

[[check]]
id = "BEH-runs"
check = "scenario_runs"
severity = "P0"

[[scenario]]
verify = "BEH.1"

[[scenario]]
verify = "BEH.2"

[[scope]]
kind = "requirement"
id = "R1"
scenarios = ["BEH.1"]

[[scope]]
kind = "output"
id = "O1"
scenarios = ["BEH.2"]

[[scope]]
kind = "benefit"
id = "B1"
scenarios = ["BEH.1"]
""",
        encoding="utf-8",
    )
    scenario_file = beh / "scenario-proof.sh"
    scenario_body = b"#!/bin/sh\necho fixture scenario ok\n"
    scenario_file.write_bytes(scenario_body)
    (beh / ".git").mkdir()
    runs_doc = {
        "schema": SCENARIO_RUNS_SCHEMA,
        "project": "BEH",
        "snapshot": {"git_sha": bsha},
        "source_sha": "e" * 40,
        "scenario_files": {
            "scenario-proof.sh": "sha256:" + hashlib.sha256(scenario_body).hexdigest(),
            "BEH.toml": "sha256:" + hashlib.sha256(beh_manifest.read_bytes()).hexdigest(),
        },
        "runs": [
            {
                "id": "r",
                "command": "bash scenario-proof.sh",
                "status": "passed",
                "exit": 0,
                "scenario_keys": ["BEH.1", "BEH.2"],
            }
        ],
    }
    (bev / "scenario-runs.json").write_text(json.dumps(runs_doc), encoding="utf-8")
    beh_green = run_project("BEH", bdata, beh_manifest, beh / "ev", quiet=True)
    if beh_green["verdict"] != "green":
        failures.append(f"behavioural green fixture was red: {beh_green.get('failures')}")
    # Stale scenario-run receipt (older snapshot git_sha) is stale, not green.
    (bev / "scenario-runs.json").write_text(
        json.dumps({**runs_doc, "snapshot": {"git_sha": "d" * 40}}), encoding="utf-8"
    )
    stale = run_project("BEH", bdata, beh_manifest, beh / "ev-stale", quiet=True)
    if stale["verdict"] != "red" or not any(
        "stale" in str(row.get("detail")) for row in stale["checks"]
    ):
        failures.append(f"a stale scenario-run receipt was not refused as stale: {stale.get('failures')}")
    # A receipt with only the data snapshot pin and no source tree commit is refused.
    no_source = {key: value for key, value in runs_doc.items() if key != "source_sha"}
    (bev / "scenario-runs.json").write_text(json.dumps(no_source), encoding="utf-8")
    nosrc = run_project("BEH", bdata, beh_manifest, beh / "ev-nosrc", quiet=True)
    if nosrc["verdict"] != "red" or not any(
        "source_sha" in str(row.get("detail")) for row in nosrc["checks"]
    ):
        failures.append(
            f"a scenario-run receipt with no source_sha was not refused: {nosrc.get('failures')}"
        )
    # A changed scenario command file at HEAD fails the scenario_files content binding.
    scenario_file.write_bytes(scenario_body + b"# changed\n")
    (bev / "scenario-runs.json").write_text(json.dumps(runs_doc), encoding="utf-8")
    changed = run_project("BEH", bdata, beh_manifest, beh / "ev-changed", quiet=True)
    if changed["verdict"] != "red" or not any(
        "scenario file has changed" in str(row.get("detail")) for row in changed["checks"]
    ):
        failures.append(
            f"a changed scenario file was not refused: {changed.get('failures')}"
        )
    scenario_file.write_bytes(scenario_body)
    (bev / "scenario-runs.json").write_text(json.dumps(runs_doc), encoding="utf-8")
    # A paperwork-only gate is refused; evidence_class = document is the explicit allowance.
    paper_manifest = beh / "BEH-paper.toml"
    paper_body = """
[project]
key = "BEH"
name = "Paperwork self-test"
gate = "the page exists"
gate_checks = ["BEH-paper"]

[[check]]
id = "BEH-paper"
kind = "command"
severity = "P0"
command = '''python3 -c "import pathlib; assert pathlib.Path('docs/plans/03-DELIVERY.md').is_file()"'''
"""
    paper_manifest.write_text(paper_body, encoding="utf-8")
    paper = run_project("BEH", bdata, paper_manifest, beh / "ev-paper", quiet=True)
    if paper["verdict"] != "red" or not any(
        row.get("id") == "paperwork" and row.get("result") == "fail" for row in paper["checks"]
    ):
        failures.append(f"a paperwork-only gate was not refused: {paper.get('failures')}")
    paper_manifest.write_text(
        paper_body.replace('key = "BEH"', 'key = "BEH"\nevidence_class = "document"'),
        encoding="utf-8",
    )
    document_ok = run_project("BEH", bdata, paper_manifest, beh / "ev-doc", quiet=True)
    if document_ok["verdict"] != "green":
        failures.append(f"an explicit document deliverable was refused: {document_ok.get('failures')}")
    if command_evidence_class("python3 -c \"import pathlib; assert pathlib.Path('x').is_file()\"") != "paperwork":
        failures.append("a file-existence command was not classified paperwork")
    if command_evidence_class("python3 -I scripts/verify-project.py --ci-evidence-pin X --filter a") != "behavioural":
        failures.append("a CI evidence pin command was not classified behavioural")
    if command_evidence_class("echo pytest") == "behavioural":
        failures.append("an echoed runner token was classified behavioural")
    if command_evidence_class("grep -q -- --ci-evidence-pin docs/x.md") != "paperwork":
        failures.append("a grep of a pin token was not classified paperwork")
    if sorted(SCOPE_COVERAGE_EXCEPTIONS) != ["T15"]:
        failures.append("the scope_coverage exception is not exactly T15")
    if evaluate_live_probe(
        {
            "schema": LIVE_PROBE_SCHEMA,
            "project": "BEH",
            "surface": "live",
            "snapshot": {"git_sha": bsha},
            "proven": True,
            "read_back": {"ok": True},
            "scenario_keys": ["BEH.1"],
        },
        project_key="BEH",
        snapshot_sha=bsha,
        required_keys={"BEH.1"},
    ):
        failures.append("a fresh proven live-probe receipt was refused")

    # ── G9 per-project benefit measurement (#4290) ─────────────────────────────────────
    def benefit_snapshot(tag: str, msp: dict) -> Snapshot:
        base = workdir / f"g9-{tag}"
        (base / "data").mkdir(parents=True)
        (base / "docs").mkdir()
        (base / "data" / "programme.json").write_text(
            json.dumps(
                {"projects": [{"key": "TEST", "id": "project-1", "status": "active", "meta": {}}]}
            )
        )
        (base / "data" / "architecture.json").write_text(
            json.dumps({"contracts": [], "compliance_reviews": [], "waivers": []})
        )
        (base / "data" / "work.json").write_text(
            json.dumps({"approvals": [], "approval_decisions": []})
        )
        (base / "data" / "msp.json").write_text(json.dumps(msp))
        (base / "data" / "artefacts.json").write_text(json.dumps({"documents": []}))
        (base / "data" / "manifest.json").write_text(json.dumps({"git_sha": "self-test"}))
        (base / "docs" / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps({"schema": "v1", "outputs": []}) + ";\n"
        )
        return Snapshot(base / "data")

    g9_profile = {
        "id": "bp-g9",
        "project_id": "project-1",
        "baseline": {
            "value": 5,
            "unit": "decisions/week",
            "measured_at": "2026-11-01",
            "method": "action ledger count",
            "evidence": "o1",
        },
    }
    g9_transition = {
        "id": "bt-g9",
        "benefit_id": "bp-g9",
        "baseline_measured_at": "2026-11-01",
        "baseline_value": 5,
        "enacted_at": "2026-11-10",
        "post_measured_at": "2026-12-01",
        "post_value": 9,
        "evidence": {"post_reading": "9 decisions/week"},
    }
    g9_cases = (
        ("pass", {"benefit_profiles": [g9_profile], "benefit_transitions": [g9_transition]}, True),
        ("no-profile", {"benefit_profiles": [], "benefit_transitions": []}, False),
        (
            "other-project",
            {
                "benefit_profiles": [dict(g9_profile, project_id="project-2")],
                "benefit_transitions": [g9_transition],
            },
            False,
        ),
        (
            "no-transition",
            {"benefit_profiles": [g9_profile], "benefit_transitions": []},
            False,
        ),
        (
            "no-post",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [
                    {
                        key: value
                        for key, value in g9_transition.items()
                        if key not in ("post_measured_at", "post_value")
                    }
                ],
            },
            False,
        ),
        (
            "post-equals-baseline",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5)],
            },
            False,
        ),
        (
            "string-baseline",
            {
                "benefit_profiles": [dict(g9_profile, baseline="5 decisions/week")],
                "benefit_transitions": [g9_transition],
            },
            False,
        ),
        (
            "maintained-benefit",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5, evidence={
                    "post_reading": "5 decisions/week (held)",
                    "maintained": True,
                    "rule": "D9 maintained benefit: fresh BCM reading confirms the baseline value is held",
                    "reading": {"value": 5, "unit": "decisions/week"},
                    "source": ["docs/SPEC_V2.md 10.1 ownership matrix"],
                })],
            },
            True,
        ),
        (
            "maintained-not-fresh",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5,
                                             post_measured_at="2026-11-10",
                                             evidence={
                                                 "maintained": True,
                                                 "rule": "D9 maintained benefit: held",
                                                 "reading": 5,
                                                 "source": "fixture",
                                             })],
            },
            False,
        ),
        (
            "maintained-missing-rule",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5, evidence={
                    "maintained": True,
                    "reading": 5,
                    "source": "fixture",
                })],
            },
            False,
        ),
        (
            "maintained-reading-mismatch",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5, evidence={
                    "maintained": True,
                    "rule": "D9 maintained benefit: held",
                    "reading": 9,
                    "source": "fixture",
                })],
            },
            False,
        ),
        (
            "maintained-missing-source",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5, evidence={
                    "maintained": True,
                    "rule": "D9 maintained benefit: held",
                    "reading": 5,
                })],
            },
            False,
        ),
        (
            "maintained-measurement-evidence",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5,
                                             evidence={"post_reading": "held"})],
                "benefit_measurements": [{
                    "benefit_id": "bp-g9",
                    "kind": "post",
                    "actual_value": 5,
                    "measured_at": "2026-12-01",
                    "evidence": {
                        "maintained": True,
                        "rule": "D9 maintained benefit: fresh BCM reading confirms the baseline value is held",
                        "reading": {"value": 5},
                        "source": "fixture",
                    },
                }],
            },
            True,
        ),
        (
            "maintained-measurement-stale",
            {
                "benefit_profiles": [g9_profile],
                "benefit_transitions": [dict(g9_transition, post_value=5,
                                             evidence={"post_reading": "held"})],
                "benefit_measurements": [{
                    "benefit_id": "bp-g9",
                    "kind": "post",
                    "actual_value": 5,
                    "measured_at": "2026-11-09",
                    "evidence": {
                        "maintained": True,
                        "rule": "D9 maintained benefit: held",
                        "reading": 5,
                        "source": "fixture",
                    },
                }],
            },
            False,
        ),
    )
    for tag, msp, expect_ok in g9_cases:
        ok, detail = check_benefit_measurement(benefit_snapshot(tag, msp), "TEST", {})
        if ok is not expect_ok:
            failures.append(f"G9 benefit_measurement case {tag}: ok={ok} detail={detail}")
    if "benefit_measurement" not in CHECKS:
        failures.append("the per-project benefit_measurement check is not registered in CHECKS")

    _REWORK_CACHE, _REWORK_ERROR = saved_cache, saved_error

    if failures:
        print("SELF-TEST FAILED")
        for failure in failures:
            print(f"  - {failure}")
        return 1
    print("verify-project: self-test OK")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", metavar="KEY")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--manifest", type=Path)
    parser.add_argument("--snapshot", type=Path, default=DEFAULT_SNAPSHOT)
    parser.add_argument("--evidence-dir", type=Path, default=DEFAULT_EVIDENCE)
    parser.add_argument(
        "--kind", choices=("all", "snapshot", "command", "probe"), default="all"
    )
    parser.add_argument("--exclude", default="", help="comma-separated check ids or names to skip")
    parser.add_argument(
        "--ci-evidence-pin",
        metavar="KEY",
        help="consult the recorded CI evidence pin for manifest KEY "
        "(docs/evidence/rework/<KEY>/ci-evidence.json)",
    )
    parser.add_argument(
        "--filter",
        action="append",
        default=[],
        dest="pin_filters",
        help="target filter the CI evidence pin must cover (repeatable)",
    )
    parser.add_argument(
        "--check-id", default="", help="manifest check id recorded in the pin receipt"
    )
    parser.add_argument(
        "--tree-root",
        type=Path,
        help="tree whose file digests the pin is checked against (default: repository root)",
    )
    parser.add_argument(
        "--merge-sha",
        default="",
        help="merge/snapshot SHA the CI evidence pin must name (default: the snapshot manifest's git_sha when VERIFY_SNAPSHOT is set)",
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.ci_evidence_pin is not None:
        return ci_evidence_pin_cli(
            args.ci_evidence_pin,
            args.pin_filters,
            args.check_id,
            args.tree_root,
            args.merge_sha,
        )
    if args.self_test:
        return self_test()
    if not args.project and not args.all:
        fail("--project <KEY> or --all is required (or --self-test)")
    if args.manifest and args.all:
        fail("--manifest names one project's manifest; use --project with it, not --all")
    keys = (
        [args.project]
        if args.project
        else sorted(
            path.stem for path in MANIFEST_DIR.glob("*.toml") if path.stem != "README"
        )
    )
    board = Snapshot(args.snapshot) if (args.all or args.project) else None
    red = 0
    for key in keys:
        manifest = args.manifest or (MANIFEST_DIR / f"{key}.toml")
        print(f"== {key} ==")
        if board is not None and key not in board.projects:
            evidence = missing_project_evidence(
                key, board, args.snapshot, manifest, args.evidence_dir, args.kind
            )
            print(f"FAIL  {key}-project  {evidence['failures'][0]}")
            print(f"{key}: red — 1 checks, 1 failures, 0 warnings")
            red += 1
            continue
        excluded = {item.strip() for item in args.exclude.split(",") if item.strip()}
        evidence = run_project(
            key,
            args.snapshot,
            manifest,
            args.evidence_dir,
            kind_filter=args.kind,
            exclude=excluded,
            merge_sha=args.merge_sha,
        )
        print(
            f"{key}: {evidence['verdict']} — "
            f"{len(evidence['checks'])} checks, {len(evidence['failures'])} failures, "
            f"{len(evidence['warnings'])} warnings"
        )
        if evidence["verdict"] != "green":
            red += 1
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main())
