---
document_id: "01a2758a-22dc-7441-8d57-f6e6dc3d9d6c"
version: 1
title: "Definition of done — Plan spine (T1)"
project: "T1"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:42.425998+00:00"
---

# Definition of done — Plan spine (T1)

## Acceptance criteria

| Scenario | Evidence | Verify |
|---|---|---|
| `@verify=T1.1` baseline frozen when rows change | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_baseline_does_not_move_when_rows_change` |
| `@verify=T1.2` change request without impact refused | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_change_request_without_impact_is_refused` |
| `@verify=T1.3` requester cannot decide their own gate | pass at `e3d7c4e` | `cargo test -p conveyor-api --test approval_dual the_requester_cannot_decide_their_own_gate` |
| `@verify=T1.4` WSJF recomputes from its inputs | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine wsjf_recomputes_when_an_input_changes` |
| `@verify=T1.5` portfolio lists only the in-flight set | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine the_portfolio_lists_only_the_in_flight_set` |
| `@verify=T1.6` two-node dependency cycle refused | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_two_node_dependency_cycle_is_refused` |
| `@verify=T1.7` deep dependency cycle leaves no row | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_deep_dependency_cycle_leaves_no_row` |
| `@verify=T1.8` benefit without its measurement record refused | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_benefit_without_baseline_target_method_or_owner_is_refused` |
| `@verify=T1.9` benefits-map edge names its five levels | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_benefit_map_edge_names_its_five_levels` |
| `@verify=T1.10` tranche review without evidence refused | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine a_tranche_review_without_evidence_is_refused` |
| `@verify=T1.11` cadence and stakeholder-profile rows read back | pass at `e3d7c4e` | `cargo test -p conveyor-actions --test plan_spine cadences_and_stakeholder_profiles_are_rows` |

## Evidence at completion

The #72 evidence table records `pass` at `e3d7c4e` for all eleven scenarios; the issue is closed. The PR-head gates: clippy with `-D warnings`; the workspace suite in CI (2343 tests); `--print-openapi --check-lock`; the design-pack data step; the registry parity test (378 actions, all sampled). The local full suite was green except `bus_delivery`, which needs Redis and passed in CI.

## Repo gate

The repo gate at the exact head was the clippy gate, the workspace suite, the OpenAPI lock check, the design-pack data step and the registry parity test. The historical DoD names `rbuild --gate`; that route is retired — the compile/lint verdict is the repository's GitHub-hosted preflight and the PR's CI. The plan-spine tests run against real Postgres 18 and none is skipped.

## Merge and closure

One issue #72, one branch `issue/72-plan-spine`, one PR merged at `e3d7c4e`; the issue is closed. Out of scope and left to their own units: the decision ladder (T2), the PM job (T3), cadence materialisation and PI planning (T10), the tranche review and benefits-realization procedures (T10), and metrics (T11). The Portfolio page's WSJF-backlog, cadence and capacity tabs stay fixtures; only the in-flight set became live.

## Links

- Issue #72; `docs/SPEC_V2.md` §12 T1 row, §5.1, §5.3, §5.5, §8.3 (MSP, D62), §10.3.
