# Closure review — T12 One organisation loop (acceptance re-measure, 2026-12-23)

## Outcome vs acceptance

The gate is SPEC_V2 §12 T12: one tenant runs request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson, all audited, within budget; one benefit is baselined before its transition and measured after it, with the delta attributable to the operational area.

The 2026-12-20 acceptance decision (issue #3132) reopened T12 on two recorded open items carried by issues #3136 and #3134. Both carriers closed on 2026-12-21 when #3266 merged. This re-measure (issue #3479) takes each item on the merged delivery evidence:

- The rollback exercise — PARTIALLY discharged. `docs/evidence/t6/production-deploy-rollback.json` (executed 2026-12-21T07:46:15Z) records the exercised rollback step read back from `development_projects.get`: deployment `t6-drill-rollback` (`nonagentic-ops`), `rollback.deployed_digest` `sha256:1feb267939588a2e9807cc3be413d508043361094ad2df854547f38f225e0d89` → `restored_digest` `sha256:f63574efc28b5ccbdf6457cee50d0aee6e42f8f7fb27c5abfb6003ae6ce1b61d`, `migration_generation` 233, `health_status` 200 with `health_observed` serving the restored digest at 2026-12-21T07:45:46Z on `http://127.0.0.1:18083/health`, `read_back.step` `rollback_exercise`, and `read_back.ops_rollback` target `nonagentic-ops/deployment/t6-drill-rollback/rollback/previous` with check `pod_template_restored` ok; the failed live-verify command `bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP2.2` (exit 1) is recorded. The action is `development_projects.rollback` driving `ops.k8s_rollback` (`crates/actions/src/development.rs`), proved by `crates/actions/tests/development_project.rs::a_production_rollback_restores_the_prior_digest_and_observes_200` without `GitHubStub` or `ops_rollback_stub`. The exercise ran on the disposable `t6-drill` workload through conveyor's applier; the production rollback through the deployment repository and GitOps is not exercised and remains GATED at `docs/evidence/receipts/2094/P4-runtime-rollback.md` (`p42: applier`).
- The live benefit clause — PARTIALLY discharged. The 2026-12-21 T10 live window (`docs/plans/T10/evidence.md` § Live window execution — 2026-12-21) records B-LOOP (`01a24254-95b3-7965-a84b-7db46e35d455`) as `realized`, version 4, with an approved `benefit_profile` gate `01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c` decided 2026-12-21T07:52:11Z by the human `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, note "BCM/SRO approval of benefit profile B-LOOP"), linked to register row `01a29795-a76a-7584-b1b9-afb82570befa`; its readings are baseline 10.0 h (measurement `01a24254-aa61-79ae-83fe-5e9671069ca9`) and post 34.51 h (measurement `01a249be-43e0-7fd6-b9b7-e87836dadb71`, transition `01a249be-4bfd-74b8-8bc5-4aaa434d58d6`), missing the 15 h target (`docs/evidence/t10/live/benefits-list.json`, `approvals.json`, `msp.json`). The `benefit_profile` approval approves the profile, not the live delta: the T12 record (`docs/plans/T12/evidence.md` Correction 2026-12-11) still withdraws the 10.0 h baseline as unsupported (no committed version of that document carries it), the live profile and transition still cite it as the baseline source, and no T12/BCM acceptance verdict on the live benefit delta is recorded.

The 2026-12-20 discharge of P7's live half, the conveyor-side `429 tool_budget_exceeded` spend gate and the ADR 0032 budget binding stands. The acceptance remains open on the two measured residuals above; T12 stays `active`.

## Evidence

- docs/evidence/t6/production-deploy-rollback.json — the 2026-12-21 production deploy/live-verify/rollback drill receipt (both digests, migration_generation 233, health 200 at the restored digest, ops_rollback checks, rollback_exercise read-back).
- docs/evidence/t6/README.md; docs/plans/T6/closure-review.md — the delivered actions and acceptance tests; the drill's disposable `t6-drill` target.
- docs/evidence/receipts/2094/P4-runtime-rollback.md — `p42: applier` remains GATED: the production rollback must run through the deployment repository and GitOps, not conveyor's applier.
- docs/plans/T10/evidence.md § Live window execution — 2026-12-21 (P2.2/P2.4); docs/evidence/t10/live/benefits-list.json; docs/evidence/t10/live/approvals.json; docs/evidence/t10/live/msp.json — B-LOOP realized, benefit_profile gate approved, baseline and post readings.
- crates/actions/src/development.rs; crates/actions/tests/development_project.rs::a_production_deploy_and_live_verify_record_the_digest_and_migration_generation, ::a_production_rollback_restores_the_prior_digest_and_observes_200.
- docs/plans/T12/evidence.md — Correction (2026-12-11) and Acceptance decision (2026-12-23); docs/evidence/rework/T12/2026-12-23-acceptance/evidence.md.
- acceptance/programme/T12.toml; docs/evidence/rework/T12.json; docs/evidence/claims.json (regenerated from the refreshed snapshot).

## Open items

- the production rollback exercise through the deployment repository and GitOps remains GATED (docs/evidence/receipts/2094/P4-runtime-rollback.md, p42: applier); the delivered rollback receipt docs/evidence/t6/production-deploy-rollback.json exercises the disposable t6-drill workload through development_projects.rollback/ops.k8s_rollback and records the failed live-verify command and the rollback_exercise read-back, not the deployment-repository/GitOps route
- No T12/BCM acceptance verdict on the live benefit delta is recorded: B-LOOP is realized under the approved benefit_profile gate 01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c with baseline 10.0 h and post 34.51 h against the 15 h target, but the live row still carries the withdrawn 10.0 h baseline (sourced to docs/plans/T12/evidence.md, which does not contain it) and the delta is not claimed

## Decision

Acceptance remains open on the two measured residuals above; T12 stays `active`.

Prepared 2026-12-23 under the published standing delegation 01a2757d-d272-74c5-ba5e-0c063c799f5b (approver 01a1e8a7-8b23-76a9-9114-aafb95f7a545, distinct from the requester georgiedekker 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e; issue #3479). The live project row is `active`; acceptance/programme/T12.toml, docs/plans/T12/evidence.md and docs/evidence/rework/T12/2026-12-23-acceptance/evidence.md record the same decision; the 2026-12-20 closure review 01a2936f-6c0c-75c1-938f-500d92eed3ac is superseded by this review once published; publication is held pending the snapshot-pin/ledger sequence (see issue #3479).
