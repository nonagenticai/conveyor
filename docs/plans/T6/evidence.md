---
document: T6/evidence
version: 2
status: published
project: T6
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-23
artifact_kind: evidence
phase: G
plateau: capability
---

# T6 — Development project: evidence

## Claim

T6 delivers the development project's governed chain: every step from lane to live verify is
recorded, a red CI run refuses the merge gate, the implementer cannot decide the gates that judge
it, a deploy without a tested rollback is refused and an exercised rollback records both digests
and the schema generation.

## Evidence

- `crates/actions/tests/development_project.rs::a_development_project_records_every_step_from_lane_to_live_verify`
- `::a_red_ci_run_refuses_the_merge_gate`
- `::the_implementer_cannot_decide_its_own_merge_gate`,
  `::a_development_project_cannot_change_the_gates_that_judge_it`
- `::a_deploy_without_a_tested_rollback_is_refused`,
  `::an_exercised_rollback_records_both_digests_and_the_schema_generation`,
  `::an_application_rollback_across_a_non_additive_migration_is_refused`
- `crates/store/tests/migrate_tolerance.rs::the_runtime_migrator_tolerates_successful_applied_versions_it_does_not_embed`
  (tolerance), `::a_known_migration_with_a_changed_checksum_is_still_refused` and
  `::a_failed_applied_version_the_binary_does_not_embed_is_still_refused` (refusal);
  `crates/domain/src/development.rs::tests::the_step_evidence_shapes_are_typed` pins the typed
  `RollbackBoundary` and the `APPLIED_VERSION_RULES` table — the one tolerance/boundary
  decision `runtime_migrator()`, the deploy gate and the rollback action all read.
- `::auto_merge_defaults_off_and_reads_the_tenant_policy_row`
- Migration `0068_development_project.sql`; merges `00094194` (PR #658) and `a8c22f8e` (PR #672).
- **Live rollback (2026-11-27, #669):** a binary embedding migrations through 0080 ran against a
  database carrying 0081 — both digests and `/health` 200 at each step, with a database-backed
  action served on the rolled-back digest; restored by a plain revert. Record:
  `docs/evidence/2026-11-27-rollback-migration-boundary.md`.
- **Production deploy/live-verify/rollback path (#3136 P2):**
  `crates/actions/src/development.rs::development_projects.deploy` rolls the container image out
  through the cluster API and reads it back; `development_projects.live_verify` probes `/health`
  and records only a 200 serving the deployed digest; `development_projects.rollback` restores
  the prior ReplicaSet through `ops.k8s_rollback` and re-probes `/health` for a 200 serving the
  restored digest. Proved by
  `crates/actions/tests/development_project.rs::a_production_deploy_and_live_verify_record_the_digest_and_migration_generation`
  and `::a_production_rollback_restores_the_prior_digest_and_observes_200`; the committed receipt
  `docs/evidence/t6/production-deploy-rollback.json` is content-verified by
  `scripts/check-t6-dev-gate.py` and the live drill commands are in `docs/evidence/t6/README.md`.
- **Reconciliation (2026-12-23, issue #3479):** the receipt is executed (`executed_at`
  2026-12-21T07:46:15.304516Z) on disposable workloads through conveyor's own actions: deploy
  project `01a29775-d004-7f44-8a34-453cb6ffa2e9` (`sha256:c86e7e5d…`, `migration_generation`
  233, `/health` 200) and rollback project `01a29778-10ab-7098-8241-dc05a31188f2`
  (`sha256:1feb2679…` → restored `sha256:f63574ef…`, health 200, `ops_rollback.target`
  `nonagentic-ops/deployment/t6-drill-rollback/rollback/previous`, `pod_template_restored` ok).
  The published 2026-12-14 open items are reconciled in
  `docs/evidence/rework/T6/2026-12-23-reconcile/evidence.md`: the applier gap and the
  tranche-11 authorisation are discharged; the destructive/non-additive migration boundary has
  the refusal test but no live exercise recorded.

## Verification

Run `cargo test -p conveyor-actions --test development_project` and
`cargo test -p conveyor-store --test migrate_tolerance` on a checked-out main; the CI equivalent
is the PR's `preflight` and `ci-public` at its head.

## Re-check (read-only)

The live run is re-read, never re-run: the destructive `kubectl rollout undo` is not repeated.
`git show 8913abee3 -- docs/evidence/2026-11-27-rollback-migration-boundary.md
docs/plans/T6/evidence.md` re-reads the recorded digests, `CONVEYOR_GIT_SHA`s and schema
generation (`81`) without touching the cluster.

## Links

- `docs/plans/inception/T6/00-project-brief.md`, `01-inception-analysis.md`,
  `02-architecture-design.md`
- Issue #80; PRs #658, #672 and #902 (the live half); issue #669 (the evidence correction);
  re-delivered by #1656 P6.

## Gap

The rollback evidence was not final at #658 and was corrected by #672 — this document cites the
corrected record. The 2026-11-27 rollback (#669) ran through the deployment repository and the
GitOps reconcile path; the production deploy/live-verify/rollback path now exists in conveyor
(`development_projects.deploy`, `.live_verify`, `.rollback`), its acceptance tests exercise it
without `GitHubStub` or `ops_rollback_stub`, and the committed receipt
`docs/evidence/t6/production-deploy-rollback.json` records the 2026-12-21 live drill through
those actions against disposable workloads (`docs/evidence/t6/README.md`). The tranche-11
authorisation is recorded by the programme chain (authorised 2026-11-30; published tranche
review `01a27599-10a0-76c0-8ad3-d3420e38ab0e`). One residual remains: the destructive/non-additive
migration rollback boundary has the refusal test
(`crates/actions/tests/development_project.rs::an_application_rollback_across_a_non_additive_migration_is_refused`)
but no live exercise; the live receipt covers one migration boundary (`migration_generation`
233).

**Owner decision, 2026-12-24 (#80).** The 2026-11-27 live rollback through the deployment
repository and the GitOps reconcile path is accepted as P3.2 evidence; the 2026-12-21 conveyor
applier drill (`docs/evidence/t6/production-deploy-rollback.json`) is the recorded applier-path
proof. The non-additive-migration live rollback remains the one recorded residual: its refusal
test is in `crates/actions/tests/development_project.rs` and no live destructive-migration
rollback is claimed.
