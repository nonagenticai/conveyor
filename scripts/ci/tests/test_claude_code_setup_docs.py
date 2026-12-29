#!/usr/bin/env python3
"""Scenario tests for the Claude Code setup programme record (owner direction 2026-12-27).

Run:
    python3 -I scripts/ci/tests/test_claude_code_setup_docs.py P1.1
    python3 -I scripts/ci/tests/test_claude_code_setup_docs.py P2.1
    python3 -I scripts/ci/tests/test_claude_code_setup_docs.py P3.1
    python3 -I scripts/ci/tests/test_claude_code_setup_docs.py all

@verify=P1.1 — the owner-direction note records the direction, the proposed project
                CLAUDE-SETUP (tranche 0, C-09), the WBS skeleton and the sequencing behind
                #4157 (PR #4163); a note missing the placement fails.
@verify=P2.1 — the status report names the two live MCP surfaces and the measured tool counts,
                what is missing (fleet PR #149 and the host sync), what the programme gains
                and the ordered remaining steps; a report missing the remaining steps fails.
@verify=P3.1 — scripts/check-remediation-plan.py --check and
                scripts/check-architecture-trace.py --check exit 0 on the unchanged plan and
                trace matrix (the A3 plan files are not edited in this lane).

Offline: reads committed files only; no network, no clock, no database.
"""

from __future__ import annotations

import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DIRECTION = "docs/plans/owner-direction-2026-12-27-claude-code-setup.md"
REPORT = "docs/plans/claude-code-setup-2026-12-27.md"
PLAN_CHECK = "scripts/check-remediation-plan.py"
TRACE_CHECK = "scripts/check-architecture-trace.py"

DIRECTION_MARKERS = (
    "2026-12-27",
    "owner direction",
    "CLAUDE-SETUP",
    "C-09",
    "tranche 0",
    "RQ-17",
    "work_package",
    "deliverable",
    "#4157",
    "PR #4163",
    "a3-remediation-plan.json",
    "a2-trace-matrix.json",
    "capability-model.md",
    "CLAUDE-SETUP.1",
    "CLAUDE-SETUP.2",
    "CLAUDE-SETUP.3",
)

REPORT_MARKERS = (
    "2026-12-27",
    "https://conveyor.nonagentic.ai/mcp",
    "https://api.nonagentic.ai/coding/mcp",
    "1,462",
    "359",
    "PR #149",
    "What is missing",
    "What the conveyor programme gains",
    "Ordered remaining steps",
    "coding-policy-guard.py",
    "coding-tool-guard.py",
    "coding-mcp",
    "conveyor-mcp",
)


def gaps_for_direction(text: str) -> list[str]:
    gaps = []
    for marker in DIRECTION_MARKERS:
        if marker not in text:
            gaps.append(f"owner-direction note lacks {marker!r}")
    if "Scenario:" not in text or "Given" not in text or "Then" not in text:
        gaps.append("owner-direction note carries no Gherkin acceptance scenario")
    return gaps


def gaps_for_report(text: str) -> list[str]:
    gaps = []
    for marker in REPORT_MARKERS:
        if marker not in text:
            gaps.append(f"status report lacks {marker!r}")
    if "| # | Step | Acceptance |" not in text:
        gaps.append("status report lacks the ordered remaining-steps table")
    return gaps


def scenario_p11() -> list[str]:
    """The owner-direction note records the direction, the placement and the sequencing."""
    path = ROOT / DIRECTION
    if not path.is_file():
        return [f"missing {DIRECTION}"]
    text = path.read_text(encoding="utf-8")
    gaps = gaps_for_direction(text)
    # negative fixture: a note without the placement is refused
    with tempfile.TemporaryDirectory() as tmp:
        mutated = text.replace("CLAUDE-SETUP", "X")
        if mutated == text:
            gaps.append("negative fixture could not mutate the placement")
        elif not gaps_for_direction(mutated):
            gaps.append("negative fixture: a note without the placement still passed")
    return gaps


def scenario_p21() -> list[str]:
    """The status report states the inventory, the live evidence and the remaining steps."""
    path = ROOT / REPORT
    if not path.is_file():
        return [f"missing {REPORT}"]
    text = path.read_text(encoding="utf-8")
    gaps = gaps_for_report(text)
    # negative fixture: a report without the ordered remaining steps is refused
    with tempfile.TemporaryDirectory() as tmp:
        mutated = text.replace("| # | Step | Acceptance |", "| # | Step |", 1)
        if mutated == text:
            gaps.append("negative fixture could not mutate the remaining-steps table")
        elif not gaps_for_report(mutated):
            gaps.append("negative fixture: a report without the remaining-steps table still passed")
    return gaps


def scenario_p31() -> list[str]:
    """The plan and trace checkers stay green; the A3 plan files are not edited here."""
    gaps: list[str] = []
    for script in (PLAN_CHECK, TRACE_CHECK):
        result = subprocess.run(
            [sys.executable, "-I", str(ROOT / script), "--check"],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            check=False,
        )
        if result.returncode != 0:
            gaps.append(f"{script} --check exited {result.returncode}: {result.stdout[-300:]}{result.stderr[-300:]}")
    # the two plan files this lane must not touch: a CLAUDE-SETUP row belongs to the next
    # re-baseline, not to this lane's diff
    plan = ROOT / "docs/plans/architecture/a3-remediation-plan.json"
    if plan.is_file() and "CLAUDE-SETUP" in plan.read_text(encoding="utf-8"):
        gaps.append("a3-remediation-plan.json already names CLAUDE-SETUP; this lane must not edit it")
    return gaps


CHECKS = {
    "P1.1": scenario_p11,
    "P2.1": scenario_p21,
    "P3.1": scenario_p31,
}


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only != "all" and only not in CHECKS:
        print(f"FAIL: unknown scenario {only}; expected one of {', '.join(CHECKS)} or all")
        return 2
    failures = 0
    for name, fn in CHECKS.items():
        if only != "all" and only != name:
            continue
        gaps = fn()
        if gaps:
            failures += 1
            print(f"FAIL: {name}")
            for gap in gaps[:15]:
                print("  - " + gap)
        else:
            print(f"ok: {name}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
