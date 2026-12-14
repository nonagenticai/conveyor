#!/usr/bin/env python3
"""Witness for svc-01.3 (CONTRADICTED): precondition refusal answers 412, not 409.

Criterion: "Given an existing portfolio with version 3 / When portfolios.update is invoked
without a matching If-Match / Then the call is refused with a 409 / And the stored row keeps
version 3."

The precondition error constructors return HTTP 412 (`precondition-failed`), and the named
test asserts 412. This focused test asserts the positive criterion: the stale/missing
precondition refusal is 409. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
INVOKE = ROOT / "crates" / "actions" / "src" / "invoke.rs"
TEST = ROOT / "crates" / "actions" / "tests" / "portfolio.rs"


def main() -> int:
    text = INVOKE.read_text(encoding="utf-8")
    statuses = []
    for name in ("precondition", "precondition_with", "precondition_slug_with"):
        match = re.search(
            rf"pub fn {name}\([^)]*\)[^{{]*\{{\s*(?:let mut error = )?Self::new\((\d+)",
            text,
            re.S,
        )
        if match:
            statuses.append((name, int(match.group(1))))

    if not statuses:
        print(
            "PATH-CHANGED svc-01.3: none of the precondition constructors (precondition / "
            "precondition_with / precondition_slug_with) matched in "
            f"{INVOKE.relative_to(ROOT)}; the cited path changed and needs re-audit"
        )
        return 2

    if all(status == 409 for _, status in statuses):
        print("OK svc-01.3: a missing/stale If-Match is refused with 409")
        return 0

    print(
        "CONTRADICTED svc-01.3: a missing or stale If-Match on portfolios.update is refused "
        f"with {statuses[0][1]} `precondition-failed`, not 409"
    )
    for name, status in statuses:
        for offset, line in enumerate(text.splitlines(), 1):
            if f"pub fn {name}(" in line:
                print(f"  {INVOKE.relative_to(ROOT)}:{offset}: {line.strip()}")
        for offset, line in enumerate(text.splitlines(), 1):
            if f"Self::new({status}," in line and "precondition" in line:
                print(f"  {INVOKE.relative_to(ROOT)}:{offset}: {line.strip()}")
                break
    test = TEST.read_text(encoding="utf-8")
    for offset, line in enumerate(test.splitlines(), 1):
        if "assert_eq!(stale.status, 412" in line:
            print(f"  {TEST.relative_to(ROOT)}:{offset}: {line.strip()}")
    print(
        "corroboration: the version-preservation clause holds (VersionMismatch returns before "
        "any UPDATE in crates/store/src/portfolio.rs)"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
