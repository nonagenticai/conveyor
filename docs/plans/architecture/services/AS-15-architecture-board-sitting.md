---
document: architecture/services/AS-15-architecture-board-sitting
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, T19F
---

# AS-15 — Architecture Board sitting

Layer: application · Capability: **C-05** Decision forums · Business service: **BS-05** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `architecture.board_open`, `architecture.board_get`, `architecture.board_list` | the governance body: charter, commissioning authority, decision limits and members |
| `architecture.board_decide` | one decision on a subject (board, contract, artefact, profile, waiver, compliance review or model) |
| `architecture.board_sit_open`, `architecture.board_sit_decide` | a sitting over a subject: opens a meeting, agenda item and pending approval, then closes it through T19's arithmetic |

## User story

As a **board secretary**, I want **a governance body whose sittings open a typed meeting and
decide the subject's approval through the decision arithmetic**, so that **a board decision names
the forum, its members and its authority without a second decision store**.

## Gherkin acceptance

```gherkin
Feature: Architecture Board sitting
  # source: capability-model.md §5 (AS-15); action family architecture.board_*

  @verify=svc-15.1
  Scenario: a draft board cannot decide before its commissioning decision
    Given a governance body opened as a draft with a charter
    When architecture.board_decide is invoked before its commissioning decision
    Then the call is refused with a 409
    And no approval row is written

  @verify=svc-15.2
  Scenario: a board sitting opens a meeting and pending approval and decides the subject
    Given a convened governance body and a pending subject approval
    When architecture.board_sit_open is invoked for the subject
    And architecture.board_sit_decide is invoked for the sitting item
    Then one decision row is written per qualifying seat
    And the subject approval is decided by the sitting's rule

  @verify=svc-15.3
  Scenario: a board decides a model subject by its published content hash
    Given a published model and a draft model
    When architecture.board_decide is invoked with subject_kind model
    Then the decision evidence carries the published content_hash
    And an unpublished model is refused

  @verify=svc-15.4
  Scenario: a delegated board decision records the delegation it cites
    Given a standing delegation held by the deciding principal
    When architecture.board_decide is invoked with a delegation_ref
    Then one approval decision row is written naming the delegation
    And a delegation cited only in evidence is refused
```

## Verification

| @verify | Verify |
|---|---|
| `svc-15.1` | `cargo test -p conveyor-store --test integration architecture_board` |
| `svc-15.2` | `cargo test -p conveyor-actions --test integration pr_arch_14` |
| `svc-15.3` | `bash scripts/ci/tests/arch_model_artefacts.sh CU3.6` |
| `svc-15.4` | `cargo test -p conveyor-actions --test integration pr_arch_14` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | governance-body rows and board decisions are owned here; a sitting composes the AS-14 meeting and AS-12 approval primitives without changing them |
| **Negotiable** | the outcome (a convened body and a rule-derived sitting decision) is fixed; sitting presentation settles at delivery |
| **Valuable** | realises C-05 and is the forum AS-06 contracts, artefacts and models are approved through |
| **Estimable** | the `architecture.board_*` family is in `actions.json`; store, action and API board tests already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-15.1` | 409 conflict, no approval row written | `cargo test -p conveyor-store --test integration architecture_board` |
| `svc-15.2` | meeting and approval opened; decisions per qualifying seat; rule-derived status | `cargo test -p conveyor-actions --test integration pr_arch_14` |
| `svc-15.3` | evidence carries published content_hash; draft refused | `bash scripts/ci/tests/arch_model_artefacts.sh CU3.6` |
| `svc-15.4` | one approval_decision row naming the delegation; evidence-only delegation 409 | `cargo test -p conveyor-actions --test integration pr_arch_14` |

Invariant proved: **INV-SVC-1** (no second decision store), **INV-SVC-2** (typed actions only)
and **INV-SVC-7** (the deciding principal's authority is recorded).
