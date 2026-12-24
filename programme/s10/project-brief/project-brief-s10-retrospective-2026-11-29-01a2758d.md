---
document_id: "01a2758d-9937-74a3-b3f3-9ed43a70d1a7"
version: 1
title: "Project Brief — S10 (retrospective, 2026-11-29)"
project: "S10"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:35:52.005103+00:00"
---

# Project Brief — S10 Copilot / AG-UI (retrospective, 2026-11-27)

## Outcome

A person or an agent operates the app through one action surface: the tool list is the projection of the registry the caller's scopes admit, a destructive tool call becomes an approval a person can decide, and the conversation is recorded as two tables plus an event stream. The outcome is true in the tree at the route and test-database boundary and is exercised by the copilot suites; a deployed chat UI and a production router run are not claimed.

## Boundary

S10 owns the conversation tables, the turn runner, the agent-surface projection, proposals as copilot approvals, the execution claim and sweep, SSE replay, the external completion action and the AG-UI serializer. It does not own the `/mcp` transport or scope filtering (S04), the approval state machine (S06), the agent's principal and tool contract (S06b), inference-router (D14), or the chat UI rendering (S12, contract section 11).

## Reuse sources

The plan's source table names what S10 reads from S04, S06 and the fr AG-UI surface. The build reuses the `ActionSpec` registry and `invoke`, the `approval` and `approval_decision` rows, `insert_approval_tx`, the outbox event and SSE replay, and the S16 prompt-audit identity for the copilot system message. Nothing from fr's 34 action modules or `HeuristicIntentResolver` is carried.

## Inception units

The plan's build order is the inception sequence: preflight, the parity check, the copilot migration, the domain and store functions, the agent surface, the actions route, the external completion, the turn runner, the proposal path, execution and sweep, SSE and the reaper, the coverage test, the AG-UI adapter, and the gate. The tree shows the sequence landed; the extra suites record the defects found after it, including the destructive-target regression and the crash replay case.

## Dependencies

S02 supplies the event and audit substrate; S03 the approval storage and tenant row-level security; S04 the registry, the `/mcp` transport and the invocation path; S06 the approval state machine and decision route. S12 renders the declared screens and S14 carries the deployed cutover proof. S06b's agent principal is the machine consumer of the same projection, recorded as a seam because the project row's depends_on list does not include it.

## Acceptance

The plan's section 7 property table is the acceptance: the scripted session, approval-gated execution, a second decision, reconnect replay, the scope-absent tool, the inference outage and the coverage gate. The local proofs are the fourteen copilot suites and `agui_parity.rs`; the project manifest `acceptance/programme/S10.toml` carries the seventeen record checks. The content is accepted when the pack is consistent at the pinned snapshot and the suite assertions stand; the factory's manifest re-run is the close gate.

## Capabilities

A scoped tool surface, a durable conversation, a proposal and approval gate, exactly-once execution, fail-closed model access, and a coverage gate that fails by name. Each is delivered by a named module in the Phase C catalog and proven by a named suite; the proposal path additionally seals a secret-bearing input and records the target the invocation boundary will compare.

## Plan

The plan is `docs/plans/slices/S10-copilot-ag-ui.md`. Its build order is complete in the tree, with the migration renumbered to `0018_copilot.sql` and the extra suites added after the plan. This brief is the retrospective reading of it; the chat UI, the deployed copilot run and the live AG-UI consumer question stay S12 and S14 work, and the tranche-6 review is the project's closure forum.
