---
document_id: "01a27596-a8a1-7127-b61e-0659e0d9f58a"
version: 1
title: "User stories — S18 Kata continuous improvement (retrospective, 2026-11-28)"
project: "S18"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:40:37.754101+00:00"
---

# User stories — S18 Kata continuous improvement (retrospective, Phase G)

## Personas

A kata coach who runs the improvement loop and decides whether a candidate is kept or reverted; a capability owner who publishes a capability_agent version and needs to see it measured; and a reviewer who must be able to read the same comparison the job invoked. Each is a role the slice plan names, and none is a screen user of S18's own making: screen 14 is declared for S12.

## Stories

As a kata coach, I want a benchmark run to pin the subject version that produced it, so that a keep or revert decision names what was measured. As a capability owner, I want my candidate compared with the promoted baseline on paired instances, so that a one-instance win is not read as an improvement. As a reviewer, I want the trend and the verdict derived from the same stored rows, so that I can recompute the decision the job recorded.

## Scenarios

S1 a missing or unready binding is 409 arm_not_ready before the first case; S2 a scope, prompt or capability failure is recorded as no_attempt, never as a model failure; S3 two versions of one subject compare with an exact McNemar delta and direction; S4 a non-comparable run is refused and surfaced, not averaged; S5 the job starts, waits, compares and records keep, revert or inconclusive; S6 a dead job leaves the run's lifecycle to S17's benchmark.reap.

## Verify

cargo test -p conveyor-api --test benchmark_arm, cargo test -p conveyor-api --test benchmark_trend and cargo test -p conveyor-server --test benchmark_improvement are the plan's §7 targets, and all three suites exist in the tree on 2026-11-28; the web contract is npx playwright test apps/web/e2e/improvement.spec.ts, whose spec also exists. The pack's own content check and receipt verify the record, not the product gate.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #12 — S18 — executor-backed producers and the real improvement loop
  - #30 — S18: the real improvement-loop proof at one deployed revision
  - #938 — benchmark: the baseline arm refuses 5 of 12 cases on a 64 KiB source cap
  - #954 — programme: tranche 9 — S18, S20, S21 packs, readiness and S20's closure review
  - #1151 — bug: a deploy roll's leaked claims spend the producer's attempt budget, so cases are written no_attempt
  - … and 1 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b23-95e4-7128-8296-6e7dfc592be5.html`.

## Notes

- Scope: the stories of S18 — Kata continuous improvement; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
