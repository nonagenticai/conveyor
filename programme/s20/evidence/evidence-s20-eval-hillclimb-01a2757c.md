---
document_id: "01a2757c-8d17-74bb-b863-03df9f064d3a"
version: 1
title: "Evidence — S20 Eval hillclimb"
project: "S20"
unit: "S20"
category: "evidence"
published_at: "2026-12-14T17:02:54.765948+00:00"
---

# Evidence — S20 Eval Hillclimb (retrospective, 2026-11-28)

## Claim

S20 delivers the hillclimb loop over one eval: rounds propose one change each and are kept or reverted on the held-out number; the split is S19's and cannot be redrawn; comparison calls S17's exact McNemar and refuses across versions, graders or splits; two flat rounds force a five-bucket categorisation before another content round; cost search is a goal whose adoption gates are registered before round 1; and the climb ends with the winner named in the report.

## Evidence

The tree carries migrations/0029_s20_eval_climb_report.sql, crates/domain/src/eval/climb.rs, crates/store/src/eval/climb.rs and crates/actions/src/eval/climbs.rs, and the suites the plan's §7 names: crates/store/tests/eval_climb_schema.rs, crates/domain/tests/eval_climb_rules.rs, and crates/actions/tests/eval_climb_gate.rs, eval_compare.rs, eval_regrade.rs, eval_stall.rs, eval_cost_walk.rs and eval_final.rs. The plan's §5 records the build-time correction that eval_climb shipped in S19's 0026 and S20's only new DDL is eval_climb.narrative_md in 0029.

## Verification

An independent reader repeats the check from the repository at the pinned revision: run the plan's §7 suites and take the compile and lint verdict from the GitHub-hosted preflight route, then read the receipt the parent session writes against acceptance/programme/S20.toml. The plan's §7 text is written as rbuild invocations; rbuild was retired by the owner on 2026-11-20 (CONTRACT §16), so this evidence records the replacement instrument and claims that no retired command ran for this slice.

## Links

The plan is docs/plans/slices/S20-eval-hillclimb.md; the manifest is acceptance/programme/S20.toml; the project row is 01a1d039-0d31-7d0f-ab1f-16240952e223 on programme 01a1d039-0d24-7d16-ae52-4841e96ccfac; tranche 9 is 01a1e9e1-20dd-7cda-bd8b-e4fabe1d5db9; the P0 project is 01a1dcb8-d24b-76de-b901-56fd56e001bc; and the decision authority is the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Gap

Two limits are recorded. The record carries S20 as measured built, but the plan's §7 acceptance commands were never run in the retired form and no replacement run is archived in this pack, so the pack's acceptance claim rests on the record's measurement and the tree's contents rather than on a captured exit code. And the cost walk's price screen is computed from inference_call, which this pack does not exercise; a cost walk's first live run is the first evidence for that half.
