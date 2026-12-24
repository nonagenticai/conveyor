---
document_id: "01a2758a-5b06-72f1-a4e2-eed0f6ba3195"
version: 1
title: "Definition of ready — Decision ladder (T2)"
project: "T2"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:58.285908+00:00"
---

# Definition of ready — Decision ladder (T2)

## Independent

T2 consumes T0's five decision-family tables (`migrations/0040_organisation.sql:216-360`) and T1's merged base; it creates its own migration, its own `crates/actions/src/ladder/` module, its own `crates/domain/src/ladder.rs` and its own test file, so it shares no file with a concurrent delivery. The four parts are file-disjoint and sequenced inside the one issue: schema, recording and evaluation, version pins, generation split.

## Negotiable

The outcome is fixed — the four claims of the seed's `meta.gate`. The action namespace was open at readiness: the ADR family already owned `decisions.*`, so the split (`ladder.*`, `decision_policies.*`, `refinements.*`, `laya_configs.*`) was recorded as open question 2 with a default and adopted at delivery, amending §10.4.

## Valuable

T2 removes the named gap: the three decision shapes were separate tables (`audit_event`, `run_step.judge`, `approval_decision`) and no store module inserted a `decision`. It satisfies the seed gate and unblocks T3, T5, T7, T13, T16 and T12.

## Estimable

Baseline `main@87639c0`, measured 2026-11-17. The issue's current-state table names each part's evidence, including four ABSENT findings — zero-file `git grep` counts for the refinement, the version pins and the generation types. Every file to create is named: the ladder migration (planned 0045, delivered 0046), `crates/actions/src/ladder/`, `crates/domain/src/ladder.rs`, `crates/actions/tests/decision_ladder.rs`.

## Small

One issue #73, one branch `issue/73-decision-ladder`, one PR. Five criteria across four parts; the out-of-scope list holds the consumers (T3, T4, T5), the prompt compiler, budget and metering.

## Testable

Every criterion carries a named test or doctest with a per-criterion command. The integration tests run against a real Postgres fixture (`support::Pg`, `support::Running`, `support::Seeded`) and a laya stub; the type-level proof is a `compile_fail` doctest.

## Dependencies

- blocked-by: #72 (T1) — merged `e3d7c4e`, closed 2026-11-17; the seed's `depends_on` also names P0.
- blocks: #74 (T3), #77 (T5), #78 (T7), #76 (T13), #85 (T16), #88 (T12).
- related: #46, whose ADR queue is superseded by #243 (merged `59e2e04`).

## Notes

Reconstructed for standard v4 on 2026-11-28; the project's closed state and the issue's measured table are the record's.
