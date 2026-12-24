---
document_id: "01a2759c-aba7-723a-9910-facd9021401b"
version: 1
title: "Definition of ready — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "definition-of-ready"
published_at: "2026-12-14T17:48:11.078378+00:00"
---

# Definition of ready — T20 Org charts, the chain of command and RACI

## Independent

Each unit is one issue, one branch and one PR, and lands only its own files (`docs/plans/T20/bdd-pack.md`, per-unit INVEST rows).

- U1: blocked-by none; lands `migrations/0119` and the position store/domain/actions files.
- U2: blocked-by U1; lands `crates/actions/src/invoke.rs`, `spec.rs`, the `escalate_for` action and the implementer reframe.
- U3: blocked-by U1 (`raci_assignment.position_id`); lands `migrations/0121` and the raci modules only.
- U4: blocked-by U1 and U3; its registry/mirror sequencing follows U2; lands `migrations/0122` and the collaboration/messages/queues modules.
- U5: blocked-by U1–U4; lands `apps/web/src/screens/org_chart.rs`, the two sibling routes, three Playwright specs and the walk route set.
- U6: blocked-by U1–U5 and U7; lands one seed row and the acceptance record.
- U7: blocked-by U3 and U2; lands the sole-holder mode, `benefits.accountable_seat` and their tests.

## Negotiable

The outcome is fixed in every unit (the refusals, the resolution order, the states); the mechanics are settled at delivery. Examples: U1's view SQL and store split; U2's precheck insertion point and delegation-clock test shape; U3's split between the partial index and the action check; U4's `thread_id`-only membership and `meta` refs; U5's scope-switcher shape and DOM-tree rendering; U6's tranche-review wording; U7's definition of "active human member" and where the mode lives.

## Valuable

Each story's `so that` names a measured gap from plan §2: no report-to/chain/org-chart product hit (U1); escalation is prose and separation of duties is one column (U2); `grep -rn "raci"` returns zero (U3); messaging must not become chat (U4); `/organisation` lists jobs, no chart or RACI, and no production screen may render a fixture (U5); the seed, spec and live record must not disagree (U6); a solo tenant must operate without weakening dual control (U7).

## Estimable

Baseline `main@831e63929`; each unit names its files and command shapes. U1: `0119_organisation_position.sql`, position modules, `positions.*`, `chain_of_command`. U2: `invoke.rs`, `spec.rs`, positions module, HTTP harness. U3: `0121_organisation_raci.sql`, raci modules, `raci.*`. U4: `0122_collaboration.sql`, message columns, collaboration/messages/queues modules and views. U5: `org_chart.rs`, two routes, three specs, walk routes. U6: the T20 seed row, `seed_programme.rs`, the T12 instrument, the tranche record. U7: the RACI action, the authority resolver, `benefits.accountable_seat`.

## Small

Every unit is one run scale: U1 one migration set and one action family; U2 one resolution step, one action, one column reframe; U3 one migration and one action family; U4 one migration and three read actions; U5 three screens, three specs and the walk route set; U6 one seed row and one acceptance re-run; U7 one mode and one read.

## Testable

Scenario counts are unique per `@verify`: U1 5, U2 6, U3 4, U4 5, U5 14, U6 4, U7 6 (44 total). Every refusal is its own scenario; U2's primary withholding refusal has an HTTP shape, not a unit-call shape; U4.2 compares the card's lane, assignee and version before and after the note; every U5 state asserts against the live read.

## Dependencies

U1 → U2, U3; U2 → U4; U4 → U7; U3 → U7; U7 → U5; U1–U4 + U7 → U5; U1–U5 + U7 → U6. Programme dependencies: T0, T1 (#72), T2 (#73), T9 (#81), T10 (#82), T19 (#606), P0 (#120), with T12 related. A blocking dependency that is not merged means the unit is not ready to start. Source: `docs/plans/T20/project-wbs-baseline-registers.md` §4.3 and the bdd-pack INVEST rows.
