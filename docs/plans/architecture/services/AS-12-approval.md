---
document: architecture/services/AS-12-approval
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T0
---

# AS-12 — Approval

Layer: application · Capability: **C-04** Work-package completion · Business service: **BS-04** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `approvals.request`, `approvals.decide`, `approvals.list`, `approvals.escalate` | the approval gate lifecycle: request, decide, list and escalate |
| `approval_policies.get`, `approval_policies.list`, `approval_policies.set` | the tenant's per-action approval and self-approval policy |

## User story

As an **accountable approver**, I want **a gate that names its action and computed target, refuses
a self-decision and demands evidence for destructive actions, with the policy stored as tenant
data**, so that **no destructive call proceeds without a distinct, evidenced decision**.

## Gherkin acceptance

```gherkin
Feature: Approval
  # source: capability-model.md §5 (AS-12); action family approvals.*, approval_policies.*

  @verify=svc-12.1
  Scenario: a standalone gate authorises exactly the call it names
    Given a destructive action and its input for a tenant
    When approvals.request is invoked with kind action and the action name
    Then the gate's target is computed by the action, not typed by the caller
    And the call is refused with approval_not_approved while the gate is pending
    And once distinct principals approve it the same call naming the gate passes

  @verify=svc-12.2
  Scenario: the requester cannot decide the gate that judges their own request
    Given a gate requested by one principal
    When that requester invokes approvals.decide with approve
    Then the call is refused with a 409 conflict naming the requester rule
    And a second principal in the same tenant decides it and the gate approves

  @verify=svc-12.3
  Scenario: a destructive gate refuses an evidence-less request unless a waiver is recorded
    Given a destructive action with a registered approval policy
    When approvals.request is invoked with no evidence and no waiver
    Then the call is refused with a 422 gate_evidence_missing and no approval row is written
    And a non-empty evidence_waiver_reason opens the gate and is stored as meta.evidence_waiver

  @verify=svc-12.4
  Scenario: approval policy is tenant data with a strict default and no stored self-approval allowance
    Given a tenant that has set no approval policy for a destructive action
    When ops.k8s_scale is invoked without an approved gate
    Then the call is refused with a 403 approval_required
    And approval_policies.set refuses self_approval allowed with a 422 invalid_value
    And approval_policies.list returns only the calling tenant's rows
```

## Verification

| @verify | Verify |
|---|---|
| `svc-12.1` | `cargo test -p conveyor-actions --test integration approval_standalone` |
| `svc-12.2` | `cargo test -p conveyor-actions --test integration approval_standalone` |
| `svc-12.3` | `cargo test -p conveyor-actions --test integration approval_evidence` |
| `svc-12.4` | `cargo test -p conveyor-actions --test integration approval_policies` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | approval and approval-policy rows are owned here; each gated action is composed at the invoke boundary with the gate id and its computed target, not a second decision store |
| **Negotiable** | the outcome (a distinct, evidence-gated decision per destructive action) is fixed; policy rows and per-action defaults settle at delivery |
| **Valuable** | realises C-04's approval half; AS-08, AS-10, AS-14 and AS-29 gates resolve through it |
| **Estimable** | the two families (7 actions) are in `actions.json`; `approval_standalone`, `approval_evidence`, `approval_policies` and `approval_race` tests already exist |
| **Small** | one service, one issue, one PR |
| **Testable** | four scenarios with existing integration test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-12.1` | target computed by the action; pending gate refused `approval_not_approved`; two distinct decisions approve the gate and the call passes | `cargo test -p conveyor-actions --test integration approval_standalone` |
| `svc-12.2` | 409 `conflict` naming the requester rule; second principal decides and the gate approves | `cargo test -p conveyor-actions --test integration approval_standalone` |
| `svc-12.3` | 422 `gate_evidence_missing`, zero approval rows, one `gate_refusal` row; waiver stored in `meta.evidence_waiver` | `cargo test -p conveyor-actions --test integration approval_evidence` |
| `svc-12.4` | 403 `approval_required` by default; 422 `invalid_value` on `self_approval`; another tenant's policies invisible | `cargo test -p conveyor-actions --test integration approval_policies` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-4** (fail closed) and
**INV-SVC-7** (the executor never approves its own work).
