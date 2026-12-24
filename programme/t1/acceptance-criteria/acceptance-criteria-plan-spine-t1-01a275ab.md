---
document_id: "01a275ab-9ec0-729a-a827-8790badf699e"
version: 1
title: "Acceptance criteria — Plan spine (T1)"
project: "T1"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:52:08.682866+00:00"
---

# Acceptance criteria — Plan spine (T1)

## Scenarios

- `@verify=T1.1` — a baseline still reads its frozen snapshot when scope, schedule or cost rows change afterwards, and existing runs keep their pins.
- `@verify=T1.2` — a change request without a scope, schedule, cost or risk impact block is refused; one that carries the block records the baseline it changes and the approver's rationale.
- `@verify=T1.3` — a gate's requester cannot decide that gate; the gate stays pending.
- `@verify=T1.4` — the WSJF score read back changes when one of its four stored typed inputs changes, and no score is stored.
- `@verify=T1.5` — the portfolio view lists only the projects in the tenant's in-flight set (`active`, `paused` by default).
- `@verify=T1.6` — a two-node dependency cycle is refused.
- `@verify=T1.7` — a deep dependency cycle is refused and leaves no partial row.
- `@verify=T1.8` — a benefit profile missing its baseline, target, measurement method or owner is refused and writes no register row.
- `@verify=T1.9` — a benefits-map edge names all five levels; an incomplete edge is refused.
- `@verify=T1.10` — a tranche review without baselines, benefit status or risk-register evidence is refused; with evidence it records continue, pause or stop.
- `@verify=T1.11` — tranche, cadence and stakeholder-profile rows read back, and no cadence materialisation is created.

## Verify commands

- `@verify=T1.1` — `cargo test -p conveyor-actions --test plan_spine a_baseline_does_not_move_when_rows_change`
- `@verify=T1.2` — `cargo test -p conveyor-actions --test plan_spine a_change_request_without_impact_is_refused`
- `@verify=T1.3` — `cargo test -p conveyor-api --test approval_dual the_requester_cannot_decide_their_own_gate`
- `@verify=T1.4` — `cargo test -p conveyor-actions --test plan_spine wsjf_recomputes_when_an_input_changes`
- `@verify=T1.5` — `cargo test -p conveyor-actions --test plan_spine the_portfolio_lists_only_the_in_flight_set`
- `@verify=T1.6` — `cargo test -p conveyor-actions --test plan_spine a_two_node_dependency_cycle_is_refused`
- `@verify=T1.7` — `cargo test -p conveyor-actions --test plan_spine a_deep_dependency_cycle_leaves_no_row`
- `@verify=T1.8` — `cargo test -p conveyor-actions --test plan_spine a_benefit_without_baseline_target_method_or_owner_is_refused`
- `@verify=T1.9` — `cargo test -p conveyor-actions --test plan_spine a_benefit_map_edge_names_its_five_levels`
- `@verify=T1.10` — `cargo test -p conveyor-actions --test plan_spine a_tranche_review_without_evidence_is_refused`
- `@verify=T1.11` — `cargo test -p conveyor-actions --test plan_spine cadences_and_stakeholder_profiles_are_rows`

## Results

All eleven scenarios passed at the merged head `e3d7c4e`; the #72 evidence table records `pass` for every row. The PR-head gates were green: clippy with `-D warnings`, the workspace suite in CI (2343 tests), `--print-openapi --check-lock`, the design-pack data step and the registry parity test (378 actions, all sampled). The only local red was `bus_delivery`, which needs Redis and passed in CI. The historical DoD names `rbuild`; that route is retired — the compile and lint verdict is the repository's GitHub-hosted preflight and the PR's CI.

Reconstructed from the closed #72 record on 2026-11-28 for standard v4; it adds no new claim.

## Status

met — #72 is closed at `e3d7c4e` and every scenario has its pass row.

The status is met: issue #72 is closed at the merged head `e3d7c4e`, all eleven scenarios T1.1–T1.11 passed there, and the #72 evidence table records `pass` for every row. The PR-head gates were green at that head, with the only local red being `bus_delivery`, which needs Redis and passed in CI.

## Links

- Issue #72; `docs/SPEC_V2.md` §12 T1 row, §5.1, §5.3, §5.5, §8.2, §8.3 (MSP, D62), §10.3.
- Tests: `crates/actions/tests/plan_spine.rs`, `crates/api/tests/approval_dual.rs`.
