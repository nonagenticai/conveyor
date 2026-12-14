#!/usr/bin/env python3
"""The demo-credit check counts only what the credit action can credit (issue #2411).

@verify=RRI.4 — an accepted `work_package` is not required to carry a demo credit, while an
accepted `deliverable` without one still fails: `cadences.credit_demo` only credits
`kind='deliverable'`, and the conformance audit's own demo rule filters the same way.

Run: `python3 -I scripts/ci/tests/test_demo_credit_kind.py`
"""

from __future__ import annotations

import importlib.util
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[3]
MODULE = ROOT / "scripts" / "verify-project.py"


def load_module():
    sys.path.insert(0, str(ROOT / "scripts"))
    spec = importlib.util.spec_from_file_location("verify_project", MODULE)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


class FakeSnapshot:
    """The two projections `check_demo_credits` reads."""

    def __init__(self, nodes: list[dict[str, Any]], credits: list[dict[str, Any]]) -> None:
        self.msp = {"wbs_nodes": nodes, "demo_credits": credits}
        self._row = {"id": "p1", "key": "S99"}

    def project(self, key: str) -> dict[str, Any]:
        assert key == "S99"
        return self._row


DELIVERABLE = {
    "id": "d1",
    "project_id": "p1",
    "kind": "deliverable",
    "status": "accepted",
    "title": "a delivered capability",
}
WORK_PACKAGE = {
    "id": "w1",
    "project_id": "p1",
    "kind": "work_package",
    "status": "accepted",
    "title": "an accepted work package",
}


def main() -> int:
    module = load_module()

    # RRI.4: the accepted work package needs no credit; the credited deliverable passes.
    ok, detail = module.check_demo_credits(
        FakeSnapshot([DELIVERABLE, WORK_PACKAGE], [{"deliverable_id": "d1", "evidence": ["docs/x"]}]),
        "S99",
        {},
    )
    assert ok is True, detail
    assert "1 accepted deliverable" in detail, detail
    assert "w1" not in detail, detail

    # RRI.4: an accepted deliverable without a credit still fails, and names only that row.
    ok, detail = module.check_demo_credits(FakeSnapshot([DELIVERABLE, WORK_PACKAGE], []), "S99", {})
    assert ok is False, detail
    assert "d1" in detail, detail
    assert "w1" not in detail, detail

    print("test_demo_credit_kind: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
