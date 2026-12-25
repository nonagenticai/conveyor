---
document: architecture/services/AS-07-models-and-views
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9
---

# AS-07 — Models, elements and views

Layer: application · Capability: **C-02** Architecture management (ADM) · Business service:
**BS-02** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `models.create`, `models.get`, `models.list`, `models.update`, `models.publish`, `models.delete`, `models.validate`, `models.compare` | the model document, its published revision and its diff |
| `models.render`, `models.export_xmi`, `models.export_bpmn`, `models.import_xmi` | render and exchange in XMI and BPMN |
| `model_elements.create`, `model_elements.update`, `model_elements.list`, `model_elements.delete`, `model_relationships.create`, `model_relationships.update`, `model_relationships.list`, `model_relationships.delete` | the typed model graph |
| `model_views.create`, `model_views.get`, `model_views.list`, `model_views.update`, `model_views.delete`, `model_views.generate`, `view_objects.create`, `view_objects.update`, `view_objects.delete`, `view_connections.create`, `view_connections.update`, `view_connections.delete` | views, placed view objects and connections |
| `models.traceability`, `models.gaps`, `models.impact`, `models.completeness` | the read-only binding and analysis reports |

## User story

As an **architect**, I want **one model with typed elements, relationships, views and placed
objects whose published content_hash anchors its consumers**, so that **an artefact binds a
published model view rather than a copied diagram and the binding reports its gaps honestly**.

## Gherkin acceptance

```gherkin
Feature: Models, elements and views
  # source: capability-model.md §5 (AS-07); action family models.*, model_*.*, view_*.*

  @verify=svc-07.1
  Scenario: a model is created in a declared language and an unknown language is refused
    Given an authorised architect in a tenant scope
    When models.create is invoked with a bpmn model
    And models.create is invoked with an unknown language
    Then exactly one model row is written
    And the unknown language is refused with a 422

  @verify=svc-07.2
  Scenario: element counts and unique canonical keys are enforced
    Given a published programme model with canonical element keys
    When models.traceability is invoked for that model
    Then the element counts reconcile to the expected counts
    And a duplicate canonical key is named

  @verify=svc-07.3
  Scenario: a missing trace binding is listed unbound and nothing is invented
    Given a model whose capability element has no traces link
    When models.traceability is invoked for that model
    Then the missing binding is listed unbound
    And no trace link is written

  @verify=svc-07.4
  Scenario: a duplicate traces link fails named
    Given a model whose capability element carries one traces link
    When models.traceability is invoked after a second traces link is added
    Then the duplicate trace link is named
    And the binding report is incomplete
```

## Verification

| @verify | Verify |
|---|---|
| `svc-07.1` | `cargo test -p conveyor-actions --test integration model_bpmn` |
| `svc-07.2` | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.6` |
| `svc-07.3` | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.5` |
| `svc-07.4` | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.7` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | model, element, relationship, view and placed-object rows are owned here; AS-06 binds them by pinned model/view id and content hash |
| **Negotiable** | the outcome (a published model graph with honest binding reports) is fixed; view layout fields settle at delivery |
| **Valuable** | realises C-02 and gives AS-06 and AS-15 the published content_hash their artefacts and decisions cite |
| **Estimable** | the `models.*`, `model_*.*` and `view_*.*` families are in `actions.json`; the model tests and CU6 harness exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-07.1` | 201 for bpmn, 422 naming the unknown language, one row | `cargo test -p conveyor-actions --test integration model_bpmn` |
| `svc-07.2` | expected counts (21/3/14/7/33) and named duplicate key | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.6` |
| `svc-07.3` | unbound C-21 listed, trace_link count unchanged | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.5` |
| `svc-07.4` | `trace_link.traces` duplicate named, report incomplete | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.7` |

Invariant proved: **INV-SVC-1** (consumers pin the published content_hash), **INV-SVC-2**
(no transition outside a typed action) and **INV-SVC-3** (tenant scope).
