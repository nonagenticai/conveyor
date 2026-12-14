#!/usr/bin/env python3
"""Witness for svc-25.2 (CONTRADICTED): schema-invalid tools.call writes a tool_call row.

Criterion: "Given a call whose input violates the closed schema / When tools.call is invoked /
Then the call is refused with a 422 / And no backend call and no tool_call row occur."

The broker does refuse with 422 before the backend, but then the schema-invalid branch calls
`record_refusal`, which inserts a `tool_call` row with `status: "refused"`. This focused test
scopes the check to the tools.call schema-refusal path (`record_refusal` in `broker.rs`): the
branch must return without calling a row-writing helper, and any helper it calls must not
write a `refused` tool_call row. It FAILS at the lane head and passes when that path is fixed.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "broker.rs"


def code_only(text: str) -> str:
    """Strip Rust line/block comments while keeping string literals."""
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


def brace_block(text: str, marker: str) -> str:
    start = text.index(marker)
    open_at = text.index("{", start)
    depth = 0
    for index in range(open_at, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[open_at : index + 1]
    raise AssertionError(f"unterminated block for {marker}")


def line_of(text: str, index: int) -> tuple[int, str]:
    line_no = text[:index].count("\n") + 1
    return line_no, text.splitlines()[line_no - 1].strip()


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("let errors = validate_input(&tool.input_schema, &call.input);")
    tail = text[start:]
    end = start + tail.index("return Err(error);") + len("return Err(error);")
    branch = text[start:end]
    branch_code = code_only(branch)

    calls_record_refusal = re.search(r"\brecord_refusal\s*\(", branch_code) is not None
    writes_direct = re.search(r"\binsert_call\s*\(", branch_code) is not None

    refusal_fn_code = ""
    refusal_writes_row = False
    if calls_record_refusal:
        try:
            refusal_fn = brace_block(text, "async fn record_refusal(")
        except ValueError:
            refusal_fn = ""
        refusal_fn_code = code_only(refusal_fn)
        refusal_writes_row = (
            re.search(r"\b(?:insert_call|write_refusal_ledger)\s*\(", refusal_fn_code) is not None
            and (
                'status: "refused"' in refusal_fn_code
                or "NewToolCall" in refusal_fn_code
            )
        )

    contradiction = writes_direct or (calls_record_refusal and refusal_writes_row)
    if not contradiction:
        print("OK svc-25.2: a tools.call schema refusal writes no tool_call row")
        return 0

    print(
        "CONTRADICTED svc-25.2: tools.call refuses schema-invalid input with 422 before the "
        "backend but records a `refused` tool_call ledger row"
    )
    for token in ("let errors = validate_input", "record_refusal(pool", "return Err(error);"):
        pos = text.find(token, start)
        if 0 <= pos < end:
            line_no, line = line_of(text, pos)
            print(f"  {SOURCE.relative_to(ROOT)}:{line_no}: {line}")
    if calls_record_refusal and refusal_writes_row:
        for token in ("async fn record_refusal(", 'status: "refused",', "store::tool::insert_call("):
            pos = text.find(token)
            if pos >= 0:
                line_no, line = line_of(text, pos)
                print(f"  {SOURCE.relative_to(ROOT)}:{line_no}: {line}")
    print(
        "test note: crates/actions/tests/tool_input_schema.rs only unit-tests validate_input; "
        "crates/actions/tests/tool_platform.rs:1232-1292 asserts 422 and zero backend hits but "
        "never asserts the tool_call ledger is empty"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
