---
document_id: "01a26649-f99b-7504-9c38-059e6213a1f7"
version: 1
title: "Closure review — T1 (retrospective, 2026-11-21)"
project: "T1"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:16:58.415418+00:00"
---

# Closure review — T1 Plan spine (retrospective, 2026-11-21)

## Outcome vs acceptance

The SPEC_V2 §12 gate, clause by clause, with the ten issue-#72 scenarios that prove it:

- **One project with a baseline.** Pass. `plan_spine.rs::a_baseline_does_not_move_when_rows_change` takes the baseline, edits the WBS row directly and reads the frozen snapshot unchanged. The live project had no baseline row at the 2026-11-21T18:51:39Z snapshot; this rework takes the scope baseline from the one WBS deliverable.
- **A change request.** Pass. `plan_spine.rs::a_change_request_without_impact_is_refused` refuses a change with no impact block or baseline (`422 change_impact_missing`) and accepts one carrying both.
- **A refused self-approval.** Pass. `approval_dual.rs::the_requester_cannot_decide_their_own_gate` returns 409, writes no `approval_decision` row, and a distinct approver then succeeds; `programme_baseline.rs::the_taker_cannot_approve_their_own_baseline` returns 409 `self_approval`.
- **WSJF recomputes from inputs.** Pass. `plan_spine.rs::wsjf_recomputes_when_an_input_changes` moves the read score from 3.0 to 4.5 after editing the four inputs, and `information_schema` has no `wsjf` column.
- **The portfolio view lists the in-flight set.** Pass. `plan_spine.rs::the_portfolio_lists_only_the_in_flight_set` lists active and paused, excludes closed and archived, and the status set is read from tenant configuration with default `active,paused`.
- **A dependency cycle is refused.** Pass. `plan_spine.rs::a_two_node_dependency_cycle_is_refused` returns 409 `dependency_cycle`; `::a_deep_dependency_cycle_leaves_no_row` refuses a four-node diamond plus D→A and leaves the edge list unchanged.
- **A benefit profile without baseline, target, method or owner is refused.** Pass. `plan_spine.rs::a_benefit_without_baseline_target_method_or_owner_is_refused` returns 422 `benefit_profile_incomplete` and leaves no row.
- **A benefit-map edge names its five levels.** Pass. `plan_spine.rs::a_benefit_map_edge_names_its_five_levels` refuses an edge missing its strategic objective (422 `benefit_map_incomplete`) and stores a complete edge.
- **Additional issue-#72 scenario: a tranche review needs evidence.** Pass. `plan_spine.rs::a_tranche_review_without_evidence_is_refused` returns 422 `tranche_evidence_missing` without baselines, benefit status and the risk register; with them the review records `continue` and the tranche state becomes `closed`.

## Evidence

- Delivery commit `e3d7c4eb2bc1b0b4ee2a1b7ba561bf119d75a002` (2026-11-17 06:30:42 +0100), "plan spine: T1 — the rows, the actions and the ten scenarios (#72) (#250)"; issue #72 CLOSED, GitHub updatedAt 2026-11-17T05:31:04Z.
- Schema `migrations/0044_plan_spine.sql`: the eleven plan-spine and MSP tables plus the widened `governed_asset` kind CHECK; every table tenant-scoped with FORCE RLS.
- Tests: the ten named functions above in `crates/actions/tests/plan_spine.rs`, `crates/api/tests/approval_dual.rs` and `crates/actions/tests/programme_baseline.rs`.
- Published inception analysis `01a1e683-1569-7742-bfcb-4c8ed08c0e51` (2026-11-16T22:38:46.994966Z) and architecture design `01a1e683-33ff-75ab-ba17-a7d75400afc6` (2026-11-16T22:38:49.104890Z), both measured at main@cc88052.
- Tranche 1 `01a1e9e0-d787-7f5c-b5ed-15b05f3dc531`, state `authorised` from 2026-11-21T01:11:46Z by the tranche-0 `continue` review `01a1ed84-e111-7082-9fa8-7fe77ccc9024`; the live register records the earlier out-of-sequence closure as the accepted P0 issue `U3-EXC-T1` (`01a1fbac-713e-7d4f-b114-e02378152d3a`).
- This rework records the charter, the Statement of Architecture Work, the delivery contract, the seven A–D artefacts, the scope baseline, this Phase-G review and this closure review; it declares the closure output `closure-review` and publishes the expected outputs `project-brief` and `evidence`.

## Open items

- **Original governance record: not recoverable.** No charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review was authored before the 2026-11-17 close. The records in this set are retrospective.
- **Out-of-sequence closure.** T1 closed on 2026-11-17, before tranche 1 was authorised on 2026-11-21; the live register carries the accepted P0 issue `U3-EXC-T1` describing the retrospective exception. This review re-closes the project under the standing delegation and does not claim the original close met the tranche entry criteria.
- **The baseline is recorded by the rework.** The gate clause "one project with a baseline" was proved by P1.1 but the live project had no baseline row at the snapshot; the rework takes the scope baseline from the one WBS deliverable.
- **T10 deferrals.** Cadence materialisation, PI planning and the benefits-realization procedure are T10. T1 stores the rows and the refusals; the Portfolio page's WSJF-backlog, cadence and capacity tabs remain fixtures, and only `portfolio.in_flight` is live.
- **Manifest result not asserted.** `acceptance/programme/T1.toml` is the rework's acceptance instrument; this retrospective review does not assert a manifest run that the facts do not record.

## Decision

Record the compliance level **compliant**. Close the `mandatory_artefacts` gap: the seven Phase A–D artefacts, the Statement of Architecture Work, the delivery contract and the Phase-G review are published. Re-close T1 through the one gate with the closure output `closure-review` and the expected outputs `project-brief` and `evidence`, decided by an approver other than the requester, against the T1 acceptance instrument. This is a retrospective record under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; it states the evidence that exists and does not claim a contemporaneous review that was never written.
