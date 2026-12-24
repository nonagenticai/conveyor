---
document_id: "01a27597-0e02-7187-8922-ce96b4bb383d"
version: 1
title: "Project Brief — S20 (retrospective, 2026-11-30)"
project: "S20"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:41:06.052901+00:00"
---

# Project Brief — S20 Eval Hillclimb (retrospective, 2026-11-28)

## Outcome

The eval and cost hillclimb methods become a loop over one eval: a goal with a direction and a hold list, a stopping condition, and rounds that each propose one change, run the full case set, and are kept or reverted on the held-out number. The climb ends with the winning version named, a per-round table with train and test side by side, a paired delta with S17's exact McNemar, two before/after transcript pairs, and the failures nobody could fix classified by cause.

## Boundary

S20 owns the climb state, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. It does not own a UI — screen 21 is declared here for S12 — a second model runtime, a second McNemar, the eval runner or the split (S19 owns both), the approval state machine, or any automatic application of a change to production code: applying a winner is a person's procedures.update.

## Reuse sources

The plan's §4 names what S20 reuses: eval-hillclimb.md for the wall, the stopping rules, the bucket vocabulary and the revert rules verbatim; cost-hillclimb.md for the search order and the rule that adoption gates are registered before round 1; eval-audit.md §5 for the noise-floor arithmetic; S17's crates/domain/src/benchmark/mcnemar.rs for the exact test, called rather than copied; and S18's kata improvement plan for the constraint that a measurement loop consumes the public surface.

## Inception units

The plan's build order is the inception sequence: migration 0029 for eval_climb.narrative_md; the loop machine with keep_or_revert and the stopping predicate in domain::eval::climb; the store and the start/get/list/stop actions with the eval_climb_plan sign-off; the round action with prediction and summary.suspicious; the compare action with the not_comparable refusal; the stall-triage round; the cost walk; and the final report. Part A is steps 1 to 4 and Part B is steps 5 to 8.

## Dependencies

The record's depends_on carries needs S19: S19 supplies eval, eval_version, eval_case and eval_metric, the case runner, the four grader kinds, eval_runs with variant, round, change_md, change_patch, summary and narrative_md, the report with mean, CI, noise floor and cost, and the split with its digest drawn once. S17 supplies the exact McNemar. S12 is the consumer of screen 21's read model. The dependency that matters most is the split: the climb cannot redraw it, so its held-out number is not one it chose.

## Acceptance

Acceptance is the plan's §7 gate set — eval_climb_schema (one table RLS-forced, no climb spend column), eval_climb_gate (a climb cannot redraw the split, and no round before the plan is signed), eval_regrade, eval_compare, eval_climb_rules, eval_stall (a fourth content round is refused), eval_cost_walk (no round without registered gates), eval_final, and the served OpenAPI lock. The tree carries every named suite at the 2026-11-28 snapshot and the record marks the project measured built; the §7 commands are rbuild invocations, retired by the owner on 2026-11-20, and this brief claims none of them ran.

## Capabilities

Hillclimb orchestration with a stopping predicate; round execution as an eval_run under S19's existing tick; paired comparison with the exact McNemar and a refusal across versions, graders or splits; stall triage that forces a five-bucket categorisation; cost search as a goal on the same rounds with adoption gates registered first; and a final report that names the winner and declares screen 21's read model. Each capability is delivered by a named module in the Phase C catalog.

## Plan

The plan is docs/plans/slices/S20-eval-hillclimb.md; the build is recorded complete in the record at the pinned snapshot, and this brief is the retrospective reading of it. The tranche-9 rework publishes the lifecycle set this brief belongs to, and the tranche-9 review is the forum that accepts the re-close. No further build step is claimed by this brief, and the tranche authorisation remains the sponsoring group's decision.
