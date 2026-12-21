---
document: T6/evidence
version: 1
status: published
project: T6
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-11-25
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
(`development_projects.deploy`, `.live_verify`, `.rollback`) and its acceptance tests exercise it
without `GitHubStub` or `ops_rollback_stub`. The committed receipt
`docs/evidence/t6/production-deploy-rollback.json` is filled by the serialised live-window drill
against a disposable workload (commands in `docs/evidence/t6/README.md`). The tranche-11
authorisation is not claimed.
