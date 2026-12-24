---
document_id: "01a27598-fdaa-71cd-a751-8fdf186508da"
version: 1
title: "Definition of ready — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:43:17.275870+00:00"
---

# Definition of ready — T8 Organisational memory (retrospective, 2026-11-28)

## Independent

The project lands in this repository without another project's files: migration 0069, the lesson actions and their tests are its own. Its dependencies are typed in the project row (T5, P0) and delivered earlier, and the T7 incident-reference limitation is recorded as other scope.

## Negotiable

The outcome is fixed — a governed lifecycle with a human gate. The lifecycle's states, the refusal messages and the test names were settled at delivery against the schema, not in the brief.

## Valuable

The unit removes a named gap: without a memory, every run relearns what a previous run already paid to learn. The delivered value is a doctrine row a later reader can challenge on its evidence and its review.

## Estimable

The baseline, the files and the acceptance are named: `migrations/0069_lesson_lifecycle.sql`, `crates/actions/tests/lessons.rs`, `crates/store/tests/lesson.rs`, the merge `57d8ef8f` and PR #664.

## Small

One project, one migration, two test files, one delivery unit (#79). Incident-reference lessons are explicitly another project's scope and are not smuggled into this one.

## Testable

Every scenario carries a test or a command: the three action scenarios, the store's constraint test, and the merge and preflight identifiers for the delivery.

## Dependencies

T5 (kata) supplies measured lessons from the execute → memory → lesson chain; P0 supplies the programme definition. Both delivered in earlier tranches; T7 owns incident references and is not a blocker for this lifecycle.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
