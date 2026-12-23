#!/usr/bin/env python3
"""Checker for #1917 P3 (readiness-cause-recorded), gap unit #3422.

Reads the live incident card (cards.get output), its linked postmortem governed asset
(governed_assets.get output) and the approval gate read-back (approvals.list output). It
requires the recorded cause to name the mechanism, the evidence line, the timeline and the
detection gap, with the no-action mitigation (no cluster write) authorised by an approved
human decision on the exact `ops.mitigate` / `incident/<id>/no-action-required` gate. Used by
scripts/ci/tests/keybind_gap_superseded-fixes.sh in the explicit live mode
`readiness-cause-recorded`, in the offline `KBR.SUPERSEDED.1917` aggregation over the committed
read-backs, and by the offline negative fixture
scripts/ci/tests/test_keybind_gap_readiness_cause.py.

Usage: python3 -I scripts/ci/tests/keybind_gap_readiness_cause.py <card.json> <asset.json> <approvals.json>
Exit 0 when the record satisfies every check; prints FAIL lines and exits 1 otherwise.
"""
from __future__ import annotations

import json
import sys


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def find_approval(approval_doc, approval_id):
    if not isinstance(approval_doc, dict):
        return None
    if isinstance(approval_doc.get("items"), list):
        candidates = approval_doc["items"]
    elif isinstance(approval_doc.get("approval"), dict):
        candidates = [approval_doc["approval"]]
    elif approval_doc.get("id"):
        candidates = [approval_doc]
    else:
        candidates = []
    for item in candidates:
        if isinstance(item, dict) and item.get("id") == approval_id:
            return item
    return None


def check(card_doc, asset_doc, approval_doc):
    failures = []
    card = card_doc.get("card", card_doc) if isinstance(card_doc, dict) else {}
    asset = asset_doc.get("asset", asset_doc) if isinstance(asset_doc, dict) else {}
    card_id = card.get("id") if isinstance(card.get("id"), str) else ""
    if not card_id.strip():
        failures.append("the incident card id is not recorded")
    if card.get("card_type_code") != "incident":
        failures.append("the card is not of type incident")
    meta = card.get("meta") if isinstance(card.get("meta"), dict) else {}
    if meta.get("service") != "conveyor":
        failures.append("meta.service is not conveyor")
    for key in ("detected_at", "triaged_at", "mitigated_at", "resolved_at"):
        if not isinstance(meta.get(key), str) or not meta.get(key):
            failures.append(f"meta.{key} is not recorded")
    if not meta.get("resolved_at"):
        failures.append("the incident is not resolved (meta.resolved_at missing)")
    if not meta.get("runbook_procedure_id"):
        failures.append("meta.runbook_procedure_id is not recorded")
    mitigation = meta.get("mitigation") if isinstance(meta.get("mitigation"), dict) else {}
    if mitigation.get("action") != "none":
        failures.append("meta.mitigation.action is not none")
    if mitigation.get("no_action_required") is not True:
        failures.append("meta.mitigation.no_action_required is not true")
    approval_id = mitigation.get("approval_id")
    if not (isinstance(approval_id, str) and approval_id.strip()):
        failures.append("meta.mitigation.approval_id is not recorded")
        approval_id = ""
    if not (isinstance(mitigation.get("reason"), str) and mitigation.get("reason").strip()):
        failures.append("meta.mitigation.reason is not recorded")
    asset_id = meta.get("postmortem_asset_id")
    if not (isinstance(asset_id, str) and asset_id.strip()):
        failures.append("meta.postmortem_asset_id is not recorded")
        asset_id = ""
    if asset.get("kind") != "postmortem":
        failures.append("the linked asset is not a postmortem governed asset")
    if asset_id and asset.get("id") != asset_id:
        failures.append("the linked asset id does not match meta.postmortem_asset_id")
    if card_id and asset.get("key") != f"incident-{card_id}":
        failures.append("the postmortem key does not name the incident card")
    links = asset.get("links") if isinstance(asset.get("links"), dict) else {}
    if card_id and links.get("incident_card_id") != card_id:
        failures.append("the postmortem links.incident_card_id does not name the incident card")
    body = asset.get("body") if isinstance(asset.get("body"), str) else ""
    lowered = body.lower()
    for label, needles in (
        ("mechanism", ("Mechanism:", "record_snapshot", "9.013710261", "fan-out")),
        ("evidence line", ("Evidence line:", "elapsed:9.013710261s")),
        ("timeline", ("Timeline:", "18:37Z", "18:39Z")),
        ("detection gap", ("Detection gap:", "1 s", "0.78-1.39 s")),
    ):
        for needle in needles:
            if needle.lower() not in lowered:
                failures.append(
                    f"the postmortem does not name the {label}: missing {needle!r}"
                )
    if approval_id:
        approval = find_approval(approval_doc, approval_id)
        if approval is None:
            failures.append(
                "no approval read-back matches meta.mitigation.approval_id"
            )
        else:
            if approval.get("gate") != "ops.mitigate":
                failures.append("the approval gate is not ops.mitigate")
            if approval.get("status") != "approved":
                failures.append("the approval status is not approved")
            expected_target = f"incident/{card_id}/no-action-required"
            if card_id and approval.get("target") != expected_target:
                failures.append(f"the approval target is not {expected_target}")
            if card_id and approval.get("card_id") != card_id:
                failures.append("the approval card_id does not name the incident card")
            proposed = (
                approval.get("proposed_input")
                if isinstance(approval.get("proposed_input"), dict)
                else {}
            )
            if proposed.get("action") != "none":
                failures.append("the approved proposed_input.action is not none")
            if proposed.get("no_action_required") is not True:
                failures.append("the approved proposed_input.no_action_required is not true")
            if card_id and proposed.get("incident_id") != card_id:
                failures.append("the approved proposed_input.incident_id is not the incident")
            decisions = (
                approval.get("decisions") if isinstance(approval.get("decisions"), list) else []
            )
            approved_by_human = any(
                isinstance(decision, dict)
                and decision.get("decision") == "approve"
                and decision.get("decided_by_kind") == "human"
                and decision.get("approver") == "conveyor-approver"
                for decision in decisions
            )
            if not approved_by_human:
                failures.append(
                    "the approval has no approve decision by the human conveyor-approver account"
                )
    return failures


def main(argv):
    if len(argv) != 4:
        print(
            "usage: keybind_gap_readiness_cause.py <card.json> <asset.json> <approvals.json>",
            file=sys.stderr,
        )
        return 2
    try:
        card = load(argv[1])
        asset = load(argv[2])
        approvals = load(argv[3])
    except (OSError, ValueError) as error:
        print(f"FAIL: readiness-cause-recorded: unreadable live read-back: {error}")
        return 1
    failures = check(card, asset, approvals)
    if failures:
        for failure in failures:
            print(f"FAIL: readiness-cause-recorded: {failure}")
        return 1
    print(
        "ok: the incident card, linked postmortem and approved no-action gate name the "
        "mechanism, evidence line, timeline and detection gap"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
