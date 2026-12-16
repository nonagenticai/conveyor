#!/usr/bin/env python3
"""Witness for svc-31.2 (CONTRADICTED): lead.capture accepts a lead with no consent or owner.

Criterion: "Given a lead with no consent record or no accountable seat / When the target lead
intake is invoked / Then the call is refused with a 422 / And no campaign or lead row is written."

The shipped lead intake action `lead.capture` (#2377 U3) declares `LeadCaptureIn` with address,
source, name, message, site, locale, utm, board_id, list_id and meta — no consent record and no
owner — and its handler validates only address/source/caps, then inserts the lead card and
`lead_capture` row. It never refuses with 422 for a missing consent or owner. This focused check
asserts the positive criterion on the shipped handler path; it FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LEAD = ROOT / "crates" / "actions" / "src" / "lead.rs"


def struct_block(text: str, marker: str) -> str:
    start = text.index(marker)
    end = text.index("\n}", start)
    return text[start:end]


def main() -> int:
    lead = LEAD.read_text(encoding="utf-8")
    input_block = struct_block(lead, "pub struct LeadCaptureIn {")
    fields = re.findall(r"^\s*pub\s+([a-z_0-9]+)\s*:", input_block, re.MULTILINE)
    consent_or_owner = [name for name in fields if "consent" in name or "owner" in name]
    validation = re.search(
        r'\b(?:consent|owner)[a-z_]*\b[^\n]*(?:invalid|required|refus|422)|'
        r'(?:invalid|required|refus|422)[^\n]*\b(?:consent|owner)[a-z_]*\b',
        lead,
        re.IGNORECASE,
    )
    writes_rows = "lead_capture" in lead and "store::card::create_card_tx" in lead
    records_input = "Ok(HandlerOutput::created(LeadCaptureOut {" in lead

    if consent_or_owner or validation:
        print("OK svc-31.2: lead.capture requires a consent record or accountable owner")
        return 0

    print(
        "CONTRADICTED svc-31.2: lead.capture accepts a lead with no consent record or owner — "
        "LeadCaptureIn has no consent/owner field and the handler validates only address, source "
        "and caps, then writes the lead card and lead_capture row instead of refusing with 422"
    )
    print(f"  input fields: {', '.join(fields)}")
    print(f"  writes_rows={writes_rows} records_input={records_input}")
    base = lead.splitlines()
    for marker in ("pub struct LeadCaptureIn {", 'name = "lead.capture"', "INSERT INTO lead_capture"):
        for offset, line in enumerate(base, 1):
            if marker in line:
                print(f"  crates/actions/src/lead.rs:{offset}: {line.strip()}")
                break
    return 1


if __name__ == "__main__":
    sys.exit(main())
