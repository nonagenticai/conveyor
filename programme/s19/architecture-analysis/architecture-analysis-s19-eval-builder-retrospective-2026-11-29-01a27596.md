---
document_id: "01a27596-4081-778c-ba11-5558f249d8e2"
version: 1
title: "Architecture Analysis — S19 Eval Builder (retrospective, 2026-11-29)"
project: "S19"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:40:07.470860+00:00"
---

# Architecture Analysis — S19 Eval Builder (retrospective, 2026-11-29)
## Current state

In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15–20 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own — the runner invokes a registered action and never reconstructs a request…

## Options considered

1. Record the delivered architecture as it stands and close the artefact gap through the standard's authored set (chosen; the retrospective's purpose).
2. Rebuild the member to a fresh design (refused: the product is delivered and its tests are the evidence).
3. Defer the artefact set to a later tranche (refused: the standard binds the close).

## Risks

- S19-R1 — S16's inference ledger is planned and not built, so cost derivation has no source at the snapshot
- S19-R2 — A silently substituted served model invalidates every comparison and reads as signal
- S19-R3 — Without the tick finaliser a run stays running forever after its last case
- S19-R4 — Case text is untrusted input and reaches a rendered frame

## Dependency map

- S19-D1 — S19 depends on S02, S03, S04, S06, S09, S10, S11 and S16
- S19-D2 — S19 unblocks S20's hillclimb loop and cost search
- S19-D3 — S19 declares screens 15–20, which S12 owns and must build
