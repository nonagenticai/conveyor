---
document_id: "01a2757e-d5b4-763a-bb1c-f7e083b556e2"
version: 1
title: "Project brief — T8 Organisational memory"
project: "T8"
unit: "T8"
category: "project-brief"
published_at: "2026-12-14T17:05:19.289770+00:00"
---

# T8 — Organisational memory

**Track:** v2 · **Tranche:** 11 · **Measured status:** closed · **Issues:** #79 (closed)
**Gate:** a lesson with one evidence reference is refused; two independent references and a person's review promote a source draft; a bad run records a lesson that is not doctrine.

## Outcome

A lesson proposed from a run cannot become doctrine until it carries two independent evidence references and a person's review. A lesson with one reference is refused in the action and in the database; a bad run records a lesson that stays proposed.

## Boundary

In: the lesson lifecycle, the independence rule, the promotion gate and the refusal behaviour. Out: incident references (T7), the promotion-rate metric (#84), retro authoring (#82), the live organisation loop (T12), and any second memory copy.

## Reuse sources

The conveyor's own rows and primitives: documents, the approval store and the run ledger. One migration (0069) and two test files; no second store and no embedding index.

## Inception units

The analysis and architecture documents are published on this project; the seven A–D artefacts are bound in the standard's order and indexed by the published architecture-artifact document.

## Dependencies

T5 (kata) supplies measured lessons from the execute → memory → lesson chain; P0 supplies the programme definition. T7 owns incident references and is a typed limitation, not a blocker.

## Acceptance

The three action scenarios and the store constraint pass; the delivery merge `57d8ef8f` and preflight run 45393424722 are named; the closure review records the decision.

## Capabilities

Organisational memory and auditable learning: the programme keeps what its runs taught it, and every promoted lesson carries its references and its reviewer.

## Plan

Delivered by #79 (PR #664); the closure review is `docs/plans/T8/closure-review.md`. Incident references remain T7's scope, and the project closes in tranche 11 through its gate.
