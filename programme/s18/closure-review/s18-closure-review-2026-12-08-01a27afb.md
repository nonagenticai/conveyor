---
document_id: "01a27afb-4c17-7163-b7f3-94e18036adcb"
version: 1
title: "S18 — Closure review (2026-12-08)"
project: "S18"
unit: "S18"
category: "closure-review"
published_at: "2026-12-15T18:36:10.053244+00:00"
---

# Closure Review — S18 Kata continuous improvement

Project: S18 — Kata continuous improvement · Tranche 9 · Issues #12, #30 · Plan:
`docs/plans/slices/S18-kata-improvement.md` · Reopened under the owner's retrospective rework and
re-certified at the 2026-12-04 record.

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| The `conveyor` arm measures one pinned subject through the public action surface | Met in the delivered head | the producer seam and `apps/server/tests/benchmark_arm.rs`; the run pins `subject_kind`/id (S18 §5) |
| Two versions compare with an exact McNemar delta | Met in the delivered head | `crates/api/tests/benchmark_trend.rs`; `benchmark_runs.trend` derives the points, no new table |
| The improvement job does what a person does and records keep/revert | Met live | run `01a253f0-1212-753b-93f2-4a0f48e6a19f`: `keep`, p = 0.0020, 10 candidate-only vs 0 baseline-only, at deployed revision `0e1f1d4c4f4d7020f0a5751dd729c36af34aee95`; `docs/evidence/2026-12-08-s18-verified50-verdict.md` |
| Screen 14's version-to-version trend and regression flag | Delivered with the S12 surface | the screen rows and `improvement.spec.ts` (S18 §5) |
| The instrument repair (#1735) admits the case's failing-test material, never the gold patch | Met in the delivered head | the golden-eval-script oracle (50/50 non-empty commands) and the session projection test (S18 §5) |

The aggregate is built: the arm, the trend query, the improvement job and the screen are live; the
live verdict is decisive on the comparable pairs. The project's one open unit, #12, closed
2026-12-08T09:24:41Z; its reopened acceptance — a fresh live run at a deployed revision carrying
#638 with a recorded verdict — is #1687, closed 2026-12-08T09:24:40Z.

## Evidence

- WBS deliverable "The kata improvement loop — a conveyor-arm producer that measures one pinned
  subject" `01a22b25-9cdd-76c8-897b-4c7ea4bb209e` — accepted.
- Charter gate `01a22b20-3348-7d70-bbb3-0ea73c27ff95`; scope baseline
  `01a22b25-9deb-7769-9cb3-a544a1631b5e`, schedule `01a22b25-ae78-7c7d-a8ac-2e87d29202a4`, cost
  `01a22b25-d1d1-7dae-b8e9-ce769b18972e` — approved.
- Live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b`; Phase-G compliance review
  `01a2420e-4ca8-7a90-be7e-9334dc2096ab` — `consistent` (2026-12-04), citing the published
  standing delegation.
- The published output set: project brief, inception/architecture analyses, architecture design and
  the seven typed artefacts, Statement of Architecture Work, delivery contract, compliance review,
  WBS, registers, baseline, change control, evidence, user stories and acceptance — and this
  closure review.
- Tranche 9 — closed; zero open rework packages on the live register; S18 owns no open P0 (the
  ledger's `v1-s18-1` is resolved by `fa0ba44ac`).

## Open items

None. The one open unit, #12, closed 2026-12-08T09:24:41Z together with its reopened acceptance #1687, and the live keep/revert clause is met by the recorded `revert` verdict on candidate `01a27814-847d-7e9c-b55b-8307a57f6e8f` against promoted baseline `01a267e2-5377-756e-bb33-c2582f2d60f2` (all_cases p = 0.0013, 16 baseline-only vs 2 candidate-only, resolved 11 / withheld 39). The programme row `01a1d039-0d30-7f95-9d93-30eaabfec6da` reads `status: closed` with no `seed_live_drift`; tranche 9 is closed, the live register carries zero open rework packages, and S18 owns no open P0 (the ledger's `v1-s18-1` is resolved by `fa0ba44ac`). No open item remains.

## Decision

Close S18. Its one open unit landed, the live improvement verdict is decisive and recorded, every
declared output is published, the Phase-G review is consistent, and the register carries no open
P0. The withheld cases and the seed reconciliation are recorded above; nothing is waived.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded
2026-12-08.

## Evidence added 2026-12-15

- The live gate's recorded keep/revert clause is met: candidate run
  `01a27814-847d-7e9c-b55b-8307a57f6e8f` (labelled
  `conveyor-s18-kata20-tools50-final+failing-test`, agent `s18-kata-baseline` v8, 20 turns,
  `max_tool_calls 50`, `verdict_metric all_cases`) compared against the promoted baseline
  `01a267e2-5377-756e-bb33-c2582f2d60f2` recorded the improvement job verdict **`revert`**:
  `all_cases p = 0.0013` with a negative delta (16 baseline-only vs 2 candidate-only; graded
  p = 1.0000), resolved 11 / withheld 39. The loop rejected the candidate; the screen's
  comparison view reads the same `benchmark_runs.compare` numbers (p 0.0013, 16 vs 2).
- The programme row reconciliation is live: project S18 `01a1d039-0d30-7f95-9d93-30eaabfec6da`
  reads `status: closed`; `seed/programme.json` also reads `closed` (no `seed_live_drift`).
- Phase-G review packages remain answered by the 2026-12-04 rework record.
