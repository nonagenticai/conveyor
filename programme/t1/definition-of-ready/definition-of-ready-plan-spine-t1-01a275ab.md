---
document_id: "01a275ab-a50d-7182-ba31-9b31b46ac06b"
version: 1
title: "Definition of ready — Plan spine (T1)"
project: "T1"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:52:10.240523+00:00"
---

# Definition of ready — Plan spine (T1)

## Independent

The unit is one migration set, one plan-spine action family and one test file (`crates/actions/tests/plan_spine.rs`, plus one case in `crates/api/tests/approval_dual.rs`), disjoint from T0's files. Its ordering is the typed dependency on #34, not a shared-file coupling.
Its ordering is the typed dependency on #34 rather than a shared-file coupling, so the unit can land without editing T0's files.

## Negotiable

The outcome is fixed — the five parts' scenarios. The implementation was settled at delivery; the four open questions the issue carried have stated defaults (`wbs_node` is a new table beside `outline_node` with no backfill; the WSJF inputs sit on `wbs_node`; the in-flight set is tenant configuration defaulting to `active,paused`; the stated default applies the requester refusal to all gates).
Those defaults were stated when the question was raised, so the scenarios stay fixed while the answers are the recorded choices rather than open questions.

## Valuable

It removes the named gap: at baseline `main@5cf3d75` no `project_baseline`, `project_register_item`, `project_dependency` or WSJF code existed, and the portfolio had no in-flight rule. It is the spine #73 (T2), #81 (T9), #82 (T10) and #88 (T12) build on.
The slice therefore closes the named gap at main@5cf3d75 and provides the spine the later slices build on.

## Estimable

Baseline `main@5cf3d75`, measured 2026-11-13, with references pinned at `main@48fc44c`; every part names its file and test target, and the acceptance is eleven test commands.
The baseline is main@5cf3d75, measured 2026-11-13, with references pinned at main@48fc44c; every part names its file and test target and the acceptance is eleven test commands.

## Small

One issue #72, one branch `issue/72-plan-spine`, one PR, merged at `e3d7c4e`. No slice was split out of the unit.
The whole unit is one issue #72, one branch issue/72-plan-spine and one PR, merged at e3d7c4e; no slice was split out of it and no unrelated change rides along.

## Testable

Every part carries a Given/When/Then scenario with a `@verify` id (`@verify=T1.1`, `@verify=T1.2`, `@verify=T1.3` and the rest through `@verify=T1.11`) and an exact command; the tests are real Postgres 18 integration tests and none is skipped. The DoD table has one row per scenario.
The scenarios use @verify=T1.1, @verify=T1.2, @verify=T1.3 and the rest through @verify=T1.11, each with an exact command; the tests run as real Postgres 18 integration tests and none is skipped, and the DoD table has one row per scenario.

## Dependencies

- blocked-by: #34 (T0) — `seed/programme.json` T1 `depends_on: ["T0"]`; closed 2026-11-14.
- blocks: #73 (T2); #81 (T9); #82 (T10); #84 (T11, soft — §12 calls T11 continuous); #88 (T12).
- related: #46, re-scoped by the ADR 0005 amendment (#243) to GPU-surface usage; it is not an absorption.
The dependency is recorded in seed/programme.json where T1 depends_on ["T0"]; T0 closed 2026-11-14. It blocks #73 (T2), #81 (T9), #82 (T10), #84 (T11, soft) and #88 (T12), and the related note #46 was re-scoped by the ADR 0005 amendment (#243) to GPU-surface usage, which is a related item rather than an absorption.

## Notes

Reconstructed for standard v4 on 2026-11-28 from the #72 body and its closed record.
The document was reconstructed for standard v4 on 2026-11-28 from the #72 body and its closed record; it records the readiness that existed at the unit's delivery and cites no evidence beyond that record.
