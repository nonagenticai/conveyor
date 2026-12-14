#!/usr/bin/env python3
"""Witness for svc-20.2 (CONTRADICTED): metrics.threshold_update does not refuse without evidence.

Criterion: "Given a C0–C5 threshold with no crossing measurement / When
metrics.threshold_update is invoked to change the level / Then the call is refused / And the
stored threshold is unchanged."

The handler validates the threshold shape and inserts a new row unconditionally; it never
reads a crossing measurement. This focused test asserts the positive criterion (a refusal guard
tied to measured evidence before the insert) against the shipped handler source. It FAILS at
the lane head and passes only when the criterion is implemented.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "metrics" / "mod.rs"


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("async fn metrics_threshold_update(")
    rest = text[start:]
    marker = re.search(r"\n(?:#\[crate::action|async fn )", rest[len("async fn metrics_threshold_update(") :])
    end = len(text) if marker is None else start + len("async fn metrics_threshold_update(") + marker.start()
    body = text[start:end]

    has_evidence_read = re.search(r"cross|evidence|measurement", body, re.IGNORECASE) is not None
    inserts = "insert_threshold_tx(" in body
    refusal_before_insert = False
    insert_at = body.find("insert_threshold_tx(")
    if insert_at > 0:
        prefix = body[:insert_at]
        refusal_before_insert = (
            re.search(r"ActionError::new\((?:409|422)", prefix) is not None
            and re.search(r"cross|evidence|measurement", prefix, re.IGNORECASE) is not None
        )

    if has_evidence_read and (not inserts or refusal_before_insert):
        print("OK svc-20.2: threshold update consults measured evidence before changing the level")
        return 0

    print(
        "CONTRADICTED svc-20.2: metrics.threshold_update validates the threshold shape and "
        "inserts a new version without reading any crossing measurement or refusing"
    )
    for token in ("validate_threshold", "insert_threshold_tx"):
        pos = body.find(token)
        if pos >= 0:
            line_no = text[: start + pos].count("\n") + 1
            line = text.splitlines()[line_no - 1].strip()
            print(f"  {SOURCE.relative_to(ROOT)}:{line_no}: {line}")
    print(
        "corroboration: crates/actions/tests/metrics.rs:151-181 calls metrics.threshold_update "
        "with no approvals and gets HTTP 200 version 1 -> 2 -> 3"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
