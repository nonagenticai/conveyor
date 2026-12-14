#!/usr/bin/env python3
"""Witness for svc-10.4 (CONTRADICTED): completion without evidence returns 422, not 409.

Criterion: "Given a card whose completion requires a proof / When the card is moved to its done
state with no evidence linked / Then the call is refused with a 409 / And the card is not
marked done."

The done gate refuses before the move (the card is not marked done), but its refusals use HTTP
422 (`card_done_criteria_unmet`, `card_done_evidence_missing`, `work_package_evidence_unmet`).
This focused test asserts the positive criterion: the status is 409. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "board" / "cards.rs"
TEST = ROOT / "crates" / "actions" / "tests" / "card_done_gate.rs"


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("async fn assert_card_done_tx(")
    end = text.index("\n#[", start)
    body = text[start:end]

    codes = re.findall(r'ActionError::new\(\s*(\d+),\s*"(card_done_[a-z_]+|work_package_evidence_unmet)"', body)
    statuses = {int(status) for status, _ in codes}

    if statuses == {409}:
        print("OK svc-10.4: completion without evidence is refused with 409")
        return 0

    print(
        "CONTRADICTED svc-10.4: completion without evidence is refused with HTTP "
        f"{sorted(statuses)} instead of the required 409; the card is not moved to done"
    )
    for offset, line in enumerate(text.splitlines(), 1):
        if any(code in line for _, code in codes) and "ActionError::new" in line:
            print(f"  {SOURCE.relative_to(ROOT)}:{offset}: {line.strip()}")
    test = TEST.read_text(encoding="utf-8")
    shown = 0
    for offset, line in enumerate(test.splitlines(), 1):
        if "assert_eq!(refused.status, 422" in line and shown < 3:
            print(f"  {TEST.relative_to(ROOT)}:{offset}: {line.strip()}")
            shown += 1
    print("corroboration: the named Verification test asserts 422, not the doc's 409")
    return 1


if __name__ == "__main__":
    sys.exit(main())
