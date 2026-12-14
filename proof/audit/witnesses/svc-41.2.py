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


def main() -> int:
    text = RETRIEVAL.read_text(encoding="utf-8")
    query = QUERY.read_text(encoding="utf-8")

    empty_packs_none = re.search(
        r"let credential = if packs\.is_empty\(\) \{\s*None\s*\} else", text
    ) is not None
    unbound_ok = re.search(
        r"let Some\(credential\) = &targets\.credential else \{\s*return Ok\(Retrieval",
        text,
    ) is not None
    handler_refuses_empty = re.search(r"packs\.is_empty\(\)", query) is not None and re.search(
        r"ActionError::new", query
    ) is not None and "packs.is_empty" in query

    if not empty_packs_none and not unbound_ok:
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
