---
document_id: "01a2758f-37bc-7455-943d-a4e603dcc3ea"
version: 1
title: "Architecture Analysis — S10 Copilot / AG-UI (retrospective, 2026-11-29)"
project: "S10"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:36:42.981267+00:00"
---

# Architecture Analysis — S10 Copilot / AG-UI (retrospective, 2026-11-29)
## Current state

In scope are the `conversation` and `conversation_turn` tables with forced row-level security, the turn runner and its eight-round cap, the `agent_surface` projection over the action registry, proposals carried as `approval(kind='copilot.action')` with sealed inputs, the conditional execution claim and sweep, the SSE topic `conversation:{id}` with `Last-Event-ID` replay, `completions.create` as an external action with a 60-second timeout and breaker, the AG-UI serializer, and the screens declare…

## Options considered

1. Record the delivered architecture as it stands and close the artefact gap through the standard's authored set (chosen; the retrospective's purpose).
2. Rebuild the member to a fresh design (refused: the product is delivered and its tests are the evidence).
3. Defer the artefact set to a later tranche (refused: the standard binds the close).

## Risks

- S10-R1 — The model boundary is external, so a router outage stops every turn
- S10-R2 — Exactly-once execution depends on the claim lease and the idempotency key together
- S10-R3 — A sealed proposal input depends on the tenant key being available at execution
- S10-R4 — The AG-UI adapter's live consumer is not proven by the golden-frame suite

## Dependency map

- S10-D1 — S10 depends on S02, S03, S04 and S06
- S10-D2 — S12 renders the declared screens and S14 carries the deployed proof
- S10-D3 — S06b's agent principal is the machine consumer of the same projection
