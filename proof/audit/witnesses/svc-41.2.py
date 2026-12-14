#!/usr/bin/env python3
"""Witness for svc-41.2 (CONTRADICTED): an unbound capability is not refused.

Criterion: "Given a capability with no published pack binding / When knowledge.query is
invoked / Then the call is refused / And no query reaches the knowledge service."

The code treats an unbound capability as an empty successful retrieval: `resolve_targets_tx`
sets `credential = None` when `packs.is_empty()`, and `retrieve` returns
`Ok(Retrieval { packs: [], hits: [], .. })`, so `knowledge.query` answers 200 with `hits: []`.
This focused test asserts the positive criterion (an error return on the empty-packs path). It
FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RETRIEVAL = ROOT / "crates" / "actions" / "src" / "knowledge" / "retrieval.rs"
QUERY = ROOT / "crates" / "actions" / "src" / "knowledge" / "query.rs"


def noncomment(text: str) -> str:
    return "\n".join(line for line in text.splitlines() if not line.strip().startswith("//"))


def brace_block_from(text: str, open_index: int) -> str:
    depth = 0
    for index in range(open_index, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text[open_index + 1 : index]
    return ""


def main() -> int:
    text = RETRIEVAL.read_text(encoding="utf-8")
    query = QUERY.read_text(encoding="utf-8")
    retr_code = noncomment(text)
    query_code = noncomment(query)

    empty_packs_none = re.search(
        r"let credential = if packs\.is_empty\(\) \{\s*None\s*\} else", retr_code
    ) is not None
    unbound_ok = re.search(
        r"let Some\(credential\) = &targets\.credential else \{\s*return Ok\(Retrieval",
        retr_code,
    ) is not None

    # Positive criterion 1: the knowledge.query handler refuses an empty pack set.
    handler_refuses_empty = False
    empty_in_handler = re.search(r"packs\.is_empty\s*\(\)", query_code)
    if empty_in_handler:
        window = query_code[max(0, empty_in_handler.start() - 300) : empty_in_handler.end() + 300]
        handler_refuses_empty = (
            re.search(r"ActionError::new|return Err\(|\.ok_or", window) is not None
        )

    # Positive criterion 2: resolve_targets_tx returns an error for an empty pack set.
    resolve_errors_on_empty = False
    empty_branch = re.search(r"if\s+packs\.is_empty\(\)\s*\{", retr_code)
    if empty_branch:
        block = brace_block_from(retr_code, retr_code.index("{", empty_branch.start()))
        resolve_errors_on_empty = re.search(r"\bErr\s*\(|ActionError|ok_or", block) is not None

    # Positive criterion 3: retrieve errors when there is no credential (unbound capability).
    retrieve_errors_without_credential = False
    credential_else = re.search(r"let Some\(credential\) = &targets\.credential else \{", retr_code)
    if credential_else:
        block = brace_block_from(retr_code, retr_code.index("{", credential_else.start()))
        retrieve_errors_without_credential = (
            re.search(r"\bErr\s*\(|ActionError|ok_or", block) is not None
        )

    if (
        handler_refuses_empty
        or resolve_errors_on_empty
        or retrieve_errors_without_credential
    ):
        print("OK svc-41.2: an unbound capability is refused before any retrieval")
        return 0

    print(
        "CONTRADICTED svc-41.2: an unbound capability (no pack binding) answers HTTP 200 with "
        "hits: [] instead of refusing the call"
    )
    for path, pattern in (
        (RETRIEVAL, r"packs\.is_empty\(\)|credential = None|return Ok\(Retrieval"),
        (QUERY, r"retrieval::retrieve|Ok\(HandlerOutput::ok\(KnowledgeQueryOut"),
    ):
        lines = path.read_text(encoding="utf-8").splitlines()
        for offset, line in enumerate(lines, 1):
            if re.search(pattern, line):
                print(f"  {path.relative_to(ROOT)}:{offset}: {line.strip()}")
    print(
        "corroboration: crates/actions/tests/parity_http_mcp.rs:88 and 10764-10765 state an "
        "unbound capability 'answers empty hits on both transports without a strata call'"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
