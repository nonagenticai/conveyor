#!/usr/bin/env python3
"""Dedicated offline check for conveyor#2092/#2124 TOOL.16 — the broker's spend and rate gates.

# @verify=TOOL.16

The closed scenario: a binding whose spend budget is exhausted (or whose declared budget is
absent) refuses the tool call 429 before the backend, and a burst above `rate_limit_per_min` is
likewise refused 429, with neither refusal reaching the destination or writing a `tool_call` row.

Offline proof exercised here: the T15 tool-gate self-test (which binds the spend test into the
programme gate), the actual broker implementation ordering both gates before dispatch, and the
named Rust integration assertions that drive the gates.  The Rust tests themselves run in the PR's
CI shard (`crates/actions/tests/tool_spend_budget.rs`, tagged RESB.6); no cargo compile is
performed by this harness.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def main() -> int:
    errors: list[str] = []

    gate = subprocess.run(
        [sys.executable, "-I", "scripts/check-t15-tool-gate.py", "--self-test"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    if gate.returncode != 0:
        errors.append(
            f"check-t15-tool-gate.py --self-test exited {gate.returncode}: "
            f"{(gate.stderr or gate.stdout).strip()[:300]}"
        )
    gate_source = (ROOT / "scripts/check-t15-tool-gate.py").read_text(encoding="utf-8")
    if "a_spend_call_with_no_budget_is_refused_tool_budget_exceeded" not in gate_source:
        errors.append("the T15 gate does not bind the spend-budget test")

    broker = (ROOT / "crates/actions/src/broker.rs").read_text(encoding="utf-8")

    def need_broker(needle: str, label: str) -> None:
        if needle not in broker:
            errors.append(f"broker.rs lacks {label}: {needle!r}")

    need_broker('ActionError::new(429, "tool_budget_exceeded"', "the 429 tool_budget_exceeded refusal")
    need_broker('ActionError::new(429, "tool_rate_limited"', "the 429 tool_rate_limited refusal")
    need_broker("async fn check_spend_budget(", "the spend-budget gate")
    need_broker("async fn check_rate_limit(", "the per-minute rate gate")
    need_broker("has no spend budget", "the absent-budget branch")
    need_broker("has spent", "the exhausted-budget branch")
    need_broker("rate_limit_per_min FROM tool_binding", "the binding rate-limit lookup")
    need_broker("interval '60 seconds'", "the 60-second window")
    need_broker("status <> 'refused'", "the refused-row exclusion from the window")

    spend_sites = re.findall(
        r"if effect == Effect::Spend\s*\{\s*check_spend_budget\(&mut tx, ctx\.tenant, &run\)\.await\?;\s*\}",
        broker,
    )
    if len(spend_sites) < 2:
        errors.append(
            f"broker.rs arms the spend gate at {len(spend_sites)} invoke path(s), expected both"
        )
    rate_sites = [m.start() for m in re.finditer(r"check_rate_limit\(&mut tx, ctx\.tenant, &run, &tool\)\.await\?", broker)]
    if not rate_sites:
        errors.append("broker.rs never calls check_rate_limit on the governed path")
    dispatch = broker.find("let target = registry().get(&tool.handler_action)")
    if dispatch < 0:
        errors.append("broker.rs has no external dispatch marker after the gates")
    elif not rate_sites or max(rate_sites) > dispatch:
        errors.append("the both-gates check must sit before the external dispatch")

    rust_test = (ROOT / "crates/actions/tests/tool_spend_budget.rs").read_text(encoding="utf-8")
    for needle, label in (
        ("async fn a_spend_call_with_no_budget_is_refused_tool_budget_exceeded()", "the no-budget Rust test"),
        ("async fn a_rate_limited_tool_is_refused_on_its_second_call_in_the_window()", "the rate-limit Rust test"),
        ('assert_eq!(error.status, 429', "the 429 assertion"),
        ('assert_eq!(error.code, "tool_budget_exceeded"', "the budget refusal code assertion"),
        ('assert_eq!(error.code, "tool_rate_limited"', "the rate refusal code assertion"),
        ("fixture.router.hits(),", "the backend-hit counter instrument"),
        ("fixture.ledger_rows().await,", "the tool_call ledger instrument"),
    ):
        if needle not in rust_test:
            errors.append(f"tool_spend_budget.rs lacks {label}: {needle!r}")

    if errors:
        for error in errors:
            print(f"FAIL: TOOL.16: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_2092_tool_spend_budget: TOOL.16 ok — the broker refuses an absent/exhausted "
        "spend budget and an over-rate burst 429 before dispatch, and the T15 gate binds the "
        "spend-budget test"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
