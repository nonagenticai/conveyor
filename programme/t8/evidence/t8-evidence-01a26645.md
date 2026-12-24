---
document_id: "01a26645-c7f6-72ea-8442-8a87e93f69bd"
version: 1
title: "T8 — Evidence"
project: "T8"
unit: "#387"
category: "evidence"
published_at: "2026-12-11T18:14:49.575438+00:00"
---

# Evidence — T8 Organisational memory

## Claim

T8 delivered the programme's organisational memory: a lesson is proposed from a run, refused when its evidence is not independent, and promoted only by a person's review; a bad run's lesson is recorded and never becomes doctrine.

## Evidence

- `crates/actions/tests/lessons.rs` — the three action scenarios.
- `crates/store/tests/lesson.rs` — the database's one-independent-reference refusal.
- `migrations/0069_lesson_lifecycle.sql` — the lifecycle and its constraints.
- Merge `57d8ef8fe07de413e6a73430584ddd2cf2d59d7f` (PR #664, head `9e2b7f57`); issue #79 closed.

## Verification

Run `cargo test -p conveyor-actions --test lessons` and `cargo test -p conveyor-store --test lesson` at a checked-out main; the CI equivalent is PR #664's preflight run 45393424722.

## Links

- Closure review: `docs/plans/T8/closure-review.md` — the decision and its outcome table.
- Project brief: `docs/plans/T8/project-brief.md` — the outcome, boundary and acceptance.
- Unit: #79 — the delivery issue, closed by PR #664.
- Plan: `docs/SPEC_V2.md` §12 T8 — the gate sentence this evidence answers.

## Gap

Incident-reference lessons are a typed 422 until T7's table exists; `strata_rag` publishing and embeddings were never in T8's scope, and the live organisation loop is T12's.
