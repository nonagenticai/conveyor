---
document_id: "01a27590-e586-7021-a4ad-20dd5d529405"
version: 1
title: "Project Brief — S16 (retrospective, 2026-11-29)"
project: "S16"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:37:56.896009+00:00"
---

# Project Brief — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)

## Outcome

Every model call the conveyor makes becomes a durable, tenant-scoped row carrying the prompt's identity, the token counts and the provider's prompt-cache classes, and a prompt audit sits on the publish path — so what a run cost and whether it was cached is a query rather than a guess.

## Boundary

S16 owns the three ledger tables, the engine capture seam and the audit procedure. It does not own a screen (S12 builds both), the inference router or the billing service (their usage is read, not replaced), a tenant-authored prompt store, AI-driven prompt repair, kata tables or a cadence configuration table.

## Reuse sources

The engine seam `invoke_external` in `crates/actions/src/invoke.rs`, the action declaration pattern in `crates/actions/src/spec.rs`, the copilot system prompt in `crates/api/src/copilot/turns.rs`, the router's `Usage` schema, and the existing join targets `procedure`, `procedure_step`, `run_step` and `conversation_turn`.

## Inception units

Four: the Phase A set (stakeholders, drivers, requirements, concept), the Phase B capability map, the Phase C data entities and the Phase D standards. Each is one authored artefact in this pack and one reviewable unit for the Board.

## Dependencies

S02 and S03 supply the schema and the card model; S04 the registry and transport; S10 the conversation turn; S11 the procedure and step tables. S13 declares `captures_usage` when it lands, S12 builds the screens and S17 carries the two prune schedule rows.

## Acceptance

`acceptance/programme/S16.toml` at the pinned snapshot. The gate is the ledger plus the audit; the field-for-field capture check and the determinism check are the two that cannot be satisfied by a stub, and the first of them is currently proved on a stub only.

## Capabilities

Three: inference capture (a call becomes a row), prompt audit (a prompt becomes findings) and cost attribution (rows become an answer). Only the third is a read; the first two are writes on paths that already exist.

## Plan

The work is complete and the record is being supplied retrospectively. The operative order was schema, seam, audit, report; the remaining work is the live-router rehearsal, which is a proof rather than a build, and the two prune schedules, which are S17's.
