---
document_id: "01a26641-fa90-7173-81ec-adbe0d0bf698"
version: 1
title: "Evidence — S06c MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "S06c"
category: "evidence"
published_at: "2026-12-11T18:12:57.558272+00:00"
---

# Evidence — S06c MCP Tasks (retrospective, 2026-11-28)

## Claim

S06c delivers durable MCP tasks over the conveyor's own `/mcp`: one task-capable action, a project-scoped `inputRequests` listing, an answer written through `approvals.decide` and a terminal result that carries failure as `isError` rather than a `failed` state.

## Evidence

The contract suite `crates/actions/tests/mcp_tasks_contract.rs` including `only_projects_execute_is_task_capable`; the API suites `mcp_tasks` and `approval_dual`; the parity suite `parity_http_mcp`; migration `0023_s06c_mcp_tasks.sql`; and the receipt `docs/evidence/rework/S06c.json` read at the 2026-11-28 snapshot.

## Verification

`python3 scripts/verify-project.py --project S06c --snapshot <pinned>/data` reproduces the receipt, and `cargo test -p conveyor-actions --test mcp_tasks_contract` reproduces the registry and round-trip checks. The filter `mcp_tasks` on the actions crate matches zero tests and is not used as a gate.

## Links

`docs/plans/slices/S06c-mcp-tasks.md`, `acceptance/programme/S06c.toml`, the Phase A–D artefacts in this pack's index document, and the tranche-7 exit record.

## Gap

Push delivery and a progress percentage are absent by the slice plan's boundary, not by omission; a client that requires either is out of scope. The agent's own task support against external MCP servers is a separate plan, so no claim is made that a task round trip works from the agent application.
