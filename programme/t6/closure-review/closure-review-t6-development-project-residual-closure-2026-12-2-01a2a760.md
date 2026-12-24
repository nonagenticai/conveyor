---
document_id: "01a2a760-4db5-72dd-98b4-7f382a1b2b94"
version: 1
title: "Closure review — T6 Development project (residual closure, 2026-12-24)"
project: "T6"
unit: "T6"
category: "closure-review"
published_at: "2026-12-24T09:27:30.817859+00:00"
---

# Closure review — T6 Development project (residual closure, 2026-12-24)

## Outcome vs acceptance

The gate is SPEC_V2 §12 T6: a real feature lands: lane → PR → CI → review → merge → deploy → live verify; the project cannot change its own gates; rollback tested.

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A development project records every step from lane to live verify | `crates/actions/tests/development_project.rs::a_development_project_records_every_step_from_lane_to_live_verify`; migration `0068_development_project.sql`; issue #80 closed by PR #658 (`00094194`) | pass |
| A red CI run refuses the merge gate | `development_project.rs::a_red_ci_run_refuses_the_merge_gate` | pass |
| The implementer cannot decide the gates that judge it | `development_project.rs::the_implementer_cannot_decide_its_own_merge_gate`, `::a_development_project_cannot_change_the_gates_that_judge_it` | pass |
| Auto-merge defaults off and reads the tenant policy row | `development_project.rs::auto_merge_defaults_off_and_reads_the_tenant_policy_row` | pass |
| A deploy without a tested rollback is refused; an exercised rollback records both digests and the schema generation | `development_project.rs::a_deploy_without_a_tested_rollback_is_refused`, `::an_exercised_rollback_records_both_digests_and_the_schema_generation`, `::an_application_rollback_across_a_non_additive_migration_is_refused` | pass |
| The project's own deploy applier carries the production deploy, live verify and rollback path | `crates/actions/src/development.rs` (`development_projects.deploy`, `.live_verify`, `.rollback`); `development_project.rs::a_production_deploy_and_live_verify_record_the_digest_and_migration_generation`, `::a_production_rollback_restores_the_prior_digest_and_observes_200` (no `GitHubStub` or `ops_rollback_stub`); receipt `docs/evidence/t6/production-deploy-rollback.json` executed 2026-12-21 | pass |
| The project row, coverage and programme agree | #80 closed; PR #672 (`a8c22f8e`) schema-aware evidence correction (#669); `build-coverage.py --check` green at `7d5ef094` | pass |

The three open items of the published closure review `01a27598-ca20-7331-a9f5-4a1695756b7d`
(2026-12-14) are reconciled against the evidence delivered by the closed issue #3136:

- **DISCHARGED** — the live rollback was exercised through the deployment repository and the
  GitOps reconcile path, not through conveyor's own deploy applier. The applier gap is closed:
  `development_projects.deploy` rolls out the container image and reads it back,
  `development_projects.live_verify` probes `/health` and records only a 200 serving the deployed
  digest, and `development_projects.rollback` restores the prior ReplicaSet through
  `ops.k8s_rollback` and re-probes `/health` at the restored digest. The committed receipt
  `docs/evidence/t6/production-deploy-rollback.json` records the disposable-workload exercise on
  2026-12-21 through those conveyor actions (deploy digest `sha256:c86e7e5d…`, rollback
  `sha256:1feb2679…` → `sha256:f63574ef…`).
- **RESIDUAL** — the rollback proof covers one migration boundary and the destructive boundary
  has the refusal test but no live exercise. The live receipt records `migration_generation` 233
  on both the deploy and the rollback; the non-additive boundary is proved only by
  `crates/actions/tests/development_project.rs::an_application_rollback_across_a_non_additive_migration_is_refused`.
  No live destructive-migration rollback is claimed.
- **DISCHARGED** — the tranche-11 authorisation is not claimed here; it is the programme chain's
  act. The live record now carries it: tranche 11 was authorised on 2026-11-30
  (`authorised_at` `2026-11-30T08:10:51.635984+00:00`), reviewed `continue` as review
  `01a22c66-d056-70af-80e9-68a039fa983b` under gate approval
  `01a22c66-7e93-70c2-9fb0-6e0857c1f5d9`, and the published output
  `01a27599-10a0-76c0-8ad3-d3420e38ab0e` records tranche 11 closed and tranche 12 authorised.

## Evidence

- Delivery merges: `00094194130b2e652a2c62fe1f0c11ccfa3e3fdb` (PR #658) and
  `a8c22f8e3401d66f2e2f00d579ee00d73b7775b3` (PR #672, the post-closure evidence correction).
- Schema: `migrations/0068_development_project.sql`.
- Behaviour: `crates/actions/tests/development_project.rs` (the scenarios above) and
  `crates/actions/tests/development_closure_receipt.rs`.
- Production path (#3136 P2): `crates/actions/src/development.rs` registers
  `development_projects.deploy`, `development_projects.live_verify` and
  `development_projects.rollback`; the acceptance tests
  `::a_production_deploy_and_live_verify_record_the_digest_and_migration_generation` and
  `::a_production_rollback_restores_the_prior_digest_and_observes_200` use a protocol-level
  Kubernetes API fixture and a real HTTP `/health` probe, and call neither `GitHubStub` nor
  `ops_rollback_stub`.
- Production receipt `docs/evidence/t6/production-deploy-rollback.json` (schema
  `conveyor-t6-production-receipt/v1`, `executed_at` 2026-12-21T07:46:15.304516Z):
  - deploy project `01a29775-d004-7f44-8a34-453cb6ffa2e9`: deployment `t6-drill-deploy`,
    namespace `nonagentic-ops`, image `docker.io/library/t6-drill:b`, digest
    `sha256:c86e7e5d3a619f79d62f00976dad304db18153f46ad33afd4a2e58bd0db2ccf4`,
    `migration_generation` 233; `live_verify` health 200 serving that digest at
    `http://[redacted-ip]:18082/health` (observed 2026-12-21T07:19:00.966374+00:00, exit 0).
  - rollback project `01a29778-10ab-7098-8241-dc05a31188f2`: `deployed_digest`
    `sha256:1feb267939588a2e9807cc3be413d508043361094ad2df854547f38f225e0d89` →
    `restored_digest` `sha256:f63574efc28b5ccbdf6457cee50d0aee6e42f8f7fb27c5abfb6003ae6ce1b61d`,
    `migration_generation` 233, health 200 at the restored digest
    (`http://[redacted-ip]:18083/health`, observed 2026-12-21T07:45:46.145476+00:00);
    `read_back.step` `rollback_exercise`, `ops_rollback.target`
    `nonagentic-ops/deployment/t6-drill-rollback/rollback/previous` with check
    `pod_template_restored` ok (`spec.template (annotations aside) equals the template of
    revision 1`). The receipt records the `failed_live_verify` acceptance exit 1 truthfully (the
    `bad` image answered HTTP 200; no 503 is invented).
  - Content-verified by `scripts/check-t6-dev-gate.py` and `OPSP2.1`/`OPSP2.2` in
    `scripts/ci/tests/t6_t7_t14_live_proofs.sh`.
- Historical live rollback (2026-11-27, #669):
  `docs/evidence/2026-11-27-rollback-migration-boundary.md` (the GitOps path later superseded by
  the conveyor applier above).
- Tranche 11: live snapshot `origin/design-pack-data@bf709b61bf` and
  `docs/plans/PROGRAMME-PROGRESS.md` (tranche 11 `closed`, `authorised_at`
  `2026-11-30T08:10:51.635984+00:00`); review `01a22c66-d056-70af-80e9-68a039fa983b`; published
  tranche review `01a27599-10a0-76c0-8ad3-d3420e38ab0e` (also `01a26629-d83d-7445-bb43-5b3a21c1e610`).
- `acceptance/programme/T6.toml`; `docs/evidence/rework/T6.json`;
  `docs/evidence/rework/T6/2026-12-23-reconcile/evidence.md`.

## Open items

None.

## Residual risks

- **Destructive-migration boundary live exercise owed (P4 p42: destructive-migration, not a T6 gate clause).** The destructive/non-additive migration rollback boundary has the refusal test (`crates/actions/tests/development_project.rs::an_application_rollback_across_a_non_additive_migration_is_refused`) but no live exercise recorded; the live rollback receipt `docs/evidence/t6/production-deploy-rollback.json` covers one migration boundary (`migration_generation` 233).

## Decision

Close. T6 meets its gate on the evidence above; the production deploy, live-verify and rollback
path now runs through conveyor's own deploy applier and the 2026-12-21 receipt records the live
exercise, and the tranche-11 authorisation is recorded by the programme chain. The destructive-migration boundary live exercise remains recorded as a residual risk outside the T6 gate clauses under Residual risks, not claimed as executed and not waived. Recorded 2026-12-24 under the
published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (rule decision by
`conveyor-approver`, distinct from the requester). The live project row is `closed` at version 15.
