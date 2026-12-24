---
document_id: "01a27598-c238-76e1-b55b-db58f57e8cfb"
version: 1
title: "Architecture Analysis — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:43:02.069230+00:00"
---

# Architecture Analysis — T6 Development project (retrospective, 2026-11-28)

## Current state

The analysis started from one question: what must be true for the conveyor to change itself safely? The answer had four parts — a record of every step, a CI verdict that refuses the merge, an approver distinct from the builder, and a rollback that is refused without a test and recorded when exercised.

## Options considered

- A checklist and a human promise: refused, because it cannot refuse a merge.
- A second CI system for the conveyor's own repo: refused, because it duplicates the estate's gate and splits the record.
- A typed project row plus the existing primitives: chosen, because it makes every step queryable and every gate decidable by a distinct seat.

## Risks

A row that is written after the fact is a narrative, so each transition is an action with an approval. A rollback record that is never exercised is a claim, so the project required a live exercise; the 2026-11-27 record is that exercise, and it names the applier gap it did not cover.

## Dependency map

T5 supplies the kata loop that will read the record; T13 supplies the governed tool platform the deploy path uses; P0 supplies the programme definition and the gates. The edges are typed in the project row and were delivered before this close.
