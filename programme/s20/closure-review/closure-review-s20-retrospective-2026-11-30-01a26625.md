---
document_id: "01a26625-de91-7212-b621-61a3aa4df7f2"
version: 1
title: "Closure review — S20 (retrospective, 2026-11-30)"
project: "S20"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:05:42.966987+00:00"
---

# Closure Review — S20 Eval Hillclimb (retrospective, 2026-11-28)

## Outcome vs acceptance

The outcome is the hillclimb loop the plan's §1 states: the eval-hillclimb and cost-hillclimb methods run as rounds over one eval, each round's change is kept or reverted on the held-out number, and the climb ends with the winner named, a per-round train/test table, a paired delta with S17's exact McNemar, two before/after transcript pairs and failures classified across the five buckets. Against the plan's §7 acceptance set, the tree at the 2026-11-28 snapshot carries the migration `0029_s20_eval_climb_report.sql`, the three modules and every suite that section names, and the record marks the project measured built. No claim is made that the §7 commands ran: they are `rbuild` invocations, and the owner retired `rbuild` on 2026-11-20.

## Evidence

The evidence is the slice plan and its §5 build-time correction (the only new DDL is `eval_climb.narrative_md` in `0029`, since `eval_climb` itself shipped in S19's `0026`), the modules `crates/domain/src/eval/climb.rs`, `crates/store/src/eval/climb.rs` and `crates/actions/src/eval/climbs.rs`, and the suites `eval_climb_schema` (store), `eval_climb_rules` (domain) and `eval_climb_gate`, `eval_compare`, `eval_regrade`, `eval_stall`, `eval_cost_walk` and `eval_final` (actions), all present in the tree on 2026-11-28. The record at the pinned snapshot is the project row, closed and measured built; the manifest is `acceptance/programme/S20.toml`, which this pack does not read.

## Open items

Three items stay open. `project_in_unauthorised_tranche:S20` is P0 and clears only on the sponsoring group's authorisation of tranche 9, not on anything this pack authors. The plan's §7 gate text still names `rbuild --gate`, retired by the owner on 2026-11-20; the replacement instrument is the repository's GitHub-hosted `preflight.yml` workflow for the compile and lint verdict, and this closure records the retirement rather than claiming either command ran for this slice. And the factory declares only `closure-review` in `meta.closure_outputs`, while `project-brief` and `evidence` are the project's `meta.expected_outputs`: this pack supplies all three, and the close remains conditioned on the sponsoring group's authorisation of tranche 9.

## Decision

The project is re-closed through the gate once the sponsoring group authorises tranche 9 and the P0 `project_in_unauthorised_tranche:S20` clears: this pack supplies the closure review and the declared outputs, but it does not give that authorisation and does not assert the close ahead of it. The closure is taken by an approver other than the requester under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the closure review is recorded in this pack, and the tranche-9 review is the forum that accepts it. No waiver is claimed, no check in the manifest is weakened, and the packages the Phase-G findings name are resolved by the artefacts, registers, contract and outputs this pack supplies — except the P0 tranche authorisation, which remains the sponsoring group's decision.
