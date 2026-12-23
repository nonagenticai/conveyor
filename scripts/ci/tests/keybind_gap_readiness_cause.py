#!/usr/bin/env python3
"""Checker for #1917 P3 (readiness-cause-recorded), gap unit #3422.

Reads the live incident card (cards.get output) and its linked postmortem governed asset
(governed_assets.get output) and requires the recorded cause to name the mechanism, the
evidence line, the timeline and the detection gap, with the no-action mitigation recorded
(no cluster write). Used by scripts/ci/tests/keybind_gap_superseded-fixes.sh in the explicit
live mode `readiness-cause-recorded` and by the offline negative fixture
scripts/ci/tests/test_keybind_gap_readiness_cause.py.

Usage: python3 -I scripts/ci/tests/keybind_gap_readiness_cause.py <card.json> <asset.json>
Exit 0 when the record satisfies every check; prints FAIL lines and exits 1 otherwise.
"""
from __future__ import annotations

import json
import sys


def load(path):
    doc = json.load(open(path, encoding="utf-8"))
    return doc


def check(card_doc, asset_doc):
    failures = []
    card = card_doc.get("card", card_doc) if isinstance(card_doc, dict) else {}
    asset = asset_doc.get("asset", asset_doc) if isinstance(asset_doc, dict) else {}
    if card.get("card_type_code") != "incident":
        failures.append("the card is not of type incident")
    meta = card.get("meta") if isinstance(card.get("meta"), dict) else {}
    if meta.get("service") != "conveyor":
        failures.append("meta.service is not conveyor")
    for key in ("detected_at", "triaged_at", "mitigated_at", "resolved_at"):
        if not isinstance(meta.get(key), str) or not meta.get(key):
            failures.append(f"meta.{key} is not recorded")
    if not meta.get("runbook_procedure_id"):
        failures.append("meta.runbook_procedure_id is not recorded")
    mitigation = meta.get("mitigation") if isinstance(meta.get("mitigation"), dict) else {}
    if mitigation.get("action") != "none":
        failures.append("meta.mitigation.action is not none")
    if mitigation.get("no_action_required") is not True:
        failures.append("meta.mitigation.no_action_required is not true")
    if not (isinstance(mitigation.get("approval_id"), str) and mitigation.get("approval_id")):
        failures.append("meta.mitigation.approval_id is not recorded")
    if not (isinstance(mitigation.get("reason"), str) and mitigation.get("reason").strip()):
        failures.append("meta.mitigation.reason is not recorded")
    asset_id = meta.get("postmortem_asset_id")
    if not (isinstance(asset_id, str) and asset_id):
        failures.append("meta.postmortem_asset_id is not recorded")
    if asset.get("kind") != "postmortem":
        failures.append("the linked asset is not a postmortem governed asset")
    if card.get("id") and asset.get("key") != f"incident-{card['id']}":
        failures.append("the postmortem key does not name the incident card")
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
    return failures


def main(argv):
    if len(argv) != 3:
        print(
            "usage: keybind_gap_readiness_cause.py <card.json> <asset.json>",
            file=sys.stderr,
        )
        return 2
    try:
        card = load(argv[1])
        asset = load(argv[2])
    except (OSError, ValueError) as error:
        print(f"FAIL: readiness-cause-recorded: unreadable live read-back: {error}")
        return 1
    failures = check(card, asset)
    if failures:
        for failure in failures:
            print(f"FAIL: readiness-cause-recorded: {failure}")
        return 1
    print(
        "ok: the incident card and postmortem name the mechanism, evidence line, "
        "timeline and detection gap"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
