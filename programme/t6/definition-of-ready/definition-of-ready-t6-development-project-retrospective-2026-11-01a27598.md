---
document_id: "01a27598-ba54-755f-9b7c-c1a331f201aa"
version: 1
title: "Definition of ready — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:43:01.875847+00:00"
---

# Definition of ready — T6 Development project (retrospective, 2026-11-28)

## Independent

The project lands in this repository without another project's files: migration 0068, the actions and their tests are its own. Its dependencies are typed in the project row (T5, T13, P0) and delivered in earlier tranches, so no file overlap remains.

## Negotiable

The outcome is fixed — a governed chain with recorded steps and independent gates. The shape of each action, the test names and the store's refusal messages were settled at delivery against the schema, not in the brief.

## Valuable

The unit removes a named gap: a deployment that is not recorded, gated or reversible is a bespoke process. The delivered capability is the one way the conveyor changes itself with rollback, which is what B3 Self-development measures.

## Estimable

The baseline, the files and the acceptance are named: `migrations/0068_development_project.sql`, `crates/actions/tests/development_project.rs`, the merge commits `00094194` and `a8c22f8e`, and the 2026-11-27 live rollback record.

## Small

One project, one migration, one test file, one delivery unit (#80). The follow-on applier work belongs to another unit and is recorded in the closure review's open items, not smuggled into this one.

## Testable

Every scenario carries a test or a command: six named tests in `development_project.rs`, the coverage check, and the live rollback record for the deploy behaviour.

## Dependencies

T5 (kata) and T13 (tool platform) in the project row, plus the P0 programme definition. T5 and T13 delivered in trans 10 and 3; the close is not blocked on them.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
