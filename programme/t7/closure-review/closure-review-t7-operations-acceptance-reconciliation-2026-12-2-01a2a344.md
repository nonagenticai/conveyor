---
document_id: "01a2a344-84ab-767c-b26d-999a5583661d"
version: 1
title: "Closure review — T7 Operations (acceptance reconciliation, 2026-12-23)"
project: "T7"
unit: "T7"
category: "closure-review"
published_at: "2026-12-23T14:18:40.584036+00:00"
---

# Closure review — T7 Operations (acceptance reconciliation, 2026-12-23)

## Outcome vs acceptance

The gate is SPEC_V2 §12 T7: an injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive action without the tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable.

| Gate clause | Evidence | Result |
|---|---|---|
| An injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed | Live receipt `docs/evidence/t7/live-proof.json` (`executed_at` 2026-12-21T07:31:16.290027Z): incident card `01a2977e-6125-79c9-b37e-da7666832af2` states `open` → `triaged` → `mitigated` → `resolved`; approval `01a2977e-95fa-7f6f-813d-4954a25aa967` (gate `ops.mitigate`) decided by `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`decided_by_kind` human), distinct from requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`; `ops.k8s_restart` read-back check `restarted_at_annotation` ok; postmortem asset `01a29782-7f84-7e67-a3e5-5ad4c99139c0` linked; fixture `ops-proof` deleted with read-back `deployment not found`. Tests `crates/actions/tests/ops.rs::an_incident_is_triaged_with_no_write`, `::an_approved_mitigation_sets_mitigated_at_with_a_read_back`, `::an_incident_resolves_with_a_linked_postmortem`; `crates/api/tests/ops_incident.rs::an_incident_resolves_with_a_linked_postmortem` | pass |
| A destructive action without the tenant's configured approvals is refused | `crates/actions/tests/ops_write.rs::a_destructive_call_without_approval_is_refused`, `::an_approval_for_another_target_is_refused`; `crates/actions/tests/destructive_gate.rs::every_destructive_action_refuses_without_an_approval`; `crates/actions/tests/ops.rs::the_tenant_policy_sets_the_quorum` | pass |
| Restart, scale, rollback and flag-flip are callable | `crates/actions/tests/ops.rs::the_four_write_verbs_are_callable_and_read_back`, `::an_undeclared_verb_is_refused`; `crates/actions/tests/ops_host.rs::the_restart_reads_back` | pass |

The open item of the published closure review `01a275aa-ecc2-73d5-a9ec-9bda813bfe38`
(2026-12-14) — "the cluster live proof is deploy-bound ... `the_live_read_returns_the_pod_list`
is skipped by its own harness env gate. Neither is claimed as executed." — is reconciled
against the evidence delivered by the closed issue #3136 as **PARTIAL**:

- **DISCHARGED (cluster live proof)** — the injected pod-failure live proof is now executed and
  recorded on the live cluster: `docs/evidence/t7/live-proof.json` (2026-12-21) records the
  incident lifecycle, the distinct human approval, the approved `ops.k8s_restart` mitigation with
  its live read-back, the linked postmortem and the fixture cleanup, content-verified by
  `scripts/check-t7-ops-gate.py` and `OPSP3.1`.
- **RESIDUAL (pod-list read)** — `the_live_read_returns_the_pod_list`
  (`crates/actions/tests/ops_read.rs:204`) remains `#[ignore]` behind its live-cluster env gate
  (`OPS_API_URL`, `OPS_TOKEN`, `OPS_CA_PATH`), and no live `ops.k8s_pods` receipt is recorded.
  It is not claimed as executed.

## Evidence

- `docs/evidence/t7/live-proof.json` (schema `conveyor-t7-live-proof/v1`,
  `executed_at` 2026-12-21T07:31:16.290027Z):
  - incident `01a2977e-6125-79c9-b37e-da7666832af2` on service `ops-proof`, detected
    2026-12-21T07:26:10.872550+00:00, triaged 07:26:20.976147+00:00, mitigated
    07:30:31.803405+00:00, resolved 07:30:46.728585+00:00;
  - triage runbook `01a1f7f4-73c9-7048-b522-a456390a7434`;
  - approval `01a2977e-95fa-7f6f-813d-4954a25aa967`, gate `ops.mitigate`, requester
    `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (`FR Test`), decided_by
    `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`, `decided_by_kind` `human`),
    decided 2026-12-21T07:26:31.241363Z;
  - mitigation `ops.k8s_restart`, target `nonagentic-ops/deployment/ops-proof/restart`,
    read-back `PATCH /apis/apps/v1/namespaces/nonagentic-ops/deployments/ops-proof` with
    `kubectl.kubernetes.io/restartedAt` = `2026-12-21T07:30:31.142494+00:00`, check
    `restarted_at_annotation` ok, `dry_run` false;
  - postmortem asset `01a29782-7f84-7e67-a3e5-5ad4c99139c0` linked;
  - cleanup namespace `nonagentic-ops`, deployment `ops-proof`, `deleted` true, read-back
    `deployment not found (kubectl -n nonagentic-ops get deployment ops-proof -> NotFound)`.
- `scripts/check-t7-ops-gate.py` content-verifies the receipt and the manifest gate
  (`acceptance/programme/T7.toml`); `OPSP3.1` and `OPSP3.2` in
  `scripts/ci/tests/t6_t7_t14_live_proofs.sh`.
- Operations names §10.4 (OPSP3.2): `ops.metrics` (`crates/actions/src/ops/metrics.rs`) and
  `ops.k8s_pods`, `ops.k8s_deployments`, `ops.k8s_events`, `ops.k8s_logs`, `ops.k8s_flux_status`,
  `ops.git_ci_status`, `ops.k8s_restart`, `ops.k8s_scale`, `ops.k8s_rollback`,
  `ops.k8s_flag_flip`; test
  `crates/actions/tests/ops_metrics_action.rs::ops_metrics_returns_concrete_metrics_and_family_names_match_spec`.
- `docs/evidence/t7/README.md`; `acceptance/programme/T7.toml`; `docs/evidence/rework/T7.json`;
  `docs/evidence/rework/T7/2026-12-23-reconcile/evidence.md`.
- Published closure review `01a275aa-ecc2-73d5-a9ec-9bda813bfe38` and published acceptance
  evidence `01a20ae2-55d5-75f3-b7ed-49e043ac52b8`.

## Open items

None.

## Residual risks

- **P4 runtime pod-list read owed (outside the T7 gate clauses).** The live pod-list read `the_live_read_returns_the_pod_list` (`crates/actions/tests/ops_read.rs:204`) remains `#[ignore]` behind its live-cluster env gate (`OPS_API_URL`, `OPS_TOKEN`, `OPS_CA_PATH`), and no live `ops.k8s_pods` receipt is recorded; it is not claimed as executed.

## Decision

Close. T7 meets its gate on the executable evidence and the injected pod-failure live proof
executed on the live cluster on 2026-12-21; the deploy-bound open item is discharged; the
skipped pod-list read is recorded as a residual risk outside the T7 gate clauses (the P4 runtime
proof remains owed and is not claimed as executed or waived). Recorded 2026-12-23 under the
published standing delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (rule decision by `conveyor-approver`, distinct from the
requester). The live project row is `active` at version 16 (the 2026-12-16 provenance reopen);
this review records the acceptance verdict only and does not write the live row.
