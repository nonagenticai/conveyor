---
document_id: "01a2758a-22dc-71d7-a41d-c8c7784073db"
version: 1
title: "User stories — Plan spine (T1)"
project: "T1"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:33:42.354987+00:00"
---

# User stories — Plan spine (T1)

## Personas

- **The delivery project manager** — owns the project's baseline, its WBS and its change requests.
- **The governance approver** — decides gates; must be a person other than the requester.
- **The portfolio manager** — reads the in-flight set and the WSJF order across programmes.
- **The programme manager** — owns the dependency graph, the tranches and the programme-definition rows.
- **The BCM** — owns the benefit profiles and the benefits map.
- **The tranche reviewer** — decides continue, pause or stop at a tranche boundary.

## Stories

- As a delivery project manager, I want a frozen baseline and change requests that carry an impact block, so that scope, schedule and cost move only through a person's recorded decision.
- As a governance approver, I want the requester of a gate refused as its decider, so that dual control is real and not a convention.
- As a portfolio manager, I want the WSJF score computed from its four stored inputs, so that priority tracks the inputs and cannot be asserted.
- As a portfolio manager, I want the in-flight set computed from project status, so that the portfolio view lists exactly the active and paused work.
- As a programme manager, I want a dependency edge that would close a cycle refused, so that the graph stays a plan rather than contradictory prose.
- As the BCM, I want a benefit profile refused when its baseline, target, measurement method or owner is missing, so that every benefit has a measurement record.
- As the BCM, I want a benefits-map edge to name all five levels, so that each benefit traces from output to strategic objective.
- As a tranche reviewer, I want a review refused without baselines, benefit status and risk evidence, so that continue, pause or stop is decided on evidence.
- As a programme manager, I want tranche, cadence and stakeholder-profile rows, so that the MSP programme-definition set exists as rows rather than prose.

## Scenarios

```gherkin
@verify=T1.1
Scenario: a baseline reads its frozen snapshot after rows change
  Given a project whose baseline is taken
  When scope, schedule or cost rows change afterwards
  Then the baseline still reads its frozen snapshot and existing runs keep their pins

@verify=T1.2
Scenario: a change request without an impact block is refused
  Given a project with a baseline
  When a change request is filed without a scope, schedule, cost or risk impact block
  Then it is refused and no change row is written
  And a change request that carries the impact block records the baseline it changes and the approver's rationale

@verify=T1.3
Scenario: the requester cannot decide their own gate
  Given a gate whose requester is a user
  When that user decides the gate
  Then the decision is refused and the gate stays pending

@verify=T1.4
Scenario: WSJF recomputes when one of its inputs changes
  Given a row carrying the four WSJF inputs
  When one input changes
  Then the score read back changes and no score was stored

@verify=T1.5
Scenario: the portfolio lists only the in-flight set
  Given projects at active, paused, closed and archived
  When the portfolio view is read
  Then only the active and paused projects are listed

@verify=T1.6
Scenario: a two-node dependency cycle is refused
  Given A blocks B
  When B blocks A is created
  Then it is refused and neither edge is created

@verify=T1.7
Scenario: a deep dependency cycle leaves no row
  Given A blocks B, A blocks C, B blocks D and C blocks D
  When D blocks A is created
  Then it is refused and no partial dependency row exists

@verify=T1.8
Scenario: a benefit profile without its measurement record is refused
  Given a benefit profile missing its baseline, target, measurement method or owner
  When it is created
  Then it is refused and no register row is written

@verify=T1.9
Scenario: a benefits-map edge names its five levels
  Given a benefit and an edge to a strategic objective
  When the edge is recorded
  Then it names output, capability, operational outcome, benefit or disbenefit and strategic objective
  And an edge missing a level is refused

@verify=T1.10
Scenario: a tranche review without evidence is refused
  Given a tranche
  When its review is requested with no baselines, benefit status or risk-register evidence
  Then it is refused
  And with the evidence the review records continue, pause or stop

@verify=T1.11
Scenario: cadence and stakeholder-profile rows read back
  Given the programme-definition migrations
  When tranche, cadence and stakeholder-profile rows are written
  Then they read back as rows and no cadence materialisation is created
```

## Verify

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

The tests are real Postgres 18 integration tests; the issue's DoD requires that none is skipped.

## Links

- Plan: `docs/SPEC_V2.md` §12 T1 row; §5.1, §5.3, §5.5, §8.2, §8.3 (MSP, D62), §10.3.
- Issue #72; branch `issue/72-plan-spine` merged at `e3d7c4e`; dependencies #34 (T0, closed 2026-11-14), #73 (T2), #81 (T9), #82 (T10), #88 (T12).

## Notes

Reconstructed from the closed #72 record on 2026-11-28 for standard v4. The scenarios are the issue's ten acceptance criteria plus its smoke row; every one passed at `e3d7c4e`.
