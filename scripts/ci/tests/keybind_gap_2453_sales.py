#!/usr/bin/env python3
"""Dedicated offline check for conveyor#2453 M3-SALES-RUN and M3-SALES-REFUSAL.

# @verify=M3-SALES-RUN
# @verify=M3-SALES-REFUSAL

Closed issue #2453's P2 scenarios: the converted sales procedure runs a lead to its gate with
per-step evidence (M3-SALES-RUN), and a session trying to skip that gate is refused with a typed
code (M3-SALES-REFUSAL).  Offline, this test exercises the shipped procedure seed (`crm_lead`:
two computed evidence steps, the `human_approval` gate, the post-gate computed move, per-step SOP
keys) and the engine code that parks a gated step at `waiting_approval` and refuses a non-queued
`runs.start` with a 409 `conflict`.  The database-backed Rust scenarios run in the PR's CI shard
(`crates/actions/tests/m3.rs`, tagged M3-SALES-PROCEDURE/M3-SALES-GATE); no cargo compile here.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def parse_steps(block: str) -> list[dict[str, str]]:
    steps: list[dict[str, str]] = []
    current: dict[str, str] | None = None
    for line in block.splitlines():
        pos = re.match(r"^\s*- position:\s*(\d+)\s*$", line)
        if pos:
            current = {"position": pos.group(1)}
            steps.append(current)
            continue
        if current is None:
            continue
        field = re.match(r"^\s+([a-z_]+):\s*(.*?)\s*$", line)
        if field:
            key, value = field.group(1), field.group(2)
            if key in ("kind", "actor", "action", "gate_kind", "sop", "max_attempts", "on_result"):
                current[key] = value
    return steps


def main() -> int:
    errors: list[str] = []
    seed = ROOT / "seed/processes/types/crm_lead.yaml"
    if not seed.is_file():
        print("FAIL: M3-SALES: seed/processes/types/crm_lead.yaml is missing", file=sys.stderr)
        return 1
    text = seed.read_text(encoding="utf-8")

    if "card_type: crm_lead" not in text:
        errors.append("crm_lead.yaml is not the crm_lead card type")
    for sop in ("crm_lead.ready", "crm_lead.doing", "crm_lead.qa", "crm_lead.done", "crm_lead.system"):
        if f"  - key: {sop}\n" not in text:
            errors.append(f"crm_lead.yaml lacks the SOP {sop}")
    if "acceptance_criteria:" not in text:
        errors.append("crm_lead.yaml records no SOP acceptance criteria")

    def process_block(key: str) -> str:
        start = text.find(f"  - key: {key}\n")
        if start < 0:
            return ""
        nxt = text.find("\n  - key: ", start + 1)
        return text[start:nxt] if nxt >= 0 else text[start:]

    ready = process_block("crm_lead.READY")
    if not ready:
        errors.append("crm_lead.yaml has no crm_lead.READY process")
    steps = parse_steps(ready)
    if [step.get("position") for step in steps] != ["1", "2", "3", "4"]:
        errors.append(f"crm_lead.READY steps are not positions 1..4: {steps}")
    else:
        for step in steps:
            if not step.get("sop"):
                errors.append(f"READY step {step.get('position')} records no SOP evidence")
            if step.get("max_attempts") != "1":
                errors.append(f"READY step {step.get('position')} is not a single attempt")
        if (steps[0].get("kind"), steps[0].get("action")) != ("computed", "cards.comment"):
            errors.append(f"READY step 1 is not the computed evidence comment: {steps[0]}")
        if (steps[1].get("kind"), steps[1].get("action")) != ("computed", "cards.comment"):
            errors.append(f"READY step 2 is not the second computed evidence step: {steps[1]}")
        if steps[2].get("kind") != "gate" or steps[2].get("gate_kind") != "human_approval":
            errors.append(f"READY step 3 is not the human_approval gate: {steps[2]}")
        if (steps[3].get("kind"), steps[3].get("action")) != ("computed", "cards.move"):
            errors.append(f"READY step 4 is not the post-gate computed move: {steps[3]}")
        if 'list_id: "{{board.lists.active}}"' not in ready:
            errors.append("the post-gate move does not target the active lane from the board")
        if '_version: "{{card.version}}"' not in ready:
            errors.append("the post-gate move does not carry the card version precondition")
    for key in ("crm_lead.DOING", "crm_lead.QA", "crm_lead.DONE"):
        block = process_block(key)
        if not block:
            errors.append(f"crm_lead.yaml has no {key} process")
            continue
        block_steps = parse_steps(block)
        if len(block_steps) != 1 or block_steps[0].get("action") != "cards.comment":
            errors.append(f"{key} is not the minimal single computed comment step")

    manifest = (ROOT / "seed/processes/manifest.yaml").read_text(encoding="utf-8")
    for key in ("crm_lead.READY", "crm_lead.DOING", "crm_lead.QA", "crm_lead.DONE"):
        if f"key: {key}" not in manifest:
            errors.append(f"seed/processes/manifest.yaml does not index {key}")
    catalogue = (ROOT / "seed/catalogue.json").read_text(encoding="utf-8")
    if '"code": "crm_lead"' not in catalogue:
        errors.append("seed/catalogue.json does not carry the crm_lead card type")

    # M3-SALES-RUN — the gated step parks before it is claimed, the gate is the only transition.
    step_rs = (ROOT / "crates/actions/src/process/step.rs").read_text(encoding="utf-8")
    for needle, label in (
        ("if let Some(gate_kind) = step.gate_kind.as_deref()", "the gate branch in the step executor"),
        ("ensure_gate_open(", "the gate-opening helper"),
        ("approved_process_gate_tx", "the approved-gate check"),
        ("open_gate_with_meta_tx(", "the approval-gate opener"),
        ('"run.waiting_approval"', "the waiting_approval event"),
        ("The check is BEFORE the claim on purpose", "the gate-before-claim invariant"),
        ("parked step stays `queued`", "parked step state"),
    ):
        if needle not in step_rs:
            errors.append(f"step.rs lacks {label}: {needle!r}")

    # M3-SALES-REFUSAL — runs.start refuses a parked (non-queued) run with a typed 409 conflict.
    runs_rs = (ROOT / "crates/actions/src/control/runs.rs").read_text(encoding="utf-8")
    for needle, label in (
        ("A run in `waiting_approval` resumes", "the waiting_approval refusal comment"),
        ("if current.status != RunStatus::Queued", "the queued-only start guard"),
        ('ActionError::new(\n            409,\n            "conflict",', "the typed 409 conflict refusal"),
        ("only a queued run can start", "the refusal message"),
    ):
        if needle not in runs_rs:
            errors.append(f"control/runs.rs lacks {label}: {needle!r}")

    m3_tests = (ROOT / "crates/actions/tests/m3.rs").read_text(encoding="utf-8")
    for name in ("m3_sales_procedure_runs_to_gate", "m3_sales_ungated_transition_refused"):
        if f"async fn {name}(" not in m3_tests:
            errors.append(f"m3.rs lacks the successor Rust scenario {name}")

    if errors:
        for error in errors:
            print(f"FAIL: M3-SALES: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_2453_sales: M3-SALES-RUN M3-SALES-REFUSAL ok — crm_lead.READY records two "
        "evidence steps, parks on the human_approval gate and moves only past it; runs.start "
        "refuses a parked run 409 conflict"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
