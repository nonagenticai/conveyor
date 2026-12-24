---
document_id: "01a2758f-4284-77f7-b085-989bb02cac24"
version: 1
title: "Architecture Design — S10 Copilot / AG-UI (retrospective, 2026-11-29)"
project: "S10"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:36:46.065350+00:00"
---

# Architecture Design — S10 Copilot / AG-UI (retrospective, 2026-11-29)
## Context and boundary

In scope are the `conversation` and `conversation_turn` tables with forced row-level security, the turn runner and its eight-round cap, the `agent_surface` projection over the action registry, proposals carried as `approval(kind='copilot.action')` with sealed inputs, the conditional execution claim and sweep, the SSE topic `conversation:{id}` with `Last-Event-ID` replay, `completions.create` as an external action with a 60-second timeout and breaker, the AG-UI serializer, and the screens declare…

The boundary is the member's own product surface and the record rows this rework writes; no other project's files are touched.

## Aggregates, tables and actions

The design is the delivered one: the member's product surfaces named in the SoAW, the register and WBS rows the factory writes, and the actions the acceptance manifest exercises. The WBS deliverable is "The copilot as one action surface — proposals, durable conversations and replay".

## Decisions

S10 delivers the copilot's one action surface: `/api/copilot/actions` and `/mcp` `tools/list` are projections of the same `ActionSpec` set; a must-decide tool call becomes one `approval(kind='copilot.action')` in the same transaction as the terminal turn; an approved proposal executes exactly once under a claim, a scope re-check and a proposal idempotency key; the conversation is two tables plus an outbox event with `Last-Event-ID` replay; `completions.create` fails closed; and `copilot.chat` is the only declared coverage exemption. The project also records what it does not deliver: the chat U…

The Phase-G review level is `compliant`: This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution…

## Acceptance

The gate is a scripted session: open a conversation, ask for a card move, receive a proposal and one pending approval with zero action invocations; approve as an authorized member and see exactly one invocation, the card moved and the turn completed citing that invocation; reconnect with `Last-Event-ID` and receive the turn once; see a low-scope principal's two surfaces omit the same tool; see an unavailable router fail the turn with zero invocations; and see the coverage gate fail an unmapped operation by name. The local proofs are `crates/api/tests/copilot_session.rs`, `copilot_proposal.rs`,…

## Architecture artefacts

- Stakeholder Map — S10 Copilot / AG-UI (Phase A)
- Driver/Goal/Objective Catalog — S10 Copilot / AG-UI (Phase A)
- Requirements Catalog — S10 Copilot / AG-UI (Phase A)
- Solution Concept Diagram — S10 Copilot / AG-UI (Phase A)
- Business Capability Map — S10 Copilot / AG-UI (Phase B)
- Data Entity/Data Component Catalog — S10 Copilot / AG-UI (Phase C)
- Technology Standards Catalog — S10 Copilot / AG-UI (Phase D)
