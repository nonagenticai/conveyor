#!/usr/bin/env python3
"""Witness for svc-29.1 (CONTRADICTED): a merge is not recorded against the CI head.

Criterion: "Given a claimed unit on a pushed lane / When dev.verify records a green verdict at
the lane head / And dev.merge is invoked / Then the merge is recorded against that exact head /
And the unit's evidence names the verdict."

The Merge step's evidence validation checks only that `merge_sha` is 40 hex characters; the
recording handler checks only that the merge gate is approved. Neither binds the recorded
merge_sha to the CI step's `sha` (the head the green verdict names). The existing integration
test passes a freshly random `merge_sha` different from the pipeline head. This focused test
asserts the positive criterion on non-comment code: the Merge path compares `merge_sha`
against the recorded CI head. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DOMAIN = ROOT / "crates" / "domain" / "src" / "development.rs"
ACTIONS = ROOT / "crates" / "actions" / "src" / "development.rs"
TEST = ROOT / "crates" / "actions" / "tests" / "development_project.rs"


def code_only(text: str) -> str:
    """Strip Rust line/block comments while keeping string literals, so a comment never satisfies a guard."""
    out: list[str] = []
    i = 0
    n = len(text)
    in_string = False
    while i < n:
        ch = text[i]
        nxt = text[i + 1] if i + 1 < n else ""
        if in_string:
            out.append(ch)
            if ch == "\\" and i + 1 < n:
                out.append(nxt)
                i += 2
                continue
            if ch == '"':
                in_string = False
            i += 1
            continue
        if ch == '"':
            in_string = True
            out.append(ch)
            i += 1
            continue
        if ch == "/" and nxt == "/":
            j = text.find("\n", i)
            if j < 0:
                break
            i = j
            continue
        if ch == "/" and nxt == "*":
            depth = 1
            i += 2
            while i < n and depth:
                if text.startswith("/*", i):
                    depth += 1
                    i += 2
                elif text.startswith("*/", i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def merge_arm(text: str) -> str:
    start = text.index("        Step::Merge => {")
    depth = 0
    for index in range(start, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[start : index + 1]
    raise AssertionError("unterminated Step::Merge arm")


def compares_merge_sha_to_head(code: str) -> bool:
    """Require a real comparison over merge_sha and a CI/head identifier on non-comment, non-string lines."""
    code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)
    head = r"(?:head|head_sha|ci_sha|ci\.evidence|ci_evidence|\.sha\b)"
    cmp = r"(?:==|!=|\.eq\(|\.ne\(|cmp\()"
    forward = re.search(rf"\bmerge_sha\b[^\n;]*{cmp}\s*[^\n;]*{head}", code, re.IGNORECASE)
    reverse = re.search(rf"{head}[^\n;]*{cmp}\s*[^\n;]*\bmerge_sha\b", code, re.IGNORECASE)
    return bool(forward or reverse)


def main() -> int:
    domain = DOMAIN.read_text(encoding="utf-8")
    domain_arm = merge_arm(domain)
    actions = ACTIONS.read_text(encoding="utf-8")
    record_start = actions.index("async fn development_projects_record_step(")
    merge_branch = actions[
        record_start : actions.index("let row = store::development::record_step_tx(", record_start)
    ]
    merge_branch = merge_branch[merge_branch.index("Step::Merge => {") :]

    domain_code = code_only(domain_arm)
    branch_code = code_only(merge_branch)
    ties_to_head = compares_merge_sha_to_head(domain_code) or compares_merge_sha_to_head(branch_code)
    # The handler might validate outside the Step::Merge slice; also inspect the whole
    # record_step handler's non-comment code for a merge_sha-vs-head comparison.
    record_end = actions.find("\n#[crate::action", record_start)
    record_code = code_only(actions[record_start : record_end if record_end > 0 else len(actions)])
    ties_in_handler = compares_merge_sha_to_head(record_code)

    if ties_to_head or ties_in_handler:
        print("OK svc-29.1: the Merge evidence is bound to the recorded CI head")
        return 0

    print(
        "CONTRADICTED svc-29.1: the Merge step accepts any 40-hex merge_sha and never binds it "
        "to the CI step's head sha (the head the green verdict names)"
    )
    for path, lines_of_interest in (
        (DOMAIN, domain_arm.splitlines()),
        (ACTIONS, merge_branch.splitlines()),
    ):
        base = path.read_text(encoding="utf-8")
        for line in lines_of_interest:
            if any(token in line for token in ("merge_sha", "hex(", "gate_approved", "find_gate")):
                for offset, full in enumerate(base.splitlines(), 1):
                    if full == line:
                        print(f"  {path.relative_to(ROOT)}:{offset}: {line.strip()}")
                        break
    test_text = TEST.read_text(encoding="utf-8")
    for offset, line in enumerate(test_text.splitlines(), 1):
        if "let merge_sha = head_sha();" in line or "json!({\"merge_sha\": merge_sha})" in line:
            print(f"  {TEST.relative_to(ROOT)}:{offset}: {line.strip()}")
    print(
        "corroboration: the test records merge_sha = a fresh Uuid::now_v7(), not the pipeline "
        "head, and the merge succeeds"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
