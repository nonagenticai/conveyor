#!/usr/bin/env python3
"""Witness for svc-29.2 (CONTRADICTED): a non-green verdict is refused with 422, not 409.

Criterion: "Given a lane with no passing verdict at its head / When dev.merge is invoked /
Then the call is refused with a 409 / And no merge row is written."

When a CI step exists with a red verdict (a lane with no passing verdict at its head), the merge
gate refuses with 422 `ci_red`, not 409; only a missing CI step returns 409 `ci_missing`. This
focused test asserts the positive criterion: the non-green-verdict branch returns 409. It FAILS
at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "development.rs"
TEST = ROOT / "crates" / "actions" / "tests" / "development_project.rs"


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("async fn development_projects_merge_gate(")
    end = text.index("let review = find_gate(", start)
    body = text[start:end]
    normalized = re.sub(r"\s+", " ", body)

    match = re.search(
        r'ci_verdict\(&ci\.evidence\) != Some\(CiVerdict::Green\)\) \{ return Err\(ActionError::new\(\s*(\d+),\s*"([^"]+)"',
        normalized,
    )
    if not match:
        # Fallback: locate the branch directly in the unnormalised text.
        branch = re.search(
            r"if ci_verdict\(&ci\.evidence\) != Some\(CiVerdict::Green\)\s*\{\s*return Err\(ActionError::new\(\s*(\d+),\s*\"([^\"]+)\"",
            body,
        )
        status, code = (int(branch.group(1)), branch.group(2)) if branch else (None, None)
    else:
        status, code = int(match.group(1)), match.group(2)

    if status is None:
        print("CONTRADICTED svc-29.2: non-green CI branch not found; cannot verify 409 (witness failure)")
        return 1
    if status == 409:
        print("OK svc-29.2: the non-green CI refusal is 409")
        return 0

    print(
        f"CONTRADICTED svc-29.2: when CI has no passing verdict, dev.merge is refused with "
        f"{status} `{code}`, not the required 409"
    )
    for offset, line in enumerate(text.splitlines(), 1):
        if '"ci_missing"' in line or '"ci_red"' in line:
            print(f"  {SOURCE.relative_to(ROOT)}:{offset}: {line.strip()}")
    for offset, line in enumerate(TEST.read_text(encoding="utf-8").splitlines(), 1):
        if "assert_eq!(refusal.status, 422" in line or 'assert_eq!(refusal.code, "ci_red")' in line:
            print(f"  {TEST.relative_to(ROOT)}:{offset}: {line.strip()}")
    print("corroboration: the red-CI merge-gate integration test asserts 422 `ci_red`")
    return 1


if __name__ == "__main__":
    sys.exit(main())
