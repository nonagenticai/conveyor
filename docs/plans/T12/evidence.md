---
document: T12/evidence
version: 2
status: published
project: T12
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-11-25
artifact_kind: evidence
phase: G
plateau: capability
---

# T12 — One organisation loop: evidence

## Claim

T12's loop is constructed and proven in the server harness: request → PM → delivery jobs → coach
interruption → kata → development project → deploy/live verify → operations incident → lesson, with
every transition audited and the loop within budget, and one benefit baselined before its
transition and read by the acceptance harness. The project's **acceptance is open on two measured
residuals** after the 2026-12-23 re-measure (issue #3479) of the closed-carrier evidence: the
production rollback exercise through the deployment repository and GitOps remains GATED, and no
T12/BCM acceptance verdict on the live benefit delta is recorded. T12 was reopened `active` on
2026-12-20 (issue #3132) and stays `active`; it is not claimed met. The four 2026-12-20 open items
and the two-item re-measure are recorded under **Acceptance decision (2026-12-20)** and
**Acceptance decision (2026-12-23)** below.

## Evidence

- `apps/server/tests/organisation_loop.rs` (12 scenarios), including `request_to_pm`,
  `development_project_deploy_and_live_verify`, `deploy_failure_to_incident`,
  `incident_to_promoted_lesson`, `every_loop_transition_audited`, `loop_within_budget` and
  `architecture_and_benefits_acceptance`.
- PR #670, merge `64f3d6ec370da089cefa46b4d8b6b80092ac98ad` (head `e65552f0`).
- The deployed P6 service answered `GET /health` 200 at digest `sha256:84c75723…`, tag
  `sha-64f3d6e`, 2026-11-24T21:00:07Z.

## Verification

`cargo test -p conveyor-server --test organisation_loop` on a checked-out main; the deployment
probe is `curl -fsS https://<deployed-host>/health` at the tag above (recorded in the unit's
evidence, not repeated here).

## T20 re-run — the loop's benefits name their accountable seat

T20's organisation chart is in place (positions, the two chains, RACI and the change-chain
escalation), so the acceptance re-ran with it. `architecture_and_benefits_acceptance` now
provisions the programme's RACI `A`, re-reads the loop's benefit through
`benefits.accountable_seat` and asserts the named seat (`via: raci`); with no RACI `A` the
programme change chain's lowest `approve` holder answers (`via: chain`); a benefit with no seat
in its chain is refused `409 no_authority_in_chain`. `architecture_and_benefits_acceptance_one_human`
narrows the tenant to one human member and proves the same seat resolves without the refusal.

| Benefit | Accountable seat | Resolution |
|---|---|---|
| `B-LOOP` — the loop's operational improvement | the programme's accountable seat, held by `dev:alice` | `raci` — the programme's `A` |
| `B-LOOP-SOLE` — the one-human tenant's benefit | the sole human's change-chain seat | `chain`, depth 0 — the seat itself holds `approve` |

The live half was **not exercised at this re-run** (owner ruling 2026-11-24): this re-run is the
harness acceptance, claims no live benefit delta and does not close T12 or issue #88. The live
half was exercised later (issue #1471, PR #1638); its readings are recorded under **Correction**
below.

## Correction (2026-12-11) — the live benefit readings

The B-LOOP baseline is **withdrawn as evidence**. The live benefit row
`01a24254-95b3-7965-a84b-7db46e35d455` carries a 10.0 h baseline (measurement
`01a24254-aa61-79ae-83fe-5e9671069ca9`) whose cited source is this document. No committed
version of this document carries that reading: every blob of `docs/plans/T12/evidence.md` was
checked and none contains a 10.0 h B-LOOP baseline. The baseline therefore has no supporting
source and is not evidence. This document does not edit the live benefit row, the transition or
any verdict; correcting them is the T12/BCM owners' act.

The post reading is measured, not inferred. The transition
`01a249be-4bfd-74b8-8bc5-4aaa434d58d6` carries the 34.51 h post measurement
`01a249be-43e0-7fd6-b9b7-e87836dadb71` (detected 2026-12-04T18:33:40Z, resolved
2026-12-06T05:04:30Z) on incident `01a24255-5f16-77b0-babe-502652edd438`. The 15 h target is
missed; the live benefit row remains `draft` (read 2026-12-11). Because the baseline half is
unsupported, the 10.0 → 34.51 h delta is not claimed as evidence; the measured post is recorded
on its own.

Two live deltas are sound and are recorded here:

| Benefit | Delta | Post measurement and source |
|---|---|---|
| `B8` `01a21af9-cfcd-73ab-8eff-39cab33f7525` | 0.0 → 59.0 against target 52 | `01a23f7d-9cb6-7cc8-83c5-d039e092f6ac`, run `47209893212`, commit `54f68ade537e5cd3fc63015c4e54ef6b94cfc706`, measured 2026-12-03T21:59:39Z |
| `B7` `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` | 0.0 → 1.0 | `01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2`, meeting `01a24269-efc6-7a65-b3f4-99f093d53f90`, measured 2026-12-04T18:57:30Z |

The verdicts are not changed here: `acceptance/programme/T12.toml` and the P4 runtime receipt
(`docs/evidence/receipts/2094/P4-runtime-rollback.md`) still record no live delta; the T12/BCM
owners update them with this evidence.

## Acceptance decision (2026-12-20, issue #3132)

Recorded as a rule decision under the published standing delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (`conveyor-approver`, distinct from the requester); evidence
pack `docs/evidence/rework/T12/2026-12-20-closure/`. Each of the four recorded open items was
measured on the recorded evidence:

| Recorded open item | Measured outcome | Evidence | State |
|---|---|---|---|
| P7's live half was not exercised (owner ruling 2026-11-24) | Exercised on 2026-12-04 → 2026-12-06: failed deploy, incident `01a24255-5f16-77b0-babe-502652edd438`, triage, promoted lesson `01a24258-585e-7c3b-b932-a191e31117df`, mitigation, postmortem `01a249bd-34a6-7f6f-aaa6-3ea2aab6ec46`, resolution | `docs/evidence/t12-live-953ee444.md` (issue #1471, PR #1638) | discharged |
| The rollback exercise was not run | T12.P2.1 records two rollback exercises (revision 609 `953ee444…` → predecessor `39527fcb…` (revision 608) at 18:37:23Z, `/health` 200 at 18:37:44Z; `2e576b8a…` → `42c1ee91…` on 2026-12-06, `/health` 200 at 05:04:15Z, forward 05:05:22Z) but the receipt omits the command run, and the production rollback through the deployment repository and GitOps remains GATED | `docs/evidence/t12-live-953ee444.md` T12.P2.1; `docs/evidence/receipts/2094/P4-runtime-rollback.md` | open — carried by #3136 |
| The budget refusal observed is the inference router's rather than a conveyor-side spend gate | Conveyor-side `tools.call` → `429 tool_budget_exceeded` on `speech.synthesize` before any destination call (run `01a249cc-06f0-7cad-902d-d23ace90d522`, binding `01a249cc-1e1a-7a23-a066-ff10a2c2e6fe`; `tools.usage` 0 calls); binding decided by ADR 0032 (tenant-default with programme and job overrides, 2026-12-10) | `docs/evidence/t12-live-953ee444.md` T12.P3.2; `docs/decisions/0032-budget-binding.md` | discharged |
| No live benefit delta is claimed | B-LOOP `01a24254-95b3-7965-a84b-7db46e35d455` baseline (10.0 h, measurement `01a24254-aa61-79ae-83fe-5e9671069ca9`) withdrawn as unsupported; post 34.51 h (measurement `01a249be-43e0-7fd6-b9b7-e87836dadb71`) against the 15 h target (missed; benefit row `draft`); accountable seat `01a24266-9cad-7336-ab8f-e3d0cd70febc`. B8 (0 → 59, target 52) and B7 (0 → 1) measured deltas are sound, but the T12/BCM owners' acceptance verdict on the benefit clause is not recorded | **Correction (2026-12-11)** above; live snapshot `msp.json` | open — carried by #3134 |

**Decision: reopen T12.** Two of the four items remain open and are carried by the open issues
#3136 (rollback receipt command and production rollback exercise) and #3134 (benefit-clause
verdict). The live project row is `active` (version 18, `meta.reopen_decision_ref
01a2757d-d272-74c5-ba5e-0c063c799f5b`); the published closure review
`01a2936f-6c0c-75c1-938f-500d92eed3ac` records the same decision and the same two open items.
Both carrier issues #3136 and #3134 closed on 2026-12-21 when PR #3266 merged; their delivered
evidence is re-measured under **Acceptance decision (2026-12-23)** below.

## Acceptance decision (2026-12-23, re-measure for issue #3479)

Recorded as a rule decision under the published standing delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (`conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`,
distinct from the requester); evidence pack
`docs/evidence/rework/T12/2026-12-23-acceptance/`. The two items the 2026-12-20 decision recorded
open, now that their carriers closed, were re-measured on the merged delivery evidence:

| Open item (2026-12-20) | Measured outcome | Evidence | State |
|---|---|---|---|
| The rollback exercise receipt does not record the command run and the production rollback through the deployment repository and GitOps remains GATED | Discharged half: `docs/evidence/t6/production-deploy-rollback.json` (executed 2026-12-21T07:46:15Z) records the executed `rollback_exercise` step read back from `development_projects.get`: deployment `t6-drill-rollback` (`nonagentic-ops`), `deployed_digest` `sha256:1feb267939588a2e9807cc3be413d508043361094ad2df854547f38f225e0d89` → `restored_digest` `sha256:f63574efc28b5ccbdf6457cee50d0aee6e42f8f7fb27c5abfb6003ae6ce1b61d`, `migration_generation` 233, `health_status` 200 with `health_observed` serving the restored digest at 2026-12-21T07:45:46Z on `http://127.0.0.1:18083/health`, `read_back.ops_rollback` target `nonagentic-ops/deployment/t6-drill-rollback/rollback/previous` with check `pod_template_restored` ok, and the failed live-verify command `bash scripts/ci/tests/t6_t7_t14_live_proofs.sh OPSP2.2` (exit 1); `development_projects.rollback` drives `ops.k8s_rollback` and re-probes `/health` (`crates/actions/src/development.rs`), proved by `crates/actions/tests/development_project.rs::a_production_deploy_and_live_verify_record_the_digest_and_migration_generation` and `::a_production_rollback_restores_the_prior_digest_and_observes_200` without `GitHubStub`/`ops_rollback_stub` (`docs/evidence/t6/README.md`, `docs/plans/T6/closure-review.md`). Residual: the drill ran on the disposable `t6-drill` workload through conveyor's applier; the production rollback exercise through the deployment repository and GitOps is not exercised and `docs/evidence/receipts/2094/P4-runtime-rollback.md` (`p42: applier`) remains GATED | `docs/evidence/t6/production-deploy-rollback.json`; `docs/evidence/t6/README.md`; `docs/plans/T6/closure-review.md`; `docs/evidence/receipts/2094/P4-runtime-rollback.md` | PARTIALLY discharged — residual open |
| The T12 benefit clause: the B-LOOP baseline is withdrawn (post 34.51 h against the 15 h target, benefit row draft) and the T12/BCM owners' acceptance verdict on the live benefit delta is not recorded | Discharged half: the 2026-12-21 T10 live window (`docs/plans/T10/evidence.md` § Live window execution — 2026-12-21, P2.2/P2.4) records B-LOOP `01a24254-95b3-7965-a84b-7db46e35d455` as `realized` (version 4, updated 2026-12-21T07:54:05Z), register row `01a29795-a76a-7584-b1b9-afb82570befa`, `benefit_profile` gate `01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c` approved 2026-12-21T07:52:11Z by the human `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, via web, note "BCM/SRO approval of benefit profile B-LOOP"), readings baseline 10.0 h (measurement `01a24254-aa61-79ae-83fe-5e9671069ca9`) and post 34.51 h (measurement `01a249be-43e0-7fd6-b9b7-e87836dadb71`, transition `01a249be-4bfd-74b8-8bc5-4aaa434d58d6`), target 15.0 h (`docs/evidence/t10/live/benefits-list.json`, `approvals.json`, `msp.json`); B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` and B7 `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` also carry approved `benefit_profile` gates (`01a29797-6661-74f1-badc-3b0f061fb831`, `01a29797-42f6-7339-99bc-7233ef3dc8fd`). Residual: the approval is of the benefit profile, not an acceptance verdict on the live delta; the Correction (2026-12-11) still withdraws the 10.0 h baseline as unsupported, the live row still cites `docs/plans/T12/evidence.md` as its baseline source (which does not carry that reading), the post 34.51 h misses the 15 h target, and no T12/BCM acceptance verdict on the live benefit delta is recorded | **Correction (2026-12-11)** above; `docs/evidence/t10/live/benefits-list.json`, `approvals.json`, `msp.json`; `docs/plans/T10/evidence.md` § Live window execution | PARTIALLY discharged — residual open |

**Decision: acceptance remains open; T12 stays `active`.** The 2026-12-20 discharge of P7's live
half, the conveyor-side `429 tool_budget_exceeded` spend gate and the ADR 0032 budget binding
stands. The superseding closure review is
`docs/evidence/rework/T12/2026-12-23-acceptance/closure-review.md` (live-act pack in the same
directory; the 2026-12-20 review `01a2936f-6c0c-75c1-938f-500d92eed3ac` is superseded by it once published; publication is currently held pending the snapshot-pin/ledger sequence (issue #3479)).

## Links

- `docs/plans/inception/T12/00-project-brief.md`, `01-inception-analysis.md`,
  `02-architecture-design.md`
- `docs/evidence/t12-live-953ee444.md` — the live run's receipt (issue #1471, PR #1638).
- `docs/evidence/rework/T12/2026-12-20-closure/` — the 2026-12-20 acceptance decision's acts,
  read-backs and evidence.
- `docs/evidence/rework/T12/2026-12-23-acceptance/` — the 2026-12-23 acceptance re-measure's
  evidence, superseding closure review, live-act pack and conditional close plan.
- `docs/evidence/t6/production-deploy-rollback.json`, `docs/evidence/t6/README.md` — the
  2026-12-21 production deploy/live-verify/rollback drill receipt and commands.
- `docs/evidence/t10/live/benefits-list.json`, `approvals.json`, `msp.json` — the 2026-12-21
  T10 live window read-backs (B-LOOP realized, `benefit_profile` gate approved).
- Issue #88 (open); PR #670; `docs/evidence/v2-coverage.md`.

## Gap

The acceptance is open on two measured residuals and this document does not claim it:

- the production rollback exercise through the deployment repository and GitOps remains GATED (docs/evidence/receipts/2094/P4-runtime-rollback.md, p42: applier); the delivered rollback receipt docs/evidence/t6/production-deploy-rollback.json exercises the disposable t6-drill workload through development_projects.rollback/ops.k8s_rollback and records the failed live-verify command and the rollback_exercise read-back, not the deployment-repository/GitOps route
- No T12/BCM acceptance verdict on the live benefit delta is recorded: B-LOOP is realized under the approved benefit_profile gate 01a29796-1bad-7f9a-8ee9-d6c1f65a4e1c with baseline 10.0 h and post 34.51 h against the 15 h target, but the live row still carries the withdrawn 10.0 h baseline (sourced to docs/plans/T12/evidence.md, which does not contain it) and the delta is not claimed

The P7 live half, the conveyor-side spend gate with the ADR 0032 budget binding, the T10 live
window benefit readings and the 2026-12-21 rollback drill are recorded above; neither residual is
waived. Both 2026-12-20 carrier issues (#3136, #3134) closed on 2026-12-21 and are not open
carriers.
