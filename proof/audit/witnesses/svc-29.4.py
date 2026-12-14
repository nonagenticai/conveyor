#!/usr/bin/env python3
"""Witness for svc-29.4 (CONTRADICTED): dev.open accepts an unclaimed, unpushed lane.

Criterion: "Given no claimed issue and no pushed lane / When dev.open is invoked / Then the
call is refused / And no lane or claim row is written."

`dev.open` composes `development_projects.charter`, which validates only non-empty strings and
an optional `issue_ref` shape; there is no claim check, no pushed-lane check, and `issue_ref`
may be omitted. The test helper opens a project with a fresh random lane and no `issue_ref`
and expects success. This focused test asserts the positive criterion: the charter requires a
claimed issue / pushed lane before writing. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "development.rs"
TEST = ROOT / "crates" / "actions" / "tests" / "dev_family.rs"


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("async fn development_projects_charter(")
    end = text.index("let row = store::development::insert_tx(", start)
    body = text[start:end]

    claim_gate = re.search(r"claim|pushed|ls-remote", body, re.IGNORECASE) is not None
    issue_required = re.search(r"None => None", body) is None and "issue_ref" in body
    inserts = "insert_project_tx(" in body

    if (claim_gate or issue_required) and (not inserts or claim_gate):
        print("OK svc-29.4: dev.open refuses an unclaimed, unpushed lane")
        return 0

    print(
        "CONTRADICTED svc-29.4: dev.open (development_projects.charter) accepts a fabricated "
        "lane with no claimed issue and no pushed-lane check, and writes project rows"
    )
    for offset, line in enumerate(text.splitlines(), 1):
        if "let issue_ref = match input.issue_ref.as_deref()" in line or "None => None," in line:
            print(f"  {SOURCE.relative_to(ROOT)}:{offset}: {line.strip()}")
        if "store::development::insert_tx(" in line:
            print(f"  {SOURCE.relative_to(ROOT)}:{offset}: {line.strip()}")
    if "claim" not in text.lower() and "pushed" not in text.lower():
        print("  (no `claim` or `pushed` check anywhere in crates/actions/src/development.rs)")
    test_lines = TEST.read_text(encoding="utf-8").splitlines()
    for offset, line in enumerate(test_lines, 1):
        if '"lane": format!("issue/1420-{tag}-{}"' in line:
            print(f"  {TEST.relative_to(ROOT)}:{offset}: {line.strip()} (no issue_ref)")
            break
    print(
        "corroboration: dev_family.rs `open()` invokes dev.open with a fresh lane and no "
        "issue_ref and expects success"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
