#!/usr/bin/env python3
"""Witness for svc-06.4 (CONTRADICTED): superseding mutates the predecessor row and version.

Criterion: "Given an approved artefact at version 1 / When a successor artefact supersedes it
/ Then the successor links to the predecessor by pinned id / And the predecessor row and
version are unchanged."

The successor links by `supersedes_id = id`, but `supersede_artifact_tx` also runs an UPDATE on
the predecessor that sets `status = 'superseded'`, `superseded_by_id`, and `version = version
+ 1`. This focused test asserts the positive criterion: no mutation of the predecessor row or
version. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "store" / "src" / "architecture.rs"


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("pub async fn supersede_artifact_tx(")
    end = text.index("\npub async fn ", start + 1)
    body = text[start:end]

    match = re.search(
        r"UPDATE architecture_artifact\s+SET status = 'superseded'[^;]*version = version \+ 1",
        body,
        re.S,
    )

    if not match:
        print("OK svc-06.4: superseding leaves the predecessor row and version unchanged")
        return 0

    print(
        "CONTRADICTED svc-06.4: superseding an artefact mutates the predecessor row "
        "(`status = 'superseded'`, `superseded_by_id`, `version = version + 1`), violating "
        "'the predecessor row and version are unchanged'"
    )
    absolute = start + match.start()
    line_no = text[:absolute].count("\n") + 1
    update_line = text.splitlines()[line_no - 1].strip()
    print(f"  {SOURCE.relative_to(ROOT)}:{line_no}: {update_line}")
    for offset in range(line_no - 1, min(line_no + 3, len(text.splitlines()))):
        print(f"  {SOURCE.relative_to(ROOT)}:{offset + 1}: {text.splitlines()[offset].strip()}")
    print(
        "test note: crates/actions/tests/architecture_supersede_entries.rs asserts entry copy "
        "and reapproval only; it never asserts the predecessor row or version"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
