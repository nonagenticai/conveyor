---
document: architecture/services/AS-36-documents
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: S09, T17
---

# AS-36 — Documents

Layer: application · Capability: **C-12** Content production · Business service: **BS-12** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `documents.*`
> family (17 actions) is served in `docs/design/data/actions.json` (version 1), and the acceptance
> tests named below exist in `crates/actions/tests/`. Delivery projects: S09, T17.

## Action family

| Action | Effect |
|---|---|
| `documents.create`, `documents.compose`, `documents.update`, `documents.delete`, `documents.get`, `documents.list` | document lifecycle and composition |
| `documents.download`, `documents.preview`, `documents.ingest`, `documents.report` | bytes, preview and ingest |
| `documents.revision_get`, `documents.revision_list`, `documents.revision_restore` | document revision history |
| `documents.publish`, `documents.request_publish`, `documents.return` | the gated publish decision |
| `documents.store_artifact` | store a produced artefact as a document with its content hash |

## User story

As a **document author (S09/T17 accountable seat)**, I want **documents with revisions, compose
and a gated publish**, so that **a published output names its deciding approval and its content,
and a generated draft cannot attach without the gate**.

## Gherkin acceptance

```gherkin
Feature: Documents
  # source: capability-model.md §5.3 (AS-36); action family documents.*

  @verify=svc-36.1
  Scenario: a publish records the approval that decided it
    Given a composed document draft and an approval gate for document/<id> resolved approved
    When documents.publish is invoked with publish true
    Then the document enters the public window with the approval id recorded as meta.gate
    And an unapproved gate is refused with a 409 approval_required writing no row

  @verify=svc-36.2
  Scenario: a document with no content cannot publish
    Given a document with neither a text body nor stored bytes
    When documents.publish is invoked with publish true
    Then the call is refused with a 409 naming text_body_missing
    And the row never enters the public window

  @verify=svc-36.3
  Scenario: a generated draft cannot attach to a card through compose
    Given a documents.compose request attributed to model usage or declaring generated true
    When compose is asked to attach the result to a card
    Then the call is refused with a 409 draft_requires_gate and no document row is written
    And a person-authored output still attaches

  @verify=svc-36.4
  Scenario: an HTML document round-trips and a binary body is refused
    Given a UTF-8 text/html body under the size cap
    When documents.create then documents.download are invoked
    Then the same bytes return with content type text/html
    And a binary body declared as text/html is refused
```

## Verification

| @verify | Verify |
|---|---|
| `svc-36.1` | `cargo test -p conveyor-actions --test integration document_gate` |
| `svc-36.2` | `cargo test -p conveyor-actions --test integration documents_bodyless_publish` |
| `svc-36.3` | `cargo test -p conveyor-actions --test integration documents_compose_gate` |
| `svc-36.4` | `cargo test -p conveyor-actions --test integration documents_html` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | documents own their rows, revisions and publish gate; they join cards, approvals and storage by pinned id without changing them |
| **Negotiable** | the outcome (a revisioned document whose publish names its gate) is fixed; category templates settle at delivery |
| **Valuable** | realises C-12's document half (BS-12) and serves S09/T17 document and authoring flows |
| **Estimable** | 17 `documents.*` actions are in `docs/design/data/actions.json`; `crates/actions/tests/document_gate.rs`, `documents_bodyless_publish.rs`, `documents_compose_gate.rs` and `documents_html.rs` already exist |
| **Small** | one action family, one service document, one issue |
| **Testable** | four scenarios, each with an existing integration module |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-36.1` | `meta.gate` equals the approving gate id; unapproved 409 `approval_required`, row unchanged | `cargo test -p conveyor-actions --test integration document_gate` |
| `svc-36.2` | 409 naming `text_body_missing`; `published_at` stays null | `cargo test -p conveyor-actions --test integration documents_bodyless_publish` |
| `svc-36.3` | 409 `draft_requires_gate`, no row; person-authored output attaches | `cargo test -p conveyor-actions --test integration documents_compose_gate` |
| `svc-36.4` | text/html bytes round-trip; binary declared text/html refused | `cargo test -p conveyor-actions --test integration documents_html` |

Invariant proved: **INV-SVC-6** (no publication without a deciding gate), **INV-SVC-2** (typed
actions only) and **INV-SVC-1** (documents and revisions joined by pinned id).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-36), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-36; §3.2 defers 0)
- `docs/design/data/actions.json` (17 `documents.*` actions)
- `crates/actions/tests/document_gate.rs`, `documents_bodyless_publish.rs`,
  `documents_compose_gate.rs`, `documents_html.rs`
