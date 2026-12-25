---
document: architecture/services/AS-28-procedures-and-authoring
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T16, T17
---

# AS-28 — Procedures and asset authoring

Layer: application · Capability: **C-08** Tool governance · Business service: **BS-08** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `procedures.create`, `procedures.update`, `procedures.get`, `procedures.list`, `procedures.publish`, `procedures.retire` | the procedure/SOP lifecycle and versioned publication |
| `procedures.validate`, `procedures.review_source`, `procedures.convert_source`, `procedures.ingest_sop`, `procedures.ingest_batch`, `procedures.ingest_process`, `procedures.ingest_rdf` | source ingestion, conversion and validation of a procedure draft |
| `authoring.intake`, `authoring.intakes`, `authoring.draft`, `authoring.draft_catalogue`, `authoring.review`, `authoring.publish`, `authoring.retire`, `authoring.assets`, `authoring.asset_get` | the tenant-asset authoring lifecycle: intake → draft → review → publish |
| `authoring.ask`, `authoring.questions`, `authoring.answer`, `authoring.waive`, `authoring.classify`, `authoring.proposal_accept` | authoring questions, classification and proposal intake |

## User story

As a **procedure or asset author**, I want **versioned procedures with a judged inspection and
tenant assets that pass a human review gate and answer their blocking questions**, so that **no
draft goes live without a judge, a human decision and no self-approval by the authoring job**.

## Gherkin acceptance

```gherkin
Feature: Procedures and asset authoring
  # source: capability-model.md §5.2 (AS-28); action families procedures.*, authoring.*

  @verify=svc-28.1
  Scenario: a procedure is created, updated with If-Match, published and retired over HTTP
    Given an authorised caller and a judgeable procedure draft
    When procedures.create, procedures.update with a matching If-Match, procedures.publish and procedures.retire are invoked
    Then each transition writes its row and appends one event
    And an update without a matching If-Match is refused with 412

  @verify=svc-28.2
  Scenario: one published procedure per key and only one draft per key
    Given a published procedure key with version 1
    When a version 2 draft is created and published
    Then a second draft of the same key is refused with 409 procedure.draft_exists
    And publishing version 2 retires version 1

  @verify=svc-28.3
  Scenario: the authoring job cannot review or publish its own asset
    Given an authoring asset in draft
    When a machine-only approval is offered to authoring.review and authoring.publish is invoked
    Then authoring.review refuses the non-human decision
    And authoring.publish is refused with 409 asset_not_reviewed and the asset stays draft

  @verify=svc-28.4
  Scenario: an open blocking question refuses asset review
    Given an authoring asset with an open blocking question
    When authoring.review is invoked with an approved review approval
    Then the call is refused with 409 authoring_question_open naming the question
    And the asset stays draft and the approval is not consumed
```

## Verification

| @verify | Verify |
|---|---|
| `svc-28.1` | `cargo test -p conveyor-actions --test integration procedures` |
| `svc-28.2` | `cargo test -p conveyor-actions --test integration procedures` |
| `svc-28.3` | `cargo test -p conveyor-actions --test integration asset_review` |
| `svc-28.4` | `cargo test -p conveyor-actions --test integration authoring_assistant` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | procedure and authoring-asset rows are owned here; an asset publish hands its owning kind to that kind's own action without widening authority |
| **Negotiable** | the outcome (judged, versioned procedures; human-reviewed assets) is fixed; the ingestion source adapters settle at delivery |
| **Valuable** | realises C-08; AS-41's knowledge binding, AS-25's tool publishing and the programme outputs consume published procedures and assets |
| **Estimable** | the `procedures.*` and `authoring.*` families are in `actions.json`; `procedures.rs`, `asset_review.rs` and `authoring_assistant.rs` exist |
| **Small** | two adjacent families of the same capability, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-28.1` | draft → published with one event each; 412 without/stale If-Match | `cargo test -p conveyor-actions --test integration procedures` |
| `svc-28.2` | 409 `procedure.draft_exists`; v2 published and v1 retired | `cargo test -p conveyor-actions --test integration procedures` |
| `svc-28.3` | non-human decision refused; 409 `asset_not_reviewed`; asset stays draft | `cargo test -p conveyor-actions --test integration asset_review` |
| `svc-28.4` | 409 `authoring_question_open` naming the question; approval unconsumed | `cargo test -p conveyor-actions --test integration authoring_assistant` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-6** (no completion without
evidence — a judged inspection and a recorded human review) and **INV-SVC-7** (the authoring job
never approves its own asset).
