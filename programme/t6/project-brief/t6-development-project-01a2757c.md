---
document_id: "01a2757c-1de6-7408-9fb9-a71bedc4d48f"
version: 1
title: "T6 — Development project"
project: "T6"
unit: "T6"
category: "project-brief"
published_at: "2026-12-14T17:02:24.626847+00:00"
---

# T6 — Development project

**Track:** v2 · **Tranche:** 11 · **Measured status:** closed · **Issues:** #80 (closed)
**Gate:** a real feature lands lane → PR → CI → review → merge → deploy → live verify; the project cannot change its own gates; rollback tested.

## Outcome

A delivery is one governed project row: every step is recorded, a red CI run refuses the merge, the implementer cannot decide the gates that judge it, and a deploy without a tested rollback is refused.

## Boundary

In: the development-project aggregate, its transitions, the gate refusals, the rollback record, the tenant auto-merge policy. Out: the CI system, the deploy applier's implementation, T5's kata loop and P0's definition.

## Reuse sources

The project row, the approval primitive, the run ledger and the image deploy path. One migration (0068) and one test file; no second CI and no second approval store.

## Inception units

The analysis and architecture documents are published on this project; the seven A–D artefacts are bound in the standard's order and indexed by the published architecture-artifact document.

## Dependencies

T5 (kata), T13 (tool platform) and P0 (programme definition), typed in the project row and delivered in earlier tranches.

## Acceptance

The six scenarios in `development_project.rs` pass, the coverage agrees at `7d5ef094`, and the 2026-11-27 live rollback evidences the deploy and rollback columns.

## Capabilities

Governed self-development and auditable delivery: the conveyor changes itself under gates a distinct approver decides, and every step is a row.

## Plan

Delivered by #80 (PRs #658, #672); the closure review is `docs/plans/T6/closure-review.md`. The applier gap and the single-boundary rollback proof are recorded as other scope, and the project closes in tranche 11 through its gate.
