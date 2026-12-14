#!/usr/bin/env python3
"""Witness for svc-41.3 (CONTRADICTED): unreachable strata does not fail closed by default.

Criterion: "Given strata is unreachable or its credential alias is missing / When
knowledge.query is invoked / Then the call fails before returning a hit / And the error names
the missing endpoint or credential."

Missing credential/endpoint do fail closed (422 naming strata_rag.token / 503 naming the
service). An unreachable pack, however, is treated as a warning and the call returns 200
degraded when `binding.required` is false — and `BindKnowledgeIn.required` defaults to false.
So with the default binding an unreachable strata returns HTTP 200 with no hit and no failure.
This focused test asserts the positive criterion: every binding failure fails the call. It
FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RETRIEVAL = ROOT / "crates" / "actions" / "src" / "knowledge" / "retrieval.rs"
VIEWS = ROOT / "crates" / "actions" / "src" / "capability" / "views.rs"


def main() -> int:
    retrieval = RETRIEVAL.read_text(encoding="utf-8")
    views = VIEWS.read_text(encoding="utf-8")

    optional_warning = re.search(
        r"if binding\.required \{\s*failed_required\.push[^}]*\} else \{\s*warnings\.push",
        retrieval,
        re.S,
    )
    default_false = re.search(
        r"pub required: bool,", views
    ) is not None and re.search(
        r"#\[serde\(default\)\]\s*pub required: bool,", views
    ) is not None

    if not optional_warning and not default_false:
        print("OK svc-41.3: every unreachable strata binding fails the knowledge.query call")
        return 0

    print(
        "CONTRADICTED svc-41.3: an unreachable strata pack on a binding with required=false "
        "(the default) is recorded as a warning and knowledge.query returns HTTP 200 degraded "
        "instead of failing before returning a hit"
    )
    for path, pattern in (
        (RETRIEVAL, r"if binding\.required|warnings\.push\(format!\(\"\{pack\} skipped"),
        (VIEWS, r"pub required: bool,|serde\(default\)"),
    ):
        lines = path.read_text(encoding="utf-8").splitlines()
        for offset, line in enumerate(lines, 1):
            if re.search(pattern, line):
                if path == VIEWS and "required" not in line and "default" not in line:
                    continue
                print(f"  {path.relative_to(ROOT)}:{offset}: {line.strip()}")
    print(
        "corroboration: required: true yields 409 knowledge_degraded "
        "(crates/api/tests/knowledge_degraded.rs:163-168), but that is not the default"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
