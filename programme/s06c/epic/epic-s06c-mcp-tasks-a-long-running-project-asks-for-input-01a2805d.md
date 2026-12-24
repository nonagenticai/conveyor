---
document_id: "01a2805d-3ad1-73f7-b5fa-5e2045eee896"
version: 1
title: "Epic — S06c MCP tasks — a long-running project asks for input"
project: "S06c"
unit: "S06c"
category: "epic"
published_at: "2026-12-16T19:39:00.728967+00:00"
---

# Epic — S06c MCP tasks — a long-running project asks for input

## Epic

At the end, an MCP client that declares `io.modelcontextprotocol/tasks` calls `projects.execute`, receives `resultType:"task"`, polls `tasks/get` through a project that waits on an approval, answers it with `tasks/update`, and reads a terminal result — with no Python service in the path and no new table.

The project row `01a1d039-0d2b-7542-9574-e961ffd1b597` is `active` at version 14 (tranche 7, phase G). Plan: docs/plans/slices/S06c-mcp-tasks.md

Acceptance is discharged by `acceptance/programme/S06c.toml` and its executable capability check `S06c-mcp-tasks-gate` (`scripts/check-s06c-mcp-tasks-gate.py --self-test`): the named tests exercise the declared gate clause by clause: an MCP client that declares `io.modelcontextprotocol/tasks` calls `projects.execute`, receives `resultType:"task"`, polls `tasks/get` through a project that waits on an approval, answers it with `tasks/update`, and reads a terminal result — with no Python service in the path and no new table

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| At the end, an MCP client that declares `io.modelcontextprotocol/tasks` calls `projects.execute`, | proved by the named executable tests, bound by `S06c-mcp-tasks-gate` | `crates/api/tests/mcp_tasks.rs::mcp_tasks_lifecycle_is_the_run_lifecycle`, `crates/actions/tests/parity_http_mcp.rs::every_registered_action_returns_the_same_body_over_http_and_mcp`, `crates/actions/tests/mcp_tasks_contract.rs::only_projects_execute_is_task_capable` |
| receives `resultType:"task"`, | proved by the named executable tests, bound by `S06c-mcp-tasks-gate` | `crates/actions/tests/mcp_tasks_contract.rs::a_task_start_names_the_run_and_carries_the_ttl`, `crates/api/tests/mcp_tasks.rs::mcp_tasks_lifecycle_is_the_run_lifecycle`, `crates/actions/tests/parity_http_mcp.rs::every_registered_action_returns_the_same_body_over_http_and_mcp` |
| polls `tasks/get` through a project that waits on an approval, | proved by the named executable tests, bound by `S06c-mcp-tasks-gate` | `crates/api/tests/mcp_tasks.rs::mcp_tasks_lifecycle_is_the_run_lifecycle`, `crates/api/tests/mcp_tasks.rs::mcp_tasks_answers_a_question_under_a_delegation`, `crates/actions/tests/tool_progress.rs::tasks_meta_surfaces_progress` |
| answers it with `tasks/update`, | proved by the named executable tests, bound by `S06c-mcp-tasks-gate` | `crates/api/tests/mcp_tasks.rs::mcp_tasks_lifecycle_is_the_run_lifecycle`, `crates/api/tests/mcp_tasks.rs::mcp_tasks_answers_a_question_under_a_delegation` |
| and reads a terminal result — with no Python service in the path and no new table. | proved by the named executable tests, bound by `S06c-mcp-tasks-gate` | `crates/api/tests/mcp_tasks.rs::mcp_tasks_lifecycle_is_the_run_lifecycle`, `crates/actions/tests/mcp_tasks_contract.rs::only_projects_execute_is_task_capable`, `crates/store/tests/transitions.rs::a_project_execution_is_create_or_return_and_the_index_refuses_a_second_live_run` |
| `S06c-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s06c-mcp-tasks-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s06c.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S06c.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfb-0962-7ba1-8cb1-68d5dc5e236d` (version 2, status `live`).

- Phase-G compliance review `01a27ffe-a561-74a5-a1aa-c6ee9882661c` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `S06c` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S06c.json` and `docs/evidence/rework/S06c/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 6 |
| Risk reduction / opportunity enablement | 6 |
| Job size | 8 |
| **WSJF** | **(8 + 6 + 6) / 8 = 2.5** |

The inputs are 1 accepted WBS deliverable(s): `01a2290d-4578-7a89-8922-10c0a0cacdbd` — A durable agent task — one task-capable action whose id is the run id, a project-scoped inputRequests listing and a terminal result with isError on failure.


## Dependencies

- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S05` Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications
- needs `S06b` Agent direct interface — the conveyor's own MCP surface


## Links

- Plan: `docs/plans/slices/S06c-mcp-tasks.md`.

- Acceptance: `acceptance/programme/S06c.toml`, `scripts/check-s06c-mcp-tasks-gate.py`, `scripts/ci/tests/test_audit_s06c.py`, evidence `docs/evidence/rework/S06c.json`.

- Review and contract: review `01a27ffe-a561-74a5-a1aa-c6ee9882661c`, contract `01a23cfb-0962-7ba1-8cb1-68d5dc5e236d`.
