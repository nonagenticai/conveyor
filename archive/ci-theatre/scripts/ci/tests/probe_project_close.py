#!/usr/bin/env python3
"""probe_project_close — #2018's three live-record scenarios, asserted from committed evidence.

`PROBE.1`–`PROBE.3` cannot run in CI: they need the live record, the deployed transport and an
approved destructive gate. Their evidence is committed in
`docs/evidence/live-record/2026-12-10-probe-project-close.md`, and this check asserts that the
record actually carries what each scenario claims — the closed row and its receipt (PROBE.1), the
refused repeat and its 409 (PROBE.2), and the epic predicate that only instances `active` projects
(PROBE.3). A missing or edited evidence file fails the check, so the evidence cannot rot silently.

PROBE.3 needs one thing the record does not carry: a derivation run. The issue's own `Verify:`
line defines it as the predicate in `scripts/generate-standards.py` plus the live row reading
`closed`, so this check reads the predicate from the source tree and the row from the record; the
absent `std-safe-epic-conveyor-1921-sre-grant-probe` key follows from `status == "active"` over a
row reading `closed`.

Exit 0 with one PASS line per scenario, or non-zero with one FAIL line per missing fact.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RECORD = ROOT / "docs" / "evidence" / "live-record" / "2026-12-10-probe-project-close.md"
STANDARDS = ROOT / "scripts" / "generate-standards.py"

PROJECT = "CONVEYOR-1921-SRE-GRANT-PROBE"
PROJECT_ID = "01a2589f-7c3f-7f58-b423-7f4a31436cdf"
RUN_ID = "01a258a6-7ebb-7e77-844d-5858d4c876ed"
APPROVAL_ID = "01a25fe7-2a7a-7627-be33-523ee3f6b5d1"
OPS_ACTIONS = ("ops.k8s_pods", "ops.k8s_deployments", "ops.k8s_events")


def flatten(text: str) -> str:
    """One comparison form for a Markdown document laid out with wrapped lines."""
    return re.sub(r"\s+", " ", text)


def read(path: Path, problems: list[str]) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except OSError as error:
        problems.append(f"{path.relative_to(ROOT)} is unreadable: {error}")
        return ""


# Acceptance (#2018): @verify=PROBE.1
def check_probe_1(record: str) -> list[str]:
    """The live row reads closed, version 2, and its close reason names the receipt."""
    problems: list[str] = []
    flat = flatten(record)

    def require(fragment: str, message: str) -> None:
        if fragment not in flat:
            problems.append(message)

    require(f"| project | `{PROJECT}` | same |", "the subject table does not name the probe project")
    require(f"| id | `{PROJECT_ID}` | same |", "the subject table does not name the project id")
    require("| status | `active` | `closed` |", "the subject table does not record active -> closed")
    require("| version | 1 | 2 |", "the subject table does not record version 1 -> 2")
    require(
        "| `meta.close_reason` | — | carries the receipt below |",
        "the subject table does not say the close reason carries the receipt",
    )

    require(f"| run | `{RUN_ID}` | succeeded ", "the receipt table does not name the succeeded run")
    for action in OPS_ACTIONS:
        if not re.search(
            rf"\| tool call \| `[0-9a-f-]+` \| `{re.escape(action)}`, HTTP 200 \|", flat
        ):
            problems.append(f"the receipt table does not record {action} with HTTP 200")

    require(
        "| gate | `projects.close` · kind `destructive` |",
        "the gate table does not record projects.close as destructive",
    )
    require(f"| approval | `{APPROVAL_ID}` |", "the gate table does not name the approval")
    require(
        f"| target | `project/{PROJECT_ID}/close`",
        "the gate target is not project/<id>/close",
    )
    require("| decision | `approve` by ", "the gate decision is not an approve")
    require("`decided_by_kind = human`", "the gate decision is not recorded as human")

    require(
        f"key={PROJECT} status=closed version=2",
        "the closed-row read-back does not read status=closed version=2",
    )
    reason = re.search(r"meta\.close_reason=(.*?)```", record, re.S)
    if not reason:
        problems.append("the closed-row read-back carries no meta.close_reason block")
    else:
        reason_text = flatten(reason.group(1))
        if RUN_ID not in reason_text:
            problems.append("meta.close_reason does not name the receipt run")
        for action in OPS_ACTIONS:
            if action not in reason_text:
                problems.append(f"meta.close_reason does not name {action}")
    return problems


# Acceptance (#2018): @verify=PROBE.2
def check_probe_2(record: str) -> list[str]:
    """The repeat close is refused 409 and writes nothing."""
    problems: list[str] = []
    flat = flatten(record)
    if (
        "A second close is refused before anything is written" not in flat
    ):
        problems.append(
            "the record does not state the second close is refused before anything is written"
        )
    refusal = (
        f"projects.close refused (409): project {PROJECT_ID} is closed; "
        "only an open project can be closed"
    )
    if refusal not in flat:
        problems.append(
            "the record carries no 409 refusal naming the project and "
            "`only an open project can be closed`"
        )
    return problems


# Acceptance (#2018): @verify=PROBE.3
def check_probe_3(record: str, standards: str) -> list[str]:
    """The epic predicate instances only `active` projects, and the live row reads `closed`."""
    problems: list[str] = []
    flat = flatten(record)
    if "instances an epic for a project whose `status` is `active`" not in flat:
        problems.append("the record does not state the epic predicate instances active projects")
    if "a closed project is history and is not instanced" not in flat:
        problems.append("the record does not state a closed project is not instanced")
    if "`scripts/generate-standards.py:" not in flat:
        problems.append("the record does not cite the epic predicate's source")
    if f"key={PROJECT} status=closed version=2" not in flat:
        problems.append("the record's live row does not read closed")

    if not standards:
        return problems
    marker = 'if category == "epic":'
    start = standards.find(marker)
    if start < 0:
        problems.append('scripts/generate-standards.py no longer carries `if category == "epic":`')
        return problems
    rest = standards[start + len(marker) :]
    end = rest.find("if category ==")
    block = flatten(rest if end < 0 else rest[:end])
    if 'return str(subject.get("status") or "") == "active"' not in block:
        problems.append('the epic predicate no longer instances only `status == "active"`')
    if '"closed"' in block:
        problems.append('the epic predicate now names `closed` as an instanced status')
    return problems


def main() -> int:
    setup: list[str] = []
    record = read(RECORD, setup)
    standards = read(STANDARDS, setup)
    checks = (
        ("PROBE.1", lambda: check_probe_1(record)),
        ("PROBE.2", lambda: check_probe_2(record)),
        ("PROBE.3", lambda: check_probe_3(record, standards)),
    )
    problems = list(setup)
    for name, check in checks:
        gaps = check()
        if gaps:
            problems.extend(f"{name}: {gap}" for gap in gaps)
            print(f"FAIL @verify={name}")
        else:
            print(f"PASS @verify={name}")
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    print(
        "probe_project_close: ok (PROBE.1 closed row + receipt, PROBE.2 409 refusal, "
        "PROBE.3 active-only epic predicate)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
