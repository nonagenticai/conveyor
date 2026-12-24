---
document_id: "01a2805d-37da-7364-b105-602144a782bb"
version: 1
title: "Epic — S06b Agent direct interface — the conveyor's own MCP surface"
project: "S06b"
unit: "S06b"
category: "epic"
published_at: "2026-12-16T19:39:00.728593+00:00"
---

# Epic — S06b Agent direct interface — the conveyor's own MCP surface

## Epic

At the end, one real agent task creates a project, reads its progress, answers an approval and closes the project — with the decision recorded as `decided_by_kind='agent'` — and no component called `nonagenticai_mcp_server` is in the path.

The project row `01a1d039-0d2a-7ea9-b809-929452f221fd` is `active` at version 14 (tranche 6, phase G). Plan: docs/plans/slices/S06b-agent-direct-interface.md

Acceptance is discharged by `acceptance/programme/S06b.toml` and its executable capability check `S06b-mcp-gate` (`scripts/check-s06b-mcp-gate.py --self-test`): the named tests exercise the declared gate clause by clause: one real agent task creates a project, reads its progress, answers an approval and closes the project; with the decision recorded as `decided_by_kind='agent'`; and no component called `nonagenticai_mcp_server` is in the path.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| At the end, one real agent task creates a project, reads its progress, answers an approval and closes the project | proved by the named executable tests, bound by `S06b-mcp-gate` | `crates/api/tests/mcp_agent.rs::one_licence_principal_task_creates_reads_decides_and_closes`, `crates/api/tests/mcp_agent.rs::scopes_are_the_agent_allowlist_and_admin_and_viewer_bracket_it`, `crates/api/tests/machine_login.rs::an_agent_opens_a_standalone_question_and_its_answer_is_recorded_as_the_agent` |
| with the decision recorded as `decided_by_kind='agent'` | proved by the named executable tests, bound by `S06b-mcp-gate` | `crates/api/tests/mcp_agent.rs::one_licence_principal_task_creates_reads_decides_and_closes`, `crates/api/tests/approval_dual.rs::decided_by_kind_is_derived_from_the_actor_never_from_the_input`, `crates/api/tests/machine_login.rs::an_agent_opens_a_standalone_question_and_its_answer_is_recorded_as_the_agent` |
| and no component called `nonagenticai_mcp_server` is in the path. | proved by the named executable tests, bound by `S06b-mcp-gate` | `crates/api/tests/mcp_agent.rs::one_licence_principal_task_creates_reads_decides_and_closes`, `crates/actions/tests/mcp_meta.rs::every_tool_carries_its_operation` |
| `S06b-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s06b-mcp-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s06b.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S06b.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfa-39c3-7f48-a7ad-e7c4239b80a9` (version 2, status `live`).

- Phase-G compliance review `01a27fff-e454-72c7-8e3c-1177dc7e4860` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 34 outputs for `S06b` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S06b.json` and `docs/evidence/rework/S06b/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 13 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 8 |
| **WSJF** | **(10 + 13 + 8) / 8 = 3.9** |

The inputs are 1 accepted WBS deliverable(s): `01a22864-4ea7-7acc-af32-b4e520470682` — The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions.


## Dependencies

- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S05` Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications


## Links

- Plan: `docs/plans/slices/S06b-agent-direct-interface.md`.

- Acceptance: `acceptance/programme/S06b.toml`, `scripts/check-s06b-mcp-gate.py`, `scripts/ci/tests/test_audit_s06b.py`, evidence `docs/evidence/rework/S06b.json`.

- Review and contract: review `01a27fff-e454-72c7-8e3c-1177dc7e4860`, contract `01a23cfa-39c3-7f48-a7ad-e7c4239b80a9`.
