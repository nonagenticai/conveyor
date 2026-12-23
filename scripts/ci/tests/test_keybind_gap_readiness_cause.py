#!/usr/bin/env python3
"""Offline negative fixture for the #1917 P3 cause-recorded checker (gap unit #3422).

Proves scripts/ci/tests/keybind_gap_readiness_cause.py accepts a complete incident card and
postmortem and refuses every mutation that loses the cause, the evidence line, the detection
gap, the no-action mitigation or the linked postmortem. No network, no database, no clock.

Usage: python3 -I scripts/ci/tests/test_keybind_gap_readiness_cause.py
"""
from __future__ import annotations

import copy
import importlib.util
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent


def load_checker():
    spec = importlib.util.spec_from_file_location(
        "keybind_gap_readiness_cause", HERE / "keybind_gap_readiness_cause.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


INCIDENT_ID = "01a2a2f2-7cc0-7541-9e77-ed7f60b668c6"
ASSET_ID = "01a2a2f3-66d4-708b-9d39-9b60d5ee09f5"
BODY = (
    "Blameless postmortem.\n\n"
    "Mechanism: /health/ready ran store::ping plus a per-active-tenant imported_report fan-out; "
    "the record_snapshot statement took 9.013710261 s.\n\n"
    "Evidence line: sqlx::query slow statement ... elapsed:9.013710261s at 18:39:01Z.\n\n"
    "Timeline: 18:37Z public 503 with zero endpoints; 18:39Z deployment 2/2 ready.\n\n"
    "Detection gap: the probe budget (1 s) was tighter than the measured 0.78-1.39 s latency.\n"
)


def good_card():
    return {
        "card": {
            "id": INCIDENT_ID,
            "card_type_code": "incident",
            "meta": {
                "service": "conveyor",
                "severity": "sev1",
                "detected_at": "2026-12-23T12:48:49Z",
                "triaged_at": "2026-12-23T12:48:56Z",
                "mitigated_at": "2026-12-23T12:49:41Z",
                "resolved_at": "2026-12-23T12:49:55Z",
                "runbook_procedure_id": "01a1f7f4-73c9-7048-b522-a456390a7434",
                "postmortem_asset_id": ASSET_ID,
                "mitigation": {
                    "action": "none",
                    "no_action_required": True,
                    "approval_id": "01a2a2f2-adf7-7d33-815c-37011a3ed1fc",
                    "reason": "the readiness fix landed outside the incident lifecycle",
                },
            },
        }
    }


def good_asset():
    return {
        "id": ASSET_ID,
        "kind": "postmortem",
        "key": f"incident-{INCIDENT_ID}",
        "title": "Postmortem: conveyor serves 503",
        "body": BODY,
    }


def main():
    checker = load_checker()
    assert checker.check(good_card(), good_asset()) == [], "the complete fixture must pass"

    def reject(card, asset, label):
        failures = checker.check(card, asset)
        assert failures, f"mutation {label!r} was accepted"

    card = good_card()
    card["card"]["meta"]["mitigation"]["action"] = "ops.k8s_restart"
    reject(card, good_asset(), "a cluster-write mitigation")

    card = good_card()
    card["card"]["meta"]["mitigation"]["no_action_required"] = False
    reject(card, good_asset(), "no_action_required false")

    card = good_card()
    card["card"]["meta"]["resolved_at"] = None
    reject(card, good_asset(), "unresolved incident")

    card = good_card()
    card["card"]["card_type_code"] = "task"
    reject(card, good_asset(), "non-incident card")

    asset = good_asset()
    asset["kind"] = "sop"
    reject(good_card(), asset, "non-postmortem asset")

    asset = good_asset()
    asset["key"] = "incident-someone-else"
    reject(good_card(), asset, "postmortem key mismatch")

    for needle, label in (
        ("Mechanism:", "missing mechanism"),
        ("Evidence line:", "missing evidence line"),
        ("Detection gap:", "missing detection gap"),
        ("9.013710261", "missing the measured evidence value"),
    ):
        asset = good_asset()
        asset["body"] = BODY.replace(needle, "")
        reject(good_card(), asset, label)

    print(
        "ok: the readiness-cause-recorded checker accepts the complete record and refuses "
        "a mutated postmortem, a cluster-write mitigation and an unlinked asset"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
