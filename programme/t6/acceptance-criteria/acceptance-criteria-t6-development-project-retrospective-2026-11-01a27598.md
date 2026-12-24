---
document_id: "01a27598-b9b5-7355-9c26-5bec9f12571a"
version: 1
title: "Acceptance criteria — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:43:01.731638+00:00"
---

# Acceptance criteria — T6 Development project (retrospective, 2026-11-28)

## Scenarios

- AC1: a development project records every step from lane to live verify on one row.
- AC2: a red CI run refuses the merge gate.
- AC3: the implementer cannot decide the gates that judge it, and a project cannot change its own gates.
- AC4: a deploy without a tested rollback is refused; an exercised rollback records both digests and the schema generation.
- AC5: auto-merge defaults off and reads the tenant policy row.
- AC6: the project row, coverage and programme agree at the close.

## Verify commands

- `cargo test -p conveyor-actions --test development_project` — AC1 to AC5.
- The store test `the_database_refuses_a_lesson_with_one_independent_ref` is T8's, not this project's.
- `python3 scripts/build-coverage.py --check` — AC6's coverage agreement at the merge head.

## Results

All six pass. AC1–AC5 are the named tests in `crates/actions/tests/development_project.rs`; AC4 is additionally evidenced by the 2026-11-27 live rollback, which ran a binary embedding migrations through 0080 against a database at 0081 and recorded both digests with a health check at each step.

## Status

Accepted. The project closes through its gate in tranche 11; the closure review records `Close`, and the live rollback's applier gap (the behaviour was exercised through the deployment repository, not conveyor's own applier) is recorded as another unit's scope.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #80 — T6 — Development project
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
  - #1333 — record: T19F — the 3 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22ba4-af86-775f-bc6b-6ce2264887bd.html`.
