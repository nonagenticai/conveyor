---
document: architecture/services/AS-29-development-execution
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T6, T13, T16
---

# AS-29 — Development execution

Layer: application · Capability: **C-09** Software delivery · Business service: **BS-09** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `dev.open` | open the lane for a claimed unit |
| `dev.implement` | apply the change on the lane |
| `dev.verify` | run the gate and record its verdict at the head |
| `dev.merge` | merge only after a green verdict |
| `dev.release` | deploy the merged revision |
| `dev.rollback` | restore the previous revision |
| `dev.gate_set_get`, `dev.gate_set_set` | read and change a repository's gate set (protected paths, required checks, auto-merge); a change needs its own approved gate, and the implementing principal can neither make nor decide it |

## User story

As a **development job**, I want **one executor that carries lane → PR → CI → merge → deploy →
verify with a recorded rollback**, so that **a change is proved at an exact revision rather than
declared done from a green-looking screen**.

## Gherkin acceptance

```gherkin
Feature: Development execution
  # source: capability-model.md §5 (AS-29); action family dev.*

  @verify=svc-29.1
  Scenario: a unit is merged only after its gate is green
    Given a claimed unit on a pushed lane
    When dev.verify records a green verdict at the lane head
    And dev.merge is invoked
    Then the merge is recorded against that exact head
    And the unit's evidence names the verdict

  @verify=svc-29.2
  Scenario: a merge before a green verdict is refused
    Given a lane with no passing verdict at its head
    When dev.merge is invoked
    Then the call is refused with a 409
    And no merge row is written

  @verify=svc-29.3
  Scenario: a failed deploy is rolled back
    Given a release that fails its live probe
    When dev.rollback is invoked
    Then the previous revision is restored
    And the failed revision is recorded, not erased

  @verify=svc-29.4
  Scenario: opening a lane without a claimed unit is refused
    Given no claimed issue and no pushed lane
    When dev.open is invoked
    Then the call is refused
    And no lane or claim row is written
```

## Verification

| @verify | Verify |
|---|---|
| `svc-29.1` | `cargo test -p conveyor-actions --test integration dev_family` |
| `svc-29.2` | `cargo test -p conveyor-actions --test integration dev_family` |
| `svc-29.3` | `bash scripts/ci/tests/rollback_drill.sh` |
| `svc-29.4` | `cargo test -p conveyor-actions --test integration dev_family` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the `dev.*` verbs compose coding, git and CI actions; the change is in that module and its tests |
| **Negotiable** | the sequence and the exact-head evidence are fixed; the backend call shapes settle at delivery |
| **Valuable** | realises C-09; T6's self-development path is this service |
| **Estimable** | `dev.*` is in `actions.json`; `crates/actions/tests/dev_family.rs` and the rollback drill exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios, each with an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-29.1` | merge row against the verified head | `cargo test -p conveyor-actions --test integration dev_family` |
| `svc-29.2` | 409, no merge row | `cargo test -p conveyor-actions --test integration dev_family` |
| `svc-29.3` | previous revision restored, failure recorded | `bash scripts/ci/tests/rollback_drill.sh` |
| `svc-29.4` | refusal, no lane or claim row | `cargo test -p conveyor-actions --test integration dev_family` |

Invariant proved: **INV-SVC-6** (no completion without evidence) and **INV-SVC-2**.
