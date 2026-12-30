#!/usr/bin/env python3
"""Offline negative fixture for the #1917 P3 cause-recorded checker (gap unit #3422).

Runs scripts/ci/tests/keybind_gap_readiness_cause.py over the committed live read-backs
(2026-12-23-incident-card-readback.json, 2026-12-23-postmortem-readback.json and
2026-12-23-approval-readback.json) and proves it accepts the complete record and refuses every
mutation of those committed documents that loses the cause, the evidence line, the timeline,
the detection gap, the linked postmortem or the approved human no-action gate. No network, no
database, no clock.

Usage: python3 -I scripts/ci/tests/test_keybind_gap_readiness_cause.py
"""
from __future__ import annotations

import copy
import importlib.util
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EVIDENCE = ROOT / "docs" / "evidence" / "readiness"


def load_checker():
    spec = importlib.util.spec_from_file_location(
        "keybind_gap_readiness_cause", HERE / "keybind_gap_readiness_cause.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.modules["keybind_gap_readiness_cause"] = module
    spec.loader.exec_module(module)
    return module


def load_json(name):
    return json.loads((EVIDENCE / name).read_text(encoding="utf-8"))


def main():
    checker = load_checker()
    errors = []

    card_doc = load_json("2026-12-23-incident-card-readback.json")
    asset_doc = load_json("2026-12-23-postmortem-readback.json")
    approval_doc = load_json("2026-12-23-approval-readback.json")

    good = checker.check(card_doc, asset_doc, approval_doc)
    if good:
        errors.append(f"the committed read-backs were refused: {good}")

    def reject(card, asset, approval, label):
        if not checker.check(card, asset, approval):
            errors.append(f"mutation {label!r} was accepted")

    def card_copy():
        return copy.deepcopy(card_doc)

    def asset_copy():
        return copy.deepcopy(asset_doc)

    def approval_copy():
        return copy.deepcopy(approval_doc)

    card = card_copy()
    card["card"]["meta"]["mitigation"]["action"] = "ops.k8s_restart"
    reject(card, asset_doc, approval_doc, "a cluster-write mitigation")

    card = card_copy()
    card["card"]["meta"]["mitigation"]["no_action_required"] = False
    reject(card, asset_doc, approval_doc, "no_action_required false")

    card = card_copy()
    card["card"]["meta"]["resolved_at"] = None
    reject(card, asset_doc, approval_doc, "unresolved incident")

    card = card_copy()
    card["card"]["card_type_code"] = "task"
    reject(card, asset_doc, approval_doc, "non-incident card")

    card = card_copy()
    card["card"]["id"] = None
    reject(card, asset_doc, approval_doc, "card id missing")

    card = card_copy()
    card["card"]["meta"]["mitigation"]["approval_id"] = None
    reject(card, asset_doc, approval_doc, "approval id missing")

    asset = asset_copy()
    asset["kind"] = "sop"
    reject(card_doc, asset, approval_doc, "non-postmortem asset")

    asset = asset_copy()
    asset["key"] = "incident-someone-else"
    reject(card_doc, asset, approval_doc, "postmortem key mismatch")

    asset = asset_copy()
    asset["id"] = "01a2a2f3-0000-7000-8000-000000000000"
    reject(card_doc, asset, approval_doc, "postmortem asset id mismatch")

    asset = asset_copy()
    asset["links"]["incident_card_id"] = "01a2a2f2-0000-7000-8000-000000000000"
    reject(card_doc, asset, approval_doc, "postmortem link mismatch")

    committed_body = asset_doc["body"]
    for needle, label in (
        ("Mechanism:", "missing mechanism"),
        ("Evidence line:", "missing evidence line"),
        ("Timeline:", "missing timeline"),
        ("Detection gap:", "missing detection gap"),
        ("9.013710261", "missing the measured evidence value"),
    ):
        if needle not in committed_body:
            errors.append(f"the committed postmortem body lacks {needle!r} to mutate")
            continue
        asset = asset_copy()
        asset["body"] = committed_body.replace(needle, "")
        reject(card_doc, asset, approval_doc, label)

    approval = approval_copy()
    approval["items"] = []
    reject(card_doc, asset_doc, approval, "approval read-back missing")

    approval = approval_copy()
    approval["items"][0]["status"] = "pending"
    reject(card_doc, asset_doc, approval, "approval not approved")

    approval = approval_copy()
    approval["items"][0]["gate"] = "ops.deploy"
    reject(card_doc, asset_doc, approval, "approval wrong gate")

    approval = approval_copy()
    approval["items"][0]["target"] = "incident/someone-else/no-action-required"
    reject(card_doc, asset_doc, approval, "approval wrong target")

    approval = approval_copy()
    approval["items"][0]["card_id"] = "01a2a2f2-0000-7000-8000-000000000000"
    reject(card_doc, asset_doc, approval, "approval wrong card")

    approval = approval_copy()
    approval["items"][0]["proposed_input"]["action"] = "restart"
    reject(card_doc, asset_doc, approval, "approval proposed a cluster write")

    approval = approval_copy()
    approval["items"][0]["proposed_input"]["no_action_required"] = False
    reject(card_doc, asset_doc, approval, "approval proposed no_action_required false")

    approval = approval_copy()
    approval["items"][0]["decisions"][0]["decided_by_kind"] = "agent"
    reject(card_doc, asset_doc, approval, "approval decided by an agent")

    approval = approval_copy()
    approval["items"][0]["decisions"][0]["approver"] = "someone-else"
    reject(card_doc, asset_doc, approval, "approval decided by the wrong account")

    approval = approval_copy()
    approval["items"][0]["decisions"][0]["decision"] = "reject"
    reject(card_doc, asset_doc, approval, "approval rejected")

    if errors:
        for error in errors:
            print(f"FAIL: readiness-cause-recorded fixture: {error}")
        return 1
    print(
        "ok: the readiness-cause-recorded checker accepts the committed read-backs and refuses "
        "a mutated postmortem, a wrong or missing approval and an unlinked asset"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
