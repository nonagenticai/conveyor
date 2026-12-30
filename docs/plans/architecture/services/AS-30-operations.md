---
document: architecture/services/AS-30-operations
version: 2
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T7
---

# AS-30 — Operations

Layer: application · Capability: **C-09** Software delivery · Business service: **BS-09** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `ops.incident`, `ops.triage`, `ops.mitigate`, `ops.postmortem`, `ops.resolve` | the incident lifecycle from triage through governed mitigation to one linked postmortem and resolution |
| `ops.k8s_pods`, `ops.k8s_deployments`, `ops.k8s_events`, `ops.k8s_logs`, `ops.k8s_flux_status`, `ops.git_ci_status` | cluster and CI status reads |
| `ops.stack`, `ops.metrics`, `ops.dependency_health` | the dependency health, metrics and stack reads |
| `ops.k8s_restart`, `ops.k8s_scale`, `ops.k8s_rollback`, `ops.k8s_flag_flip` | the four gated destructive cluster writes |
| `ops.host_status`, `ops.host_metrics`, `ops.host_logs`, `ops.host_restart_unit` | registered-host status, metrics, logs and the gated unit restart |

## Architecture contract

The contract T7 is built and reviewed against. Two tests in `crates/actions/tests/ops.rs` hold it to
the running engine: `the_running_registry_matches_the_operations_contract` and
`the_incident_lifecycle_writes_only_the_contract_tables`.

**Boundary.** T7 owns the `ops.*` family, the incident lifecycle on the incident card's `meta`, and
the clients `crates/ops` (cluster API, GitHub) and `crates/host` (registered-host agent). It does
not own tool bindings (T13), the approval engine (AS-12) or the kata lifecycle (AS-23).

**Registered effects.** Every destructive action goes through the engine's approval gate.

| Effect | Actions |
|---|---|
| read | `ops.dependency_health`, `ops.git_ci_status`, `ops.host_logs`, `ops.host_metrics`, `ops.host_status`, `ops.k8s_deployments`, `ops.k8s_events`, `ops.k8s_flux_status`, `ops.k8s_logs`, `ops.k8s_pods`, `ops.metrics`, `ops.stack` |
| write | `ops.incident`, `ops.postmortem`, `ops.resolve`, `ops.triage` |
| destructive | `ops.host_restart_unit`, `ops.k8s_flag_flip`, `ops.k8s_restart`, `ops.k8s_rollback`, `ops.k8s_scale`, `ops.mitigate` |

**Data.** T7 adds no second store. These are the family's own tables, beside the engine's ledger
and outbox (`action_invocation`, `audit_event`, `event`).

| Table | Use |
|---|---|
| `card` | the incident and its lifecycle timestamps (`meta`) |
| `governed_asset` | the one linked postmortem |
| `revision` | the postmortem's first revision, written with it |
| `approval` | the gate a destructive action names |
| `procedure` | the published runbook a triage cites |
| `host_registry` | the only source of a host destination |
| `dependency_registry` | the endpoints `ops.stack` and `ops.dependency_health` probe |
| `repository` | the tenant's CI repository binding |

**One service = one database = one database user (CON-07).** Operations runs inside the engine's
transaction as `conveyor_runtime`, on conveyor's own database. It opens no connection of its own,
and neither client crate depends on a database driver. The schema owner `conveyor_migrate` and the
request role `conveyor_runtime` belong to conveyor alone. `scripts/db-roles.sql` revokes `CONNECT`
from `PUBLIC`, so another service's user is refused. Proof: `scripts/ci/tests/t7_db_ownership.sh`
and `the_operations_family_opens_no_connection_of_its_own` in `crates/actions/tests/ops.rs`.

**No local Rust compilation (CON-08).** A push of a T7 branch compiles and lints on GitHub through
`preflight.yml`. T7's acceptance commands and the commit gate start no local compiler. Proof:
`scripts/ci/tests/t7_no_local_compile.sh`.

## User story

As an **operator**, I want **an incident lifecycle whose mitigations are approved, whose
destructive cluster writes are gated and whose resolution leaves one linked postmortem**, so that
**operations acts on the live estate with namespaced authority and recorded evidence rather than
unapproved changes**.

## Gherkin acceptance

```gherkin
Feature: Operations
  # source: capability-model.md §5.2 (AS-30); action family ops.*

  @verify=svc-30.1
  Scenario: an incident is triaged with no cluster write
    Given an open incident and a published runbook procedure
    When ops.triage is invoked
    Then the incident records its severity, triage time and runbook procedure id
    And no cluster request is made

  @verify=svc-30.2
  Scenario: a destructive cluster write without its approval is refused
    Given an ops.k8s_restart call that names no approval
    When the action is invoked
    Then the call is refused with 403 approval_required before any client is built
    And an approval opened for another target is refused with 403 approval_wrong_target

  @verify=svc-30.3
  Scenario: an incident resolves with one linked postmortem and a systemic finding opens one kata
    Given a mitigated incident
    When ops.postmortem records the evidence and ops.resolve is invoked
    Then exactly one postmortem governed asset is linked and the incident state is resolved
    And a systemic finding opens exactly one kata candidate while a second postmortem or resolve is refused with 409

  @verify=svc-30.4
  Scenario: cluster reads are broker-only and unconfigured clients fail closed
    Given a direct HTTP/MCP caller and a cluster read such as ops.k8s_pods
    When the action is invoked directly
    Then the call is refused with 403 internal_action
    And an engine-lane call with no cluster address or credential is refused with 503 action-service-unconfigured
```

## Verification

The commands name test targets; they run in `ci-public.yml`, never on a local machine (CON-08).

| @verify | Verify |
|---|---|
| `svc-30.1` | `cargo test -p conveyor-actions --test integration ops` |
| `svc-30.2` | `cargo test -p conveyor-actions --test integration ops_write` |
| `svc-30.3` | `cargo test -p conveyor-actions --test integration ops` |
| `svc-30.4` | `cargo test -p conveyor-actions --test integration ops_read` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | incident and ops rows are owned here; mitigation composes the approval gate and cluster client without adding a second store |
| **Negotiable** | the outcome (gated mitigation, one linked postmortem, broker-only reads) is fixed; the per-verb request shapes settle at delivery |
| **Valuable** | realises C-09; AS-29's delivery path and TS-08's workload operations are exercised through this family |
| **Estimable** | the `ops.*` family is in `actions.json`; `ops.rs`, `ops_write.rs` and `ops_read.rs` exist with the proving tests |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-30.1` | incident triaged with runbook link, zero cluster requests | `cargo test -p conveyor-actions --test integration ops` |
| `svc-30.2` | 403 `approval_required`; 403 `approval_wrong_target`; no cluster call | `cargo test -p conveyor-actions --test integration ops_write` |
| `svc-30.3` | one linked postmortem, state resolved, one kata for systemic, second refused 409 | `cargo test -p conveyor-actions --test integration ops` |
| `svc-30.4` | 403 `internal_action` for direct callers; 503 `action-service-unconfigured` | `cargo test -p conveyor-actions --test integration ops_read` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-4** (missing cluster configuration
fails closed), **INV-SVC-6** (resolution carries its postmortem evidence) and **INV-SVC-7**
(destructive effects require a distinct approval for the exact target).
