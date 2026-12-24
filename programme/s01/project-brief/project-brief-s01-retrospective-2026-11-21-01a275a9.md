---
document_id: "01a275a9-f098-756e-b221-8bd8cad2d51a"
version: 1
title: "Project Brief — S01 (retrospective, 2026-11-21)"
project: "S01"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:50:15.626576+00:00"
---

# Project brief — S01 UI spike

## Outcome

The UI stack is decided by measurement: Leptos CSR/WASM, recorded in ADR 0001. The outcome of S01 is therefore a measured decision rather than a production UI: Leptos CSR/WASM is the stack chosen by measurement, and the choice is recorded in ADR 0001.

## Boundary

The spike only; the production UI is S12. The spike workspace (`spikes/web`) was deleted after the ADR. S01 is bounded to the spike, the production UI belongs to S12, and the spike workspace no longer exists because `spikes/web` was deleted once the ADR was recorded.

## Reuse sources

`docs/decisions/0001-ui-stack.md`; SPEC §5.7; `docs/plans/slices/S01-ui-spike.md`. These are the three reuse sources recorded for the spike: the decision record, the named specification section and the slice plan at the stated path.

## Inception units

None — the project is a decision spike, closed on the ADR. No inception unit is recorded because S01 is a decision spike whose closure is the ADR itself, rather than a delivery project with separate inception work.

## Dependencies

S00 (the parity ids the UI build consumes). The dependency is on S00 for the parity ids the UI build consumes; no other dependency is named in this brief for S01. S01 therefore depends on the parity ids consumed from S00, and on nothing else recorded in this brief.

## Acceptance

The decision record states what is observable and marks the rest not recoverable; the project re-closes through the one gate. Acceptance therefore reads the ADR: whatever is observable is stated there, what is not recoverable is marked as such, and the re-close passes through the single project gate.

## Capabilities

Board (drag + SSE), chat (streaming + tool card) and auth (PKCE), each built twice. These are the three capabilities the spike exercised — the board with drag and SSE, chat with streaming and tool card, and auth with PKCE — and each was built twice.

## Plan

Delivered 2026-11-08; reworked retrospectively 2026-11-21. This is the complete timeline recorded for S01: delivery took place on 2026-11-08 and the project was reworked retrospectively on 2026-11-21, with that retrospective rework as the last recorded action.
