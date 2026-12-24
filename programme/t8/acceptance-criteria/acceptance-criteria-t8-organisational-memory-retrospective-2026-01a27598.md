---
document_id: "01a27598-fc14-7619-b9e5-144a995ac543"
version: 1
title: "Acceptance criteria — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:43:17.485575+00:00"
---

# Acceptance criteria — T8 Organisational memory (retrospective, 2026-11-28)

## Scenarios

- AC1: a lesson with one evidence reference is refused, in the action and in the database.
- AC2: two independent references and a human review promote a source draft; a rejection keeps it out of doctrine.
- AC3: a failed run records a lesson that is not doctrine.
- AC4: the delivery is on main and gated, with the merge and the preflight run named.

## Verify commands

- `cargo test -p conveyor-actions --test lessons` — AC1 to AC3.
- `cargo test -p conveyor-store --test lesson` — AC1's database constraint.
- The merge `57d8ef8fe07de413e6a73430584ddd2cf2d59d7f` and preflight run 45393424722 — AC4.

## Results

All four pass. AC1 is proved twice — by the action's refusal and by the database's constraint — so a caller that skips the action cannot write a one-reference lesson. AC2's promotion and rejection are separate scenarios; AC3 records a failed run's lesson as proposed, never promoted.

## Status

Accepted. The project closes through its gate in tranche 11; the closure review records `Close`, and the incident-reference limitation (a typed 422 until T7's table) is recorded as another project's scope.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #79 — T8 — Organisational memory
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
  - #1334 — record: S19 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22bb0-5766-7698-9397-6c58368110af.html`.
