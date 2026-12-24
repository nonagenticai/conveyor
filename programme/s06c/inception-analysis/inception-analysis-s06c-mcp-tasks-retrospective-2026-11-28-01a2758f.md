---
document_id: "01a2758f-e4cc-7166-a48e-a9796a19a3b7"
version: 1
title: "Inception Analysis — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:37:14.389237+00:00"
---

# Inception Analysis — S06c MCP Tasks (retrospective, 2026-11-28)

## Current state

The project began from an MCP client requirement: a long-running project had to be followable after the caller disconnected. The conveyor already had durable runs and a decision gate; the missing piece was the protocol contract that let a client poll and answer without a second service. No new capability was invented for the product; the work was to expose the existing execution as the task the client understands.

## Reuse sources

The run and approval state machines (S06), the project and card actions (S05), the action registry and `/mcp` transport (S04), the licence principal and tool list (S06b), and the events the run already emits. Each reuse is a live row or a compiled action in the pinned snapshot, not a plan aspiration.

## Build vs reuse

Reuse the run as the task and the approval as the input request; build only the protocol behaviour — the `resultType`, the project-scoped listing, the answer route and the terminal result. Refused: a second store, a Python service in the path, a bespoke polling endpoint and a new table. The refusal is the design's main economy and is recorded in the pack's benefit register.

## Risks

Client compatibility with the declared extension; the polling cadence against the run's state transitions; the terminal result's shape under failure; and the partial-index dedupe that guards one live execution. The first three are exercised by the contract and live suites; the fourth is a named risk in the pack's register with its owning check.
