---
document_id: "01a2664a-2558-7473-8c86-f2368526a102"
version: 1
title: "Evidence — T1 (retrospective, 2026-11-21)"
project: "T1"
unit: ""
category: "evidence"
published_at: "2026-12-11T18:17:03.650146+00:00"
---

# Evidence — T1 Plan spine (retrospective, 2026-11-21)

## Claim

T1 delivered the plan spine and its ten-scenario gate: a frozen baseline, controlled change, a refused self-approval, WSJF recomputation, the in-flight portfolio, cycle refusal, the benefit-profile and benefit-map refusals, and an evidence-bearing tranche review — proved by named tests against real Postgres 18.

## Evidence

- **Delivery:** commit `e3d7c4eb2bc1b0b4ee2a1b7ba561bf119d75a002`, 2026-11-17 06:30:42 +0100, "plan spine: T1 — the rows, the actions and the ten scenarios (#72) (#250)"; issue #72 is CLOSED (GitHub updatedAt 2026-11-17T05:31:04Z).
- **Schema:** `migrations/0044_plan_spine.sql` adds `wbs_node` (four non-negative WSJF inputs, no score column), `project_baseline` (append-only frozen snapshot), `project_register_item` (six kinds; a change CHECK requires `baseline_ref` and `meta.impact`), `project_dependency` (four edge kinds; self-edge CHECK; cycle check in the creating transaction), `programme_cadence`, `programme_tranche`, `benefit_profile`, `benefit_link` (five-level CHECK), `benefit_transition`, `stakeholder_profile` and `programme_baseline`, and widens `governed_asset`'s kind CHECK.
- **Tests:** `crates/actions/tests/plan_spine.rs` — `a_baseline_does_not_move_when_rows_change` (3.0 baseline/unchanged), `a_change_request_without_impact_is_refused` (422 then 201), `wsjf_recomputes_when_an_input_changes` (3.0 → 4.5, no `wsjf` column), `the_portfolio_lists_only_the_in_flight_set` (active/paused in, closed/archived out), `a_two_node_dependency_cycle_is_refused` and `a_deep_dependency_cycle_leaves_no_row` (409 `dependency_cycle`), `a_benefit_without_baseline_target_method_or_owner_is_refused` (422 `benefit_profile_incomplete`, no row), `a_benefit_map_edge_names_its_five_levels` (422 `benefit_map_incomplete` then 201), `a_tranche_review_without_evidence_is_refused` (422 `tranche_evidence_missing` then 200, state `closed`); `crates/api/tests/approval_dual.rs::the_requester_cannot_decide_their_own_gate` (409, no decision row, distinct approver succeeds); `crates/actions/tests/programme_baseline.rs::the_taker_cannot_approve_their_own_baseline` (409 `self_approval`).
- **Published inception record:** inception analysis `01a1e683-1569-7742-bfcb-4c8ed08c0e51` (published 2026-11-16T22:38:46.994966Z) and architecture design `01a1e683-33ff-75ab-ba17-a7d75400afc6` (published 2026-11-16T22:38:49.104890Z), both measured at main@cc88052; the design records D-T1-1 to D-T1-11 and maps every scenario to its test.
- **Governance:** tranche 1 (`01a1e9e0-d787-7f5c-b5ed-15b05f3dc531`) is `authorised`, authorised 2026-11-21T01:11:46Z by the tranche-0 `continue` review `01a1ed84-e111-7082-9fa8-7fe77ccc9024`; the live register records the project's earlier out-of-sequence closure as the accepted P0 issue `U3-EXC-T1` (`01a1fbac-713e-7d4f-b114-e02378152d3a`).

## Verification

An independent reader can read the named test functions and run them against real Postgres 18 in the repository's harness: the plan-spine suite in `crates/actions/tests/plan_spine.rs` and the requester-exclusion test in `crates/api/tests/approval_dual.rs`. The compile/test verdict is the repository's GitHub-hosted `preflight.yml`; the local gate is `cargo fmt --all -- --check` and `cargo metadata --locked --format-version 1` (`docs/plans/03-DELIVERY.md`). The rework records the acceptance instrument as `acceptance/programme/T1.toml`.

## Links

- Issue: https://github.com/nonagenticai/conveyor/issues/72
- Commit: `e3d7c4eb2bc1b0b4ee2a1b7ba561bf119d75a002`
- Specification: `docs/SPEC_V2.md` §8.2, §8.3, §12 (T1)
- Schema: `migrations/0044_plan_spine.sql`
- Published inception analysis: `01a1e683-1569-7742-bfcb-4c8ed08c0e51`
- Published architecture design: `01a1e683-33ff-75ab-ba17-a7d75400afc6`
- Acceptance instrument: `acceptance/programme/T1.toml`

## Gap

- No contemporaneous charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review existed at the 2026-11-17 close; this set is retrospective and does not attest contemporaneous intent.
- At the 2026-11-21T18:51:39Z snapshot T1 had no `wbs_node` row, no `project_baseline`, no architecture contract, no compliance review, and no `project-brief` or `evidence` output; this rework records or publishes them.
- T1 ships the MSP rows and refusal rules only; cadence materialisation and PI planning and the benefits-realization procedure are T10. The Portfolio page's WSJF-backlog, cadence and capacity tabs remain fixtures; only `portfolio.in_flight` is live.
- The `acceptance/programme/T1.toml` run result is not asserted by this evidence document; the ten scenarios are evidenced by the named tests, and the manifest is the rework's acceptance instrument.
