---
document_id: "01a27585-957d-73b3-967a-ed62f3ae6d7e"
version: 1
title: "T3 — Candidate solutions"
project: "T3"
unit: "T3"
category: "candidate-solutions"
published_at: "2026-12-14T17:30:19.535878+00:00"
---

# T3 — Candidate solutions

## Candidates

1. A new PM engine with its own state machine.
2. The spine primitives composed by a PM job (chosen).
3. A procedure-driven PM run over the bus.

## Criteria

Dual control must be structural; the record must be the same rows every other surface reads; the
approach must not fork the action registry; a baseline change must be a first-class change row.

## Options rejected

Candidate 1 duplicates the approval and baseline primitives and would fork the record. Candidate 3
makes the PM's gates depend on a run's completion; the gates must hold outside any run. Candidate 2
composes `charter`, `projects.baseline`, `changes.request`, `close_request` and `close`, which are
the programme's own primitives.
