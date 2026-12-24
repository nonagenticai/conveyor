---
document_id: "01a2662c-1067-701e-841e-7c41f0229f09"
version: 1
title: "S17 — Closure review (record completed, 2026-12-04)"
project: "S17"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:08:35.085483+00:00"
---

# Closure Review — S17 Native benchmark harness

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| fmt and clippy | Met in the delivered head's CI | the workspace's fmt and clippy checks |
| Served spec matches the lock | Met in the delivered head's CI | `--print-openapi --check-lock` in `ci-public.yml` |
| Banked logs reproduce the banked verdicts | Met in the delivered head's CI | `crates/actions/tests/benchmark_parity.rs` with the 2026-09-17 fixtures |
| Golden eval scripts reproduce | Met in the delivered head's CI | `crates/domain/tests/benchmark_specgen.rs` |
| Arm derivation and McNemar | Met in the delivered head's CI | the `conveyor-domain` benchmark tests |
| Workspace suite | Met in the delivered head's CI | the workspace test suite |
| Seed tool reproduces the committed artifact | Script checked in; recorded run receipt absent | `tools/seed-benchmark/` and the plan's `cmp` line |
| Four benchmark tables RLS-forced | Script checked in; recorded run receipt absent | the plan's `psql` probe on the compose database |
| Two tenants cannot see each other's run | Met in the delivered head's CI | `crates/api/tests/benchmark_rls.rs` |
| The sandbox is fail-closed | Met in the delivered head's CI | `apps/server/tests/benchmark_jobs.rs` |
| Live sandbox proof | No test artifact; live proof absent | the plan's named gap: `sandbox_live` is absent and no grading node exists |

The harness is present at the head: the four tables, the hashed seed artifact, the pure grader and
its twelve parsers, the sandbox adapter, the three arms, the driver and reaper, and the eight
actions. The live register carries no open rework package for S17.

## Evidence

- `migrations/0025_s17_benchmark.sql`; `seed/benchmark/verified50-v1.json` and its image lock;
  `tools/seed-benchmark/`; `crates/domain/src/benchmark/*`; `crates/store/src/{seed_benchmark,benchmark}.rs`;
  `crates/actions/src/benchmark/*`; `apps/server/src/sandbox.rs` — present at the head.
- `crates/actions/tests/fixtures/benchmark/2026-09-17/` — the frozen banked logs and results.
- The checked-in test targets above.
- Statement of Architecture Work and Delivery Contract — live, board-approved; Phase-G compliance
  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework
  packages.

## Open items

1. The seed tool's reproduction and byte-comparison gate has no recorded run receipt. The pinned
   parquet is not in the tree, so the reproduction cannot be re-run from the repository alone.
2. The RLS `psql` probe is a development-database observation, not a CI test; it has no recorded
   run receipt. The property is also asserted in `benchmark_rls.rs`, which runs in CI.
3. The live sandbox proof is absent, not merely unrecorded: no `sandbox_live` test and no grading
   node exist at this baseline. The plan records this as a named gap, and this review does not
   claim it.

## Decision

Close the S17 rework project. The oracle, arm, grader, RLS and fail-closed sandbox proofs are
checked in and run in CI, the architecture contracts and Phase-G review are live, and the rework
register is zero. The seed-tool and RLS receipts and the absent live sandbox proof are recorded as
open items for the release acceptance, not as passes.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.
