#!/usr/bin/env python3
"""The WEBSITE-PROSPECTS architecture contract and scope baseline cover the packages that exist.

@verify=WEBSITEPROSPECTS.11

Scenario: the approved WEBSITE-PROSPECTS baseline and contract cover exactly the packages that exist
  Given the approved WEBSITE-PROSPECTS scope baseline, its live delivery contract and its live WBS
  When the package ids in the three are compared
  Then they are the same set, and a package added, dropped or cancelled without an approved
       change is named and fails

The rule itself is one shared function, `record_problems(contracts, approvals, reviews, baselines,
wbs, project_id=PROJECT, requirement=REQUIREMENT, published=None)`, parametrised by the project so
another ARCH-CONTRACT project can call it with its own id, requirement and readbacks.

    python3 -I scripts/ci/tests/test_website_prospects_architecture_contract.py
    python3 -I scripts/ci/tests/test_website_prospects_architecture_contract.py --self-test
    python3 -I scripts/ci/tests/test_website_prospects_architecture_contract.py --record <dir>

The first two forms run the offline unit tests (a covered fixture passes; every break is refused by
name; the saved-readback binding refuses stale data; the `--record` command fails on a broken
record). No network, no database, no compile.

The third form judges a directory of saved read-only readbacks and exits 0 (clean) or 1 (naming the
problems on stderr). Expected files in <dir>, all JSON:

  contracts.json   `architecture.contracts_list` readback: {"items": [...]}
  reviews.json     `architecture.reviews_list` readback: {"items": [...]}
  baselines.json   `baselines.list` readback: {"items": [...]}
  wbs.json         `wbs.list` readback: {"items": [...]}
  approvals.json   the approval rows carrying `meta` (subject_kind/subject_id): a JSON list,
                   {"items": [...]}, or a `governance.dashboard` output (`board_decisions` /
                   `approvals`). NOTE: `approvals.list` omits `meta`, so its output alone cannot
                   prove the board decision is about this contract — save the governance.dashboard
                   `board_decisions` rows (or the snapshot work.json `approvals` rows).
  readback.json    when and from which version the readbacks were saved:
                   {"schema": "architecture-contract-scope-readback/v1",
                    "project_id": "<project id>", "project_key": "WEBSITE-PROSPECTS",
                    "read_at": "<ISO-8601 UTC>", "project_version": <int>,
                    "wbs_versions": {"<wbs node id>": <int version>, ...}}
                   The saved data is refused when read_at predates the newest package change
                   visible in the WBS readback (newest work_package/deliverable updated_at), when
                   the recorded WBS/project versions do not match the readbacks, or when the
                   binding is absent — so a saved readback cannot stay green on an old situation.

Optional files:

  project.json     `projects.get` readback ({"project": {...}}); its project.version is compared
                   with readback.json's project_version and its id with the project.
  delegation.json  `documents.get` output for the review's delegation_ref; its `published_at`
                   marks the delegation published (absent, delegation_ref presence is checked).
"""

from __future__ import annotations

import copy
import datetime
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PROJECT = "01a260ea-fd7a-7009-ae83-c715ac36d787"
PROJECT_KEY = "WEBSITE-PROSPECTS"
REQUIREMENT = "RQ-13"
PACKAGE_KINDS = ("work_package", "deliverable")
OPEN_STATUSES = ("open", "accepted")
#: the migration's CHECK vocabulary (migrations/0054_architecture.sql: irrelevant, consistent,
#: compliant, conformant, fully_conformant, non_conformant) — only the passing subset is accepted.
PASSING_REVIEW_LEVELS = ("consistent", "compliant", "conformant", "fully_conformant")
READBACK_SCHEMA = "architecture-contract-scope-readback/v1"


def _parse_timestamp(value):
    if value is None:
        return None
    try:
        parsed = datetime.datetime.fromisoformat(str(value).replace("Z", "+00:00"))
    except (TypeError, ValueError):
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=datetime.timezone.utc)
    return parsed


def _of_project(rows, project_id):
    """The project's rows; rows without a project_id (a fixture) are kept when none match."""
    rows = [row for row in rows if isinstance(row, dict)]
    matched = [row for row in rows if str(row.get("project_id") or "") == str(project_id)]
    if matched:
        return matched
    return [row for row in rows if not row.get("project_id")]


def _items(document):
    """The row list of a readback (a JSON list or an envelope object carrying a list)."""
    if isinstance(document, list):
        return document
    if isinstance(document, dict):
        for key in ("items", "board_decisions", "approvals"):
            value = document.get(key)
            if isinstance(value, list):
                return value
    raise ValueError("a readback is not a list or an {items: [...]} object")


def record_problems(
    contracts,
    approvals,
    reviews,
    baselines,
    wbs,
    project_id=PROJECT,
    requirement=REQUIREMENT,
    published=None,
):
    """Why the recorded contract and scope baseline do not cover the project as it stands.

    The readback rows are those the service returns: `contracts` (`architecture.contracts_list`),
    `approvals` (approval rows carrying `meta.subject_kind`/`meta.subject_id`), `reviews`
    (`architecture.reviews_list`), `baselines` (`baselines.list`) and `wbs` (`wbs.list`).
    `project_id` and `requirement` parametrise the shared rule for another project; `published`,
    when given, is the set of published document ids a review's delegation_ref must belong to.
    """
    problems: list[str] = []
    raw_reviews = [row for row in reviews if isinstance(row, dict)]
    contracts = _of_project(contracts, project_id)
    baselines = _of_project(baselines, project_id)
    wbs = _of_project(wbs, project_id)
    approvals = [row for row in approvals if isinstance(row, dict)]

    live = [
        row
        for row in contracts
        if str(row.get("kind") or "") == "delivery_contract"
        and str(row.get("status") or "") == "live"
    ]
    if len(live) != 1:
        problems.append(
            f"{len(live)} delivery_contract(s) are live for {project_id}, not exactly one"
        )
    contract = live[0] if live else None

    if contract is not None:
        contract_id = str(contract.get("id") or "")
        approval_id = contract.get("approval_id")
        if not approval_id:
            problems.append(f"contract {contract_id} carries no approval_id")
        else:
            approval = next(
                (row for row in approvals if str(row.get("id") or "") == str(approval_id)),
                None,
            )
            if approval is None:
                problems.append(
                    f"contract {contract_id} approval {approval_id} is not in the recorded approvals"
                )
            else:
                approval_project = approval.get("project_id")
                if approval_project is not None and str(approval_project) != str(project_id):
                    problems.append(
                        f"contract {contract_id} approval {approval_id} belongs to project "
                        f"{approval_project}, not {project_id}"
                    )
                meta = approval.get("meta") or {}
                if str(approval.get("gate") or "") != "architecture_board":
                    problems.append(
                        f"contract {contract_id} approval {approval_id} gate is "
                        f"{approval.get('gate')!r}, not architecture_board"
                    )
                if str(approval.get("status") or "") != "approved":
                    problems.append(
                        f"contract {contract_id} approval {approval_id} status is "
                        f"{approval.get('status')!r}, not approved"
                    )
                if str(meta.get("subject_kind") or "") != "contract":
                    problems.append(
                        f"contract {contract_id} approval {approval_id} is about subject_kind "
                        f"{meta.get('subject_kind')!r}, not contract"
                    )
                if str(meta.get("subject_id") or "") != contract_id:
                    problems.append(
                        f"contract {contract_id} approval {approval_id} is about subject "
                        f"{meta.get('subject_id')!r}, not this contract"
                    )
        requester = contract.get("requested_by")
        approver = contract.get("approved_by")
        if not approver:
            problems.append(f"contract {contract_id} has no approved_by")
        elif requester and str(approver) == str(requester):
            problems.append(f"contract {contract_id} was approved by its requester ({approver})")

        # The Phase-G compliance review of the live contract: exactly one review per
        # (tenant, project, contract), a passing level only (the migration's passing subset),
        # a reviewer other than the contract's requester, and a delegation_ref that is present
        # (and published when the published index is given).
        contract_reviews_all = [
            row for row in raw_reviews if str(row.get("contract_id") or "") == contract_id
        ]
        for review in contract_reviews_all:
            review_project = review.get("project_id")
            if review_project is not None and str(review_project) != str(project_id):
                problems.append(
                    f"review {review.get('id')} for contract {contract_id} belongs to project "
                    f"{review_project}, not {project_id}"
                )
        contract_reviews = [
            row
            for row in contract_reviews_all
            if row.get("project_id") is None or str(row.get("project_id")) == str(project_id)
        ]
        if len(contract_reviews) > 1:
            problems.append(
                f"{len(contract_reviews)} Phase-G compliance reviews for contract {contract_id}, "
                "expected exactly one (reviews are unique per tenant, project, contract)"
            )
        if not contract_reviews:
            problems.append(f"contract {contract_id} has no Phase-G compliance review")
        else:
            reasons: list[str] = []
            passing = False
            for review in contract_reviews:
                review_id = str(review.get("id") or "?")
                level = str(review.get("level") or "")
                evidence = review.get("evidence") or {}
                reference = str(evidence.get("delegation_ref") or "")
                reviewer = review.get("reviewed_by") or evidence.get("reviewer")
                if level not in PASSING_REVIEW_LEVELS:
                    reasons.append(
                        f"review {review_id} level is {level!r}, not a passing Phase-G level "
                        f"({', '.join(PASSING_REVIEW_LEVELS)})"
                    )
                    continue
                if not reviewer:
                    reasons.append(f"review {review_id} names no reviewer")
                    continue
                if requester and str(reviewer) == str(requester):
                    reasons.append(
                        f"review {review_id} is a self-review by the contract requester "
                        f"({reviewer})"
                    )
                    continue
                if not reference:
                    reasons.append(f"review {review_id} cites no delegation_ref")
                    continue
                if published is not None and reference not in {str(item) for item in published}:
                    reasons.append(
                        f"review {review_id} delegation_ref {reference} is not published"
                    )
                    continue
                passing = True
                break
            if not passing:
                problems.append(
                    f"contract {contract_id} has no passing Phase-G review: "
                    + "; ".join(reasons)
                )

    scopes = [
        row
        for row in baselines
        if str(row.get("kind") or "") == "scope" and row.get("approved_by")
    ]
    if not scopes:
        problems.append(f"no approved scope baseline for {project_id}")
        return problems

    # Every approved scope baseline must carry a taken_at — a baseline without one is refused
    # by id, never silently sorted to the bottom and ignored.
    for row in scopes:
        if _parse_timestamp(row.get("taken_at")) is None:
            problems.append(
                f"approved scope baseline {row.get('id')} carries no taken_at"
            )
    timestamped = [
        row for row in scopes if _parse_timestamp(row.get("taken_at")) is not None
    ]
    if not timestamped:
        problems.append(f"no approved scope baseline carries a taken_at for {project_id}")
        return problems
    latest_stamp = max(_parse_timestamp(row.get("taken_at")) for row in timestamped)
    latest_candidates = [
        row
        for row in timestamped
        if _parse_timestamp(row.get("taken_at")) == latest_stamp
    ]
    if len(latest_candidates) > 1:
        names = ", ".join(sorted(str(row.get("id") or "") for row in latest_candidates))
        problems.append(
            f"{len(latest_candidates)} approved scope baselines share the latest taken_at "
            f"{latest_stamp.isoformat()}: {names}"
        )
    baseline = max(latest_candidates, key=lambda row: str(row.get("id") or ""))
    baseline_id = str(baseline.get("id") or "")
    taken_by = baseline.get("taken_by")
    if not taken_by:
        problems.append(f"scope baseline {baseline_id} carries no taken_by")
    elif str(baseline.get("approved_by")) == str(taken_by):
        problems.append(
            f"scope baseline {baseline_id} was approved by its taker ({taken_by})"
        )
    snapshot = baseline.get("snapshot") or {}
    if snapshot.get("frozen") is not True:
        problems.append(f"scope baseline {baseline_id} snapshot is not frozen")

    base_packages = [
        node
        for node in (snapshot.get("wbs") or [])
        if isinstance(node, dict) and str(node.get("kind") or "") in PACKAGE_KINDS
    ]
    base_ids = {str(node.get("id") or "") for node in base_packages}
    live_packages = [node for node in wbs if str(node.get("kind") or "") in PACKAGE_KINDS]
    live_by_id = {str(node.get("id") or ""): node for node in live_packages}
    open_live = [
        node
        for node in live_packages
        if str(node.get("status") or "open").lower() in OPEN_STATUSES
    ]
    if not live_packages:
        problems.append(f"the WBS carries no work_package or deliverable for {project_id}")
    for node in open_live:
        node_id = str(node.get("id") or "")
        if node_id not in base_ids:
            problems.append(
                f"the scope baseline {baseline_id} omits {node.get('kind')} {node_id} "
                f"({node.get('title')}): the package was added to the WBS after the baseline"
            )
    for node in base_packages:
        node_id = str(node.get("id") or "")
        live_node = live_by_id.get(node_id)
        if live_node is None:
            problems.append(
                f"the scope baseline {baseline_id} lists {node.get('kind')} {node_id} "
                f"({node.get('title')}) that is no longer in the WBS: dropped without an "
                "approved change and a new approved baseline"
            )
        elif str(live_node.get("status") or "open").lower() not in OPEN_STATUSES:
            problems.append(
                f"the scope baseline {baseline_id} lists {node.get('kind')} {node_id} "
                f"({node.get('title')}) which is {live_node.get('status')} in the WBS: "
                "cancelled without an approved change and a new approved baseline"
            )

    if contract is None:
        return problems

    contract_id = str(contract.get("id") or "")
    body = contract.get("body")
    if not isinstance(body, dict):
        problems.append(f"contract {contract_id} body is not an object")
        return problems
    requirements = body.get("requirements")
    if not isinstance(requirements, list) or requirement not in requirements:
        problems.append(
            f"contract {contract_id} body requirements {requirements!r} does not name "
            f"requirement {requirement} exactly"
        )
    declared_baseline = (body.get("evidence") or {}).get("scope_baseline")
    if str(declared_baseline or "") != baseline_id:
        problems.append(
            f"contract {contract_id} evidence.scope_baseline {declared_baseline!r} is not "
            f"the approved scope baseline {baseline_id}"
        )
    named = (
        body.get("work_packages")
        or (body.get("evidence") or {}).get("work_packages")
        or []
    )
    work_packages = [
        node for node in open_live if str(node.get("kind") or "") == "work_package"
    ]
    by_id = {str(node.get("id")): str(node.get("id")) for node in work_packages}
    by_title = {str(node.get("title")): str(node.get("id")) for node in work_packages}
    resolved: set[str] = set()
    for name in named:
        text = str(name)
        if text in by_id:
            resolved.add(text)
        elif text in by_title:
            resolved.add(by_title[text])
        else:
            problems.append(
                f"contract {contract_id} names work package {text!r} that is not an open "
                "work_package in the WBS"
            )
    for node in work_packages:
        if str(node.get("id")) not in resolved:
            problems.append(
                f"contract {contract_id} omits work_package {node.get('id')} "
                f"({node.get('title')}) that the WBS holds"
            )
    return problems


def staleness_problems(meta, wbs, project=None, project_id=PROJECT, project_key=PROJECT_KEY):
    """Why the saved readback is older than, or mixed with, a package change.

    `meta` is readback.json (read_at, project_version, wbs_versions); `wbs` is the saved WBS
    readback; `project` is the optional projects.get readback. The saved data must record when
    it was read and from which version, and must not predate the newest package change visible
    in the WBS readback — so a saved readback cannot stay green on an old situation.
    """
    problems: list[str] = []
    if not isinstance(meta, dict) or not meta:
        return [
            "readback.json is missing: the readback does not record when it was read or "
            "from which version"
        ]
    if meta.get("schema") is not None and str(meta.get("schema")) != READBACK_SCHEMA:
        problems.append(
            f"readback.json schema is {meta.get('schema')!r}, not {READBACK_SCHEMA!r}"
        )
    if meta.get("project_id") and str(meta.get("project_id")) != str(project_id):
        problems.append(
            f"readback.json is for project {meta.get('project_id')}, not {project_key} "
            f"({project_id})"
        )
    read_at = _parse_timestamp(meta.get("read_at"))
    if read_at is None:
        problems.append("readback.json carries no valid read_at timestamp")
    if meta.get("project_version") is None:
        problems.append("readback.json records no project_version")
    recorded = meta.get("wbs_versions")
    if not isinstance(recorded, dict) or not recorded:
        problems.append(
            "readback.json records no wbs_versions (the WBS node versions the readback was taken from)"
        )
        recorded = {}
    live_versions = {
        str(node.get("id")): node.get("version")
        for node in wbs
        if isinstance(node, dict) and node.get("id") is not None
    }
    if recorded:
        for node_id in sorted(recorded):
            if node_id not in live_versions:
                problems.append(
                    f"readback.json records WBS node {node_id} that is not in the WBS readback"
                )
            elif live_versions[node_id] != recorded[node_id]:
                problems.append(
                    f"the WBS readback carries {node_id} version {live_versions[node_id]}, "
                    f"not the recorded version {recorded[node_id]}: the saved data is mixed or stale"
                )
        for node_id in sorted(live_versions):
            if node_id not in recorded:
                problems.append(
                    f"the WBS readback carries {node_id} version {live_versions[node_id]} "
                    "that readback.json does not record: the WBS changed after the readback "
                    "was recorded"
                )
    if project is not None:
        if project.get("id") and str(project.get("id")) != str(project_id):
            problems.append(
                f"the project readback is project {project.get('id')}, not {project_id}"
            )
        recorded_project = meta.get("project_version")
        if recorded_project is not None and recorded_project != project.get("version"):
            problems.append(
                f"the project readback is version {project.get('version')}, not the recorded "
                f"project_version {recorded_project}: the record changed after the readback "
                "was recorded"
            )
    newest = None
    for node in wbs:
        if not isinstance(node, dict) or str(node.get("kind") or "") not in PACKAGE_KINDS:
            continue
        moment = _parse_timestamp(node.get("updated_at"))
        if moment is not None and (newest is None or moment > newest[0]):
            newest = (moment, node)
    if read_at is not None and newest is not None and read_at < newest[0]:
        problems.append(
            f"the readback was taken at {meta.get('read_at')}, before the newest package "
            f"change {newest[1].get('id')} ({newest[1].get('title')}) at "
            f"{newest[1].get('updated_at')}: re-read the live record"
        )
    return problems


def judge_record(directory: Path) -> int:
    """@verify=WEBSITEPROSPECTS.11 on the saved readbacks in `directory`."""
    directory = Path(directory)
    problems: list[str] = []
    readbacks: dict[str, list] = {}
    for name in ("contracts", "reviews", "baselines", "wbs"):
        path = directory / f"{name}.json"
        if not path.is_file():
            problems.append(f"the readback {path.name} is missing from {directory}")
            continue
        try:
            readbacks[name] = _items(json.loads(path.read_text(encoding="utf-8")))
        except (OSError, ValueError) as error:
            problems.append(f"the readback {path.name} is unreadable: {error}")

    approvals: list = []
    approvals_path = directory / "approvals.json"
    if not approvals_path.is_file():
        problems.append(f"the readback approvals.json is missing from {directory}")
    else:
        try:
            approvals = _items(json.loads(approvals_path.read_text(encoding="utf-8")))
        except (OSError, ValueError) as error:
            problems.append(f"the readback approvals.json is unreadable: {error}")

    meta = None
    meta_path = directory / "readback.json"
    if meta_path.is_file():
        try:
            meta = json.loads(meta_path.read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            problems.append(f"the readback readback.json is unreadable: {error}")

    project = None
    project_path = directory / "project.json"
    if project_path.is_file():
        try:
            document = json.loads(project_path.read_text(encoding="utf-8"))
            if isinstance(document, dict):
                project = document.get("project", document)
        except (OSError, ValueError) as error:
            problems.append(f"the readback project.json is unreadable: {error}")

    published = None
    delegation_path = directory / "delegation.json"
    if delegation_path.is_file():
        try:
            delegation = json.loads(delegation_path.read_text(encoding="utf-8"))
            published = set()
            if isinstance(delegation, dict):
                document_id = str(delegation.get("id") or "")
                if delegation.get("published_at") and document_id:
                    published.add(document_id)
        except (OSError, ValueError) as error:
            problems.append(f"the readback delegation.json is unreadable: {error}")

    wbs = readbacks.get("wbs", [])
    problems.extend(staleness_problems(meta, wbs, project))
    if all(name in readbacks for name in ("contracts", "reviews", "baselines", "wbs")):
        problems.extend(
            record_problems(
                readbacks["contracts"],
                approvals,
                readbacks["reviews"],
                readbacks["baselines"],
                readbacks["wbs"],
                project_id=PROJECT,
                requirement=REQUIREMENT,
                published=published,
            )
        )
    for problem in problems:
        print(f"WEBSITEPROSPECTS.11: {problem}", file=sys.stderr)
    if not problems:
        taken = (meta or {}).get("read_at")
        version = (meta or {}).get("project_version")
        print(
            "WEBSITEPROSPECTS.11: the contract and scope baseline cover exactly the packages "
            f"that exist (read at {taken}, project version {version})"
        )
    return 1 if problems else 0


# ── fixtures mirroring the live readback shapes ──────────────────────────────────────────

CONTRACT_ID = "ct-live"
BASELINE_ID = "bl-scope"
APPROVAL_ID = "ap-board"
DELEGATION_ID = "doc-delegation"


def make_record(project_id: str = PROJECT, requirement: str = REQUIREMENT) -> dict:
    """A covered project's readbacks in the shapes the live service returns."""
    wbs = [
        {
            "id": "wp-1", "project_id": project_id, "kind": "work_package",
            "status": "open", "title": "Package one",
            "parent_id": "ph-1", "updated_at": "2026-12-29T12:01:45Z", "version": 1,
        },
        {
            "id": "wp-2", "project_id": project_id, "kind": "work_package",
            "status": "open", "title": "Package two",
            "parent_id": "ph-1", "updated_at": "2026-12-29T12:01:52Z", "version": 1,
        },
        {
            "id": "dv-1", "project_id": project_id, "kind": "deliverable",
            "status": "open", "title": "The deliverable",
            "parent_id": "ph-1", "updated_at": "2026-12-29T12:01:47Z", "version": 1,
        },
        {
            "id": "ph-1", "project_id": project_id, "kind": "phase",
            "status": "open", "title": "Phase g",
            "parent_id": None, "updated_at": "2026-12-29T14:30:18Z", "version": 2,
        },
    ]
    contract = {
        "id": CONTRACT_ID, "project_id": project_id, "kind": "delivery_contract",
        "status": "live", "approval_id": APPROVAL_ID, "phase_code": "f", "version": 2,
        "title": "Delivery contract — Phase F",
        "requested_by": "user-requester", "approved_by": "user-approver",
        "approved_at": "2026-12-29T13:59:58Z",
        "body": {
            "adm_phase": "g", "plateau": "hld",
            "requirements": [requirement],
            "work_packages": ["Package one", "Package two"],
            "evidence": {
                "scope_baseline": BASELINE_ID,
                "work_packages": ["Package one", "Package two"],
                "scenario_ids": ["WEBSITEPROSPECTS.1"],
            },
        },
    }
    approval = {
        "id": APPROVAL_ID, "gate": "architecture_board", "kind": "architecture_board",
        "status": "approved", "project_id": None, "requested_by": "user-approver",
        "created_at": "2026-12-29T13:59:56Z", "version": 1,
        "meta": {
            "subject_kind": "contract", "subject_id": CONTRACT_ID,
            "evidence": {"delegation_ref": DELEGATION_ID},
        },
    }
    review = {
        "id": "rv-1", "contract_id": CONTRACT_ID, "project_id": project_id,
        "level": "compliant", "reviewed_at": "2026-12-29T14:00:04Z",
        "reviewed_by": "user-approver", "version": 1,
        "evidence": {"delegation_ref": DELEGATION_ID, "reviewer": "user-approver"},
    }
    baseline = {
        "id": BASELINE_ID, "project_id": project_id, "kind": "scope",
        "approved_by": "user-approver", "taken_by": "user-requester",
        "taken_at": "2026-12-29T12:33:25Z", "version": 1,
        "snapshot": {
            "frozen": True, "project_id": project_id, "register": [],
            "wbs": [
                {"id": n["id"], "kind": n["kind"], "status": n["status"], "title": n["title"]}
                for n in wbs
            ],
        },
    }
    return {
        "contracts": [contract], "approvals": [approval], "reviews": [review],
        "baselines": [baseline], "wbs": wbs,
    }


def make_meta(record: dict, project_id: str = PROJECT, version: int = 7) -> dict:
    return {
        "schema": READBACK_SCHEMA, "project_id": project_id,
        "project_key": PROJECT_KEY, "read_at": "2026-12-31T13:20:00Z",
        "project_version": version,
        "wbs_versions": {
            node["id"]: node.get("version", 1) for node in record["wbs"]
        },
    }


def write_record(
    directory: Path, record: dict, *, meta=None, project=None, delegation=None
) -> None:
    files = {
        "contracts": {"items": record["contracts"]},
        "reviews": {"items": record["reviews"]},
        "baselines": {"items": record["baselines"]},
        "wbs": {"items": record["wbs"]},
        "approvals": {"items": record["approvals"]},
    }
    if meta is not None:
        files["readback"] = meta
    if project is not None:
        files["project"] = {"project": project}
    if delegation is not None:
        files["delegation"] = delegation
    for name, payload in files.items():
        (directory / f"{name}.json").write_text(json.dumps(payload), encoding="utf-8")


class ArchitectureContractAndScope(unittest.TestCase):
    """WEBSITEPROSPECTS.11 — the contract and scope baseline cover exactly the packages."""

    def test_the_contract_and_baseline_cover_exactly_the_packages_that_exist(self) -> None:
        """@verify=WEBSITEPROSPECTS.11 — the rule on a covered project and on each way to fail it."""
        record = make_record()
        self.assertEqual(record_problems(**record), [])
        self.assertEqual(record_problems(**record, published={DELEGATION_ID}), [])

        breaks = {
            "contract missing": (
                lambda r: r["contracts"].clear(),
                "0 delivery_contract(s) are live",
            ),
            "contract superseded": (
                lambda r: r["contracts"][0].update(status="superseded"),
                "delivery_contract(s) are live",
            ),
            "two live contracts": (
                lambda r: r["contracts"].append({**copy.deepcopy(r["contracts"][0]), "id": "ct-2"}),
                "2 delivery_contract(s) are live",
            ),
            "unapproved contract": (
                lambda r: r["approvals"][0].update(status="pending"),
                "not approved",
            ),
            "contract without approval id": (
                lambda r: r["contracts"][0].update(approval_id=None),
                "carries no approval_id",
            ),
            "approval not recorded": (
                lambda r: r["approvals"].clear(),
                "is not in the recorded approvals",
            ),
            "approval wrong gate": (
                lambda r: r["approvals"][0].update(gate="closure"),
                "not architecture_board",
            ),
            "approval belongs to another project": (
                lambda r: r["approvals"][0].update(project_id="another-project"),
                "belongs to project",
            ),
            "requester-approved contract": (
                lambda r: r["contracts"][0].update(
                    approved_by=r["contracts"][0]["requested_by"]
                ),
                "approved by its requester",
            ),
            "board decision about another contract": (
                lambda r: r["approvals"][0]["meta"].update(subject_id="ct-other"),
                "not this contract",
            ),
            "board decision about another subject kind": (
                lambda r: r["approvals"][0]["meta"].update(subject_kind="artifact"),
                "not contract",
            ),
            "review missing": (
                lambda r: r["reviews"].clear(),
                "no Phase-G compliance review",
            ),
            "review non_conformant": (
                lambda r: r["reviews"][0].update(level="non_conformant"),
                "non_conformant",
            ),
            "review irrelevant": (
                lambda r: r["reviews"][0].update(level="irrelevant"),
                "irrelevant",
            ),
            "review level bogus": (
                lambda r: r["reviews"][0].update(level="bogus"),
                "not a passing Phase-G level",
            ),
            "review level empty": (
                lambda r: r["reviews"][0].update(level=""),
                "not a passing Phase-G level",
            ),
            "review self-approved by the requester": (
                lambda r: r["reviews"][0].update(
                    reviewed_by=r["contracts"][0]["requested_by"]
                ),
                "self-review",
            ),
            "review names no reviewer": (
                lambda r: (
                    r["reviews"][0].update(reviewed_by=None),
                    r["reviews"][0]["evidence"].pop("reviewer", None),
                ),
                "names no reviewer",
            ),
            "review from another project": (
                lambda r: r["reviews"][0].update(project_id="another-project"),
                "belongs to project",
            ),
            "two reviews for the same contract": (
                lambda r: r["reviews"].append(
                    {**copy.deepcopy(r["reviews"][0]), "id": "rv-2"}
                ),
                "expected exactly one",
            ),
            "review without delegation": (
                lambda r: r["reviews"][0]["evidence"].update(delegation_ref=None),
                "cites no delegation_ref",
            ),
            "baseline missing": (
                lambda r: r["baselines"].clear(),
                "no approved scope baseline",
            ),
            "baseline taker-approved": (
                lambda r: r["baselines"][0].update(
                    approved_by=r["baselines"][0]["taken_by"]
                ),
                "approved by its taker",
            ),
            "baseline unfrozen": (
                lambda r: r["baselines"][0]["snapshot"].update(frozen=False),
                "not frozen",
            ),
            "approved baseline lacks taken_at": (
                lambda r: r["baselines"][0].update(taken_at=None),
                "carries no taken_at",
            ),
            "older approved baseline lacks taken_at": (
                lambda r: r["baselines"].append(
                    {**copy.deepcopy(r["baselines"][0]), "id": "bl-old", "taken_at": None}
                ),
                "bl-old",
            ),
            "two approved baselines share the latest taken_at": (
                lambda r: r["baselines"].append(
                    {**copy.deepcopy(r["baselines"][0]), "id": "bl-tie"}
                ),
                "share the latest taken_at",
            ),
            "baseline lacking a package": (
                lambda r: r["baselines"][0]["snapshot"].update(
                    wbs=[
                        n for n in r["baselines"][0]["snapshot"]["wbs"]
                        if n["id"] != "dv-1"
                    ]
                ),
                "omits deliverable dv-1",
            ),
            "WBS package added after baseline": (
                lambda r: r["wbs"].append({
                    "id": "wp-3", "project_id": PROJECT, "kind": "work_package",
                    "status": "open", "title": "Package three",
                    "parent_id": "ph-1", "updated_at": "2026-12-29T12:01:59Z",
                    "version": 1,
                }),
                "added to the WBS after the baseline",
            ),
            "package cancelled without new baseline": (
                lambda r: r["wbs"][1].update(status="cancelled"),
                "cancelled without an approved change",
            ),
            "package dropped without new baseline": (
                lambda r: r["wbs"].remove(r["wbs"][1]),
                "dropped without an approved change",
            ),
            "contract body omits requirement": (
                lambda r: r["contracts"][0]["body"].update(requirements=[]),
                "does not name requirement",
            ),
            "contract requirement is a prefix (RQ-130)": (
                lambda r: r["contracts"][0]["body"].update(requirements=["RQ-130"]),
                "does not name requirement RQ-13 exactly",
            ),
            "requirement only mentioned in another text field": (
                lambda r: (
                    r["contracts"][0]["body"].update(requirements=[], note="RQ-13"),
                ),
                "does not name requirement RQ-13 exactly",
            ),
            "contract requirements missing": (
                lambda r: r["contracts"][0]["body"].pop("requirements", None),
                "does not name requirement RQ-13 exactly",
            ),
            "contract requirements is not a list": (
                lambda r: r["contracts"][0]["body"].update(requirements="RQ-13"),
                "does not name requirement RQ-13 exactly",
            ),
            "contract scope_baseline is not the approved baseline": (
                lambda r: r["contracts"][0]["body"]["evidence"].update(
                    scope_baseline="bl-other"
                ),
                "evidence.scope_baseline",
            ),
            "contract omits a WBS work package": (
                lambda r: r["contracts"][0]["body"].update(work_packages=["Package one"]),
                "omits work_package wp-2",
            ),
            "contract names an unknown work package": (
                lambda r: r["contracts"][0]["body"].update(
                    work_packages=["Package one", "Package two", "Ghost"]
                ),
                "Ghost",
            ),
        }
        for label, (change, needle) in breaks.items():
            with self.subTest(label):
                broken = copy.deepcopy(record)
                change(broken)
                problems = record_problems(**broken)
                self.assertTrue(problems, f"{label}: no problem was named")
                self.assertTrue(
                    any(needle in problem for problem in problems),
                    f"{label}: {needle!r} not in {problems}",
                )

        # A review whose delegation_ref is not in the published index.
        problems = record_problems(**record, published=set())
        self.assertTrue(
            any("is not published" in problem for problem in problems), problems
        )

        # Added/dropped/cancelled packages are each named by id.
        for label, change, named in (
            (
                "added",
                lambda r: r["wbs"].append({
                    "id": "wp-3", "project_id": PROJECT, "kind": "work_package",
                    "status": "open", "title": "Package three", "version": 1,
                }),
                "wp-3",
            ),
            (
                "cancelled",
                lambda r: r["wbs"][1].update(status="cancelled"),
                "wp-2",
            ),
            (
                "dropped",
                lambda r: r["wbs"].remove(r["wbs"][1]),
                "wp-2",
            ),
        ):
            with self.subTest(named=named):
                broken = copy.deepcopy(record)
                change(broken)
                self.assertTrue(
                    any(named in problem for problem in record_problems(**broken)),
                    f"{label}: the package {named} was not named",
                )

    def test_the_rule_is_shared_across_projects(self) -> None:
        """The same rule is parametrised by project id and requirement for the other projects."""
        other = "01a00000-0000-7000-8000-000000000001"
        record = make_record(project_id=other, requirement="RQ-99")
        self.assertEqual(
            record_problems(**record, project_id=other, requirement="RQ-99"), []
        )
        self.assertNotEqual(record_problems(**record), [])

    def test_the_readback_binding_refuses_stale_or_mixed_data(self) -> None:
        """A saved readback must record when/from which version, and not predate a package change."""
        record = make_record()
        meta = make_meta(record)
        project = {"id": PROJECT, "key": PROJECT_KEY, "version": 7}
        self.assertEqual(staleness_problems(meta, record["wbs"], project), [])
        self.assertEqual(staleness_problems(meta, record["wbs"]), [])

        older = {**meta, "read_at": "2026-12-29T12:01:00Z"}
        self.assertTrue(
            any(
                "before the newest package change" in problem
                for problem in staleness_problems(older, record["wbs"], project)
            )
        )
        mixed = {
            **meta,
            "wbs_versions": {**meta["wbs_versions"], "wp-1": 2},
        }
        self.assertTrue(
            any(
                "not the recorded version" in problem
                for problem in staleness_problems(mixed, record["wbs"], project)
            )
        )
        incomplete = {
            **meta,
            "wbs_versions": {
                key: value
                for key, value in meta["wbs_versions"].items()
                if key != "wp-2"
            },
        }
        self.assertTrue(
            any(
                "does not record" in problem
                for problem in staleness_problems(incomplete, record["wbs"], project)
            )
        )
        self.assertTrue(
            any(
                "not the recorded project_version" in problem
                for problem in staleness_problems(meta, record["wbs"], {"id": PROJECT, "version": 8})
            )
        )
        self.assertTrue(staleness_problems(None, record["wbs"], project))
        wrong_project = {**meta, "project_id": "another-project"}
        self.assertTrue(
            any(
                "is for project" in problem
                for problem in staleness_problems(wrong_project, record["wbs"], project)
            )
        )

    def test_the_record_command_refuses_a_broken_record_and_a_stale_readback(self) -> None:
        """The `--record` CLI: exit 0 on a clean readback, exit 1 naming each break."""
        record = make_record()
        project = {"id": PROJECT, "key": PROJECT_KEY, "version": 7}
        delegation = {"id": DELEGATION_ID, "published_at": "2026-12-14T17:04:11Z"}

        def run(directory: Path) -> subprocess.CompletedProcess:
            return subprocess.run(
                [
                    sys.executable, "-I", str(Path(__file__).resolve()),
                    "--record", str(directory),
                ],
                capture_output=True,
                text=True,
                check=False,
            )

        with tempfile.TemporaryDirectory(prefix="websiteprospects-archc-") as tmp:
            directory = Path(tmp)
            write_record(
                directory, record, meta=make_meta(record), project=project,
                delegation=delegation,
            )
            clean = run(directory)
            self.assertEqual(clean.returncode, 0, clean.stdout + clean.stderr)
            self.assertIn("cover exactly the packages that exist", clean.stdout)

            # The reproducible negative case: a WBS package added after the baseline.
            added = copy.deepcopy(record)
            added["wbs"].append({
                "id": "wp-3", "project_id": PROJECT, "kind": "work_package",
                "status": "open", "title": "Package three",
                "updated_at": "2026-12-29T12:01:59Z", "version": 1,
            })
            write_record(
                directory, added, meta=make_meta(added), project=project,
                delegation=delegation,
            )
            broken = run(directory)
            self.assertEqual(broken.returncode, 1, broken.stdout + broken.stderr)
            self.assertIn("wp-3", broken.stderr)
            self.assertIn("added to the WBS after the baseline", broken.stderr)

            # A requester-approved contract.
            requester = copy.deepcopy(record)
            requester["contracts"][0]["approved_by"] = requester["contracts"][0]["requested_by"]
            write_record(
                directory, requester, meta=make_meta(requester), project=project,
                delegation=delegation,
            )
            broken = run(directory)
            self.assertEqual(broken.returncode, 1, broken.stdout + broken.stderr)
            self.assertIn("approved by its requester", broken.stderr)

            # A saved readback taken before the newest package change.
            stale = {**make_meta(record), "read_at": "2026-12-29T12:01:00Z"}
            write_record(
                directory, record, meta=stale, project=project, delegation=delegation
            )
            broken = run(directory)
            self.assertEqual(broken.returncode, 1, broken.stdout + broken.stderr)
            self.assertIn("before the newest package change", broken.stderr)

            # A missing readback binding is refused, never assumed fresh.
            write_record(directory, record, project=project, delegation=delegation)
            (directory / "readback.json").unlink(missing_ok=True)
            broken = run(directory)
            self.assertEqual(broken.returncode, 1, broken.stdout + broken.stderr)
            self.assertIn("readback.json is missing", broken.stderr)


if __name__ == "__main__":
    if len(sys.argv) >= 2 and sys.argv[1] == "--record":
        if len(sys.argv) != 3:
            print(
                "usage: test_website_prospects_architecture_contract.py --record <dir>",
                file=sys.stderr,
            )
            raise SystemExit(2)
        raise SystemExit(judge_record(Path(sys.argv[2])))
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        sys.argv.pop(1)
    unittest.main(verbosity=2)
