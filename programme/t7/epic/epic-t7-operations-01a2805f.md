---
document_id: "01a2805f-a146-77dc-bc5f-7a481525ce2f"
version: 1
title: "Epic — T7 Operations"
project: "T7"
unit: "T7"
category: "epic"
published_at: "2026-12-16T19:41:37.355660+00:00"
---

# Epic — T7 Operations

## Epic

An injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive action without the tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable.

The project row `01a1d039-0d34-7f89-a0be-f3de3c9f540e` is `active` at version 16 (tranche 5, phase G). SPEC_V2 slice T7 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T7.toml` and its executable capability check `T7-ops-gate` (`scripts/check-t7-ops-gate.py --self-test`): the named tests and ops actions exercise the declared gate clause by clause: an injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive action without the tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| an injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed | proved by the named executable tests, bound by `T7-ops-gate` | `crates/actions/tests/ops.rs::an_incident_is_triaged_with_no_write`, `crates/actions/tests/ops.rs::an_approved_mitigation_sets_mitigated_at_with_a_read_back`, `crates/actions/tests/ops.rs::an_incident_resolves_with_a_linked_postmortem`, `crates/api/tests/ops_incident.rs::an_incident_resolves_with_a_linked_postmortem` |
| a destructive action without the tenant's configured approvals is refused | proved by the named executable tests, bound by `T7-ops-gate` | `crates/actions/tests/ops_write.rs::a_destructive_call_without_approval_is_refused`, `crates/actions/tests/destructive_gate.rs::every_destructive_action_refuses_without_an_approval`, `crates/actions/tests/ops_write.rs::an_approval_for_another_target_is_refused`, `crates/actions/tests/ops.rs::the_tenant_policy_sets_the_quorum` |
| restart, scale, rollback and flag-flip are callable | proved by the named executable tests, bound by `T7-ops-gate` | `crates/actions/tests/ops.rs::the_four_write_verbs_are_callable_and_read_back`, `crates/actions/tests/ops.rs::an_undeclared_verb_is_refused`, `crates/actions/tests/ops_host.rs::the_restart_reads_back` |
| `T7-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-t7-ops-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t7.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T7.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23ac3-799a-75d9-908d-20a02759e99d` (version 2, status `live`).

- Phase-G compliance review `01a27ff7-cf06-7977-a57b-f2817604d413` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 36 outputs for `T7` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T7.json` and `docs/evidence/rework/T7/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 50 |
| Time criticality | 43 |
| Risk reduction / opportunity enablement | 43 |
| Job size | 13 |
| **WSJF** | **(50 + 43 + 43) / 13 = 10.5** |

The inputs are 6 accepted WBS deliverable(s): `01a22214-5780-780f-9424-3dd00c0aaf79` — Incidents are opened and triaged on the board from the operations queue; `01a22214-5783-7d9a-858d-df7627e81f50` — Runbooks and postmortems are governed documents linked to the incident; `01a22214-5786-7e64-8923-b8ac9eb99008` — The four write verbs are callable and read back; an undeclared verb is refused; `01a22214-578a-7060-be05-258dc32b6f18` — A destructive call without the tenant's configured approvals is refused; `01a22214-578d-7a38-85bb-af59ed8216aa` — An approved mitigation sets mitigated_at with a read-back; `01a22214-5790-7b32-9da0-513a3cbf2af3` — Hosts are registered before use and a systemic finding opens exactly one kata.


## Dependencies

- needs `T2` Decision ladder
- needs `T4` Kanban coach
- needs `T13` Tool platform
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T7.toml`, `scripts/check-t7-ops-gate.py`, `scripts/ci/tests/test_audit_t7.py`, evidence `docs/evidence/rework/T7.json`.

- Issues: #78, #170, #171, #172.

- Review and contract: review `01a27ff7-cf06-7977-a57b-f2817604d413`, contract `01a23ac3-799a-75d9-908d-20a02759e99d`.
