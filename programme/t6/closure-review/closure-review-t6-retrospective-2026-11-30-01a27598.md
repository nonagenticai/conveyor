---
document_id: "01a27598-ca20-7331-a9f5-4a1695756b7d"
version: 1
title: "Closure review — T6 (retrospective, 2026-11-30)"
project: "T6"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:43:03.840897+00:00"
---

# Closure Review — T6 Development project (retrospective, 2026-11-28)

## Outcome vs acceptance

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A development project records every step from lane to live verify | `crates/actions/tests/development_project.rs::a_development_project_records_every_step_from_lane_to_live_verify`; migration `0068_development_project.sql` | pass |
| A red CI run refuses the merge gate | `development_project.rs::a_red_ci_run_refuses_the_merge_gate` | pass |
| The implementer cannot decide the gates that judge it | `development_project.rs::the_implementer_cannot_decide_its_own_merge_gate`, `::a_development_project_cannot_change_the_gates_that_judge_it` | pass |
| A deploy without a tested rollback is refused; an exercised rollback records both digests and the schema generation | `development_project.rs::a_deploy_without_a_tested_rollback_is_refused`, `::an_exercised_rollback_records_both_digests_and_the_schema_generation`, `::an_application_rollback_across_a_non_additive_migration_is_refused` | pass |
| Auto-merge defaults off and reads the tenant policy row | `development_project.rs::auto_merge_defaults_off_and_reads_the_tenant_policy_row` | pass |
| The project row, coverage and programme agree | #80 closed; PRs #658 (`00094194`) and #672 (`a8c22f8e`); `build-coverage.py --check` green at `7d5ef094` | pass |

## Evidence

- Delivery merges `00094194130b2e652a2c62fe1f0c11ccfa3e3fdb` (PR #658) and `a8c22f8e3401d66f2e2f00d579ee00d73b7775b3` (PR #672).
- Schema: `migrations/0068_development_project.sql`.
- Behaviour: the six named scenarios in `crates/actions/tests/development_project.rs`.
- Live rollback: `docs/evidence/2026-11-27-rollback-migration-boundary.md` — a binary embedding migrations through 0080 against a database at 0081, both digests and `/health` 200 at each step.

## Open items

- The live rollback was exercised through the deployment repository and the GitOps reconcile path, not through conveyor's own deploy applier; the applier gap stands and is another unit's scope.
- The rollback proof covers one migration boundary; a destructive boundary has the refusal test but no live exercise.
- The tranche-11 authorisation is not claimed here; it is the programme chain's act.

## Decision

Close. Acceptance is met on the evidence above; the applier gap and the boundary note are recorded as other scope, and this review does not manufacture a tranche authorisation.
