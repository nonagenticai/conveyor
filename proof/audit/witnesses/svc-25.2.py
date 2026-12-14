#!/usr/bin/env python3
"""Witness for svc-25.2 (CONTRADICTED): schema-invalid tools.call writes a tool_call row.

Criterion: "Given a call whose input violates the closed schema / When tools.call is invoked /
Then the call is refused with a 422 / And no backend call and no tool_call row occur."

The broker does refuse with 422 before the backend, but then calls `record_refusal`, which
inserts a `tool_call` row with `status: "refused"`. This focused test asserts the positive
criterion: the schema-invalid branch must return before any `record_refusal` / `insert_call`
write. It FAILS at the lane head.
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "broker.rs"


def line_of(text: str, index: int) -> tuple[int, str]:
    line_no = text[:index].count("\n") + 1
    return line_no, text.splitlines()[line_no - 1].strip()


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("let errors = validate_input(&tool.input_schema, &call.input);")
    tail = text[start:]
    end = start + tail.index("return Err(error);") + len("return Err(error);")
    branch = text[start:end]

    writes_row = "record_refusal" in branch or "insert_call" in branch
    refusal_row = 'status: "refused"' in text

    if not writes_row and not refusal_row:
        print("OK svc-25.2: a schema refusal writes no tool_call row")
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
