#!/usr/bin/env python3
"""Dedicated offline check for conveyor#1921 AGWIRE.1.1 — the 2026-12-08 agent-layer state.

# @verify=AGWIRE.1.1

The closed issue's scenario is the read-only live measurement recorded in
docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md: its counts reproduce from the
stated queries and every divergence from the 2026-12-05 measurement is recorded.  This offline
check exercises that document: the recorded counts, the divergence table and the aggregate SQL
queries must all be present and self-consistent.  It does not open a database (harness contract:
offline); the live queries remain the operator path the document names.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
DOC = ROOT / "docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md"


def main() -> int:
    errors: list[str] = []
    if not DOC.is_file():
        print(f"keybind_gap_1921_state: missing {DOC.relative_to(ROOT)}", file=sys.stderr)
        return 1
    raw = DOC.read_text(encoding="utf-8")
    text = re.sub(r"\s+", " ", raw)

    def need(needle: str, label: str) -> None:
        if needle not in text:
            errors.append(f"state document lacks {label}: {needle!r}")

    # Method: read-only aggregate session.
    need("default_transaction_read_only=on", "the read-only measurement method")
    need("aggregate `SELECT`s only", "the aggregate-only statement")

    # §1 recorded counts (the evidence the triage cites: 627 agents, 0 role, 8 bindings, plus
    # the surrounding measurements the reproduction query block must cover).
    for needle, label in (
        ("| schema version | **155** |", "schema version 155"),
        ("| `capability_agent` | **627 rows / 127 distinct keys / 5 tenants**", "627 agents / 127 keys / 5 tenants"),
        ("| agents carrying `params->>'role'` | **0 of 627** |", "0 of 627 agents carry params.role"),
        ("| runs | **702**: failed 674, cancelled 15, succeeded 13 |", "702 runs by outcome"),
        ("| runs by kind | project 663, process 38, job 1 |", "runs by kind"),
        ("| `tool_binding` | **8 rows, all run-targeted, 8 enabled; 0 job-targeted, 0 agent-targeted** |", "8 run-targeted bindings / 0 agent-targeted"),
        ("| `tool_call` | 30 rows, all run-scoped; **0 on an agent run** |", "30 tool calls / 0 on an agent run"),
        ("| `job_catalogue` | 30 rows / **26 distinct role keys; all active** |", "30 job catalogue rows / 26 active roles"),
        ("| `job_binding` | **4 active**", "4 active job bindings"),
        ("| `job_authority` | 17 rows over 3 meta-roles", "17 authority rows over 3 meta-roles"),
        ("| `toolkit` rows | published 15, draft 6, retired 3", "toolkit rows by status"),
        ("| `tool` | 60 |", "60 tools"),
        ("| `tenant_inference_endpoint` | 1 |", "one tenant inference endpoint"),
    ):
        need(needle, label)

    # §2 every divergence from the 2026-12-05 measurement is recorded (G7).
    for needle, label in (
        ("G7 — the estate moved since 2026-12-05", "the divergence heading"),
        ("5 tenants (was 2)", "tenant divergence"),
        ("627 agents (was 249)", "agent divergence"),
        ("30 role rows (was 26)", "role-row divergence"),
        ("24 toolkit rows over 12 keys (was 8)", "toolkit divergence"),
        ("60 tools (was 11)", "tool divergence"),
    ):
        need(needle, label)

    # §6 the reproducing queries: one read-only session with an aggregate query for each §1 fact.
    block = re.search(r"```sql\n(.*?)```", raw, re.S)
    if not block:
        errors.append("state document has no ```sql query block")
        sql = ""
    else:
        sql = re.sub(r"\s+", " ", block.group(1))
    for needle, label in (
        ("from _sqlx_migrations", "schema version query"),
        ("from capability_agent", "capability_agent count query"),
        ("params->>'role'", "role-param count query"),
        ("from run group by status", "runs by outcome query"),
        ("from run group by kind", "runs by kind query"),
        ("from tool_binding group by", "tool_binding targeting query"),
        ("from tool_call", "tool_call query"),
        ("join run r on r.id = c.run_id where r.capability_agent_id is not null", "agent-run tool_call query"),
        ("from job_catalogue group by status", "job catalogue query"),
        ("from job_binding group by status", "job binding query"),
        ("from job_authority group by 1", "job authority query"),
        ("from app_user group by kind", "app user query"),
        ("from prompt_section", "prompt section query"),
        ("from capability_knowledge", "capability knowledge query"),
        ("from process_step", "process step query"),
        ("from toolkit group by status", "toolkit status query"),
        ("from tool;", "tool count query"),
        ("from tenant_inference_endpoint", "tenant inference endpoint query"),
    ):
        if needle not in sql:
            errors.append(f"§6 SQL block lacks the {label}: {needle!r}")

    if errors:
        for error in errors:
            print(f"FAIL: AGWIRE.1.1: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_1921_state: AGWIRE.1.1 ok — the 2026-12-08 state document records the "
        "measured counts, the divergences and the reproducing aggregate queries"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
