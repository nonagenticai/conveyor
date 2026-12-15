#!/usr/bin/env python3
"""Witness for svc-29.4 (CONTRADICTED): dev.open accepts an unclaimed, unpushed lane.

Criterion: "Given no claimed issue and no pushed lane / When dev.open is invoked / Then the
call is refused / And no lane or claim row is written."

`dev.open` composes `development_projects.charter`, which validates only non-empty strings and
an optional `issue_ref` shape; there is no claim check, no pushed-lane check, and `issue_ref`
may be omitted. The handler writes both rows via `store::project::insert_project_tx` and
`store::development::insert_tx`. The test helper opens a project with a fresh random lane and
no `issue_ref` and expects success. This focused test asserts the positive criterion: the
charter requires a claimed issue / pushed lane before writing. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "development.rs"
TEST = ROOT / "crates" / "actions" / "tests" / "dev_family.rs"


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


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("async fn development_projects_charter(")
    rest = text[start:]
    marker = re.search(r"\n(?:async fn |#\[crate::action)", rest[len("async fn development_projects_charter(") :])
    end = len(text) if marker is None else start + len("async fn development_projects_charter(") + marker.start()
    body = text[start:end]
    code = code_only(body)
    # Neither comments nor string literals can satisfy a guard: guard against real code constructs only.
    guard_code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)

    # A real code construct on non-comment, non-string lines (call/field/assignment/condition).
    claim_gate = re.search(
        r"(?:[=(]\s*[^;\n]*(?:claim|pushed))"
        r"|(?:\b(?:claim|pushed)[A-Za-z0-9_]*\s*(?:\(|\.|::|=|\?))"
        r"|(?:\b(?:if|match|let|return|assert)[^\n;]*\b(?:claim|pushed))",
        guard_code,
        re.IGNORECASE,
    ) is not None

    issue_ref_required = False
    issue_match = re.search(r"\blet\s+issue_ref\b", guard_code)
    if issue_match:
        snippet = guard_code[issue_match.start() : issue_match.start() + 1500]
        for stop in ("let acceptance", "let gate_set"):
            if stop in snippet:
                snippet = snippet[: snippet.index(stop)]
        issue_ref_required = "None => None" not in snippet

    # The real row-writing path of dev.open: project row + development_project row.
    inserts = (
        "store::project::insert_project_tx(" in guard_code
        or "store::development::insert_tx(" in guard_code
    )
    refusal_present = (
        re.search(r"ActionError::new|return Err\(|\binvalid\(", guard_code) is not None
    )

    # Requiring issue_ref alone is not a claim/pushed-lane guard: the OK branch needs the guard
    # code construct plus a refusal path, alongside the real row-writing path.
    if claim_gate and refusal_present and inserts:
        print("OK svc-29.4: dev.open refuses an unclaimed, unpushed lane before writing rows")
        return 0

    print(
        "CONTRADICTED svc-29.4: dev.open (development_projects.charter) accepts a fabricated "
        "lane with no claimed issue and no pushed-lane check, and writes project rows"
    )
    for offset, line in enumerate(text.splitlines(), 1):
        if "let issue_ref = match input.issue_ref.as_deref()" in line or "None => None," in line:
            print(f"  {SOURCE.relative_to(ROOT)}:{offset}: {line.strip()}")
        if "store::project::insert_project_tx(" in line or "store::development::insert_tx(" in line:
            print(f"  {SOURCE.relative_to(ROOT)}:{offset}: {line.strip()}")
    if not claim_gate:
        print("  (no code construct checking `claim` or `pushed` in the charter handler)")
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
