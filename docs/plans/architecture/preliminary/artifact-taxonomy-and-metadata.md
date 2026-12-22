---
document: architecture/preliminary/artifact-taxonomy-and-metadata
version: 1
status: adopted
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the TOGAF artifact chart adopted as the required artefact inventory and the mandatory metadata standard for the C-02/C-U3 artefact unit — owner decision 2026-12-19 (Table B #6).
---

# Artifact taxonomy and metadata standard

**Adopted by the owner on 2026-12-19** (decision `Table B #6`, `DECISION-REGISTER.md` §2b on the
#3100 package; decision date and adoption date 2026-12-19): the TOGAF artifact chart is the
required artefact inventory referenced by `C-02 Enterprise architecture design (ADM)` and unit
`C-U3` (Model-backed ADM artefacts + staleness gate), and the metadata standard below is mandatory
for the artefact unit. No new table is added (`migrations/0054_architecture.sql` is the surface).

## 1. The required artefact inventory — the seeded standard (47 types)

The standard is `artifact_type`, seeded per tenant from `crates/store/src/architecture.rs`
(`seed_standard_tx`, 47 rows) and the seed migrations
(`migrations/0102_phase_e_h_artifacts.sql`, `0117_phase_c_artifacts.sql`,
`0118_phase_b_notation_artifacts.sql`, `0168_uml_class_sequence_artifacts.sql`,
`0243_phase_b_business_artifact_types.sql`, `0246_phase_d_technology_artifact_types.sql`). The 2026-12-10
live receipt `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`profile_get.standard`)
reads 36 rows because it predates `class_diagram`/`sequence_diagram` (migration 0168); the 47-row
standard is `seed_standard_tx`. Each row carries `key`, `name`, `artifact_kind`, `phase_code`,
`plateau`, `mandatory`, `position`.

### Catalogues (catalog | principles_catalog)

| key | artefact | phase | plateau | mandatory |
|---|---|---|---|:--:|
| `principles_catalog` | Principles Catalog | preliminary | psa | yes |
| `driver_goal_objective` | Driver/Goal/Objective Catalog | a | psa | yes |
| `requirements_catalog` | Requirements Catalog | a | psa | yes |
| `data_entity_catalog` | Data Entity/Data Component Catalog | c | hld | yes |
| `technology_standards` | Technology Standards Catalog | d | hld | yes |
| `technology_portfolio` | Technology Portfolio Catalog | d | hld | no |
| `candidate_solutions` | Candidate Solutions Catalog | e | hld | yes |
| `implementation_migration_plan` | Implementation and Migration Plan | f | hld | yes |
| `compliance_review` | Phase-G Compliance Review | g | hld | yes |
| `architecture_change_request` | Architecture Change Request | h | hld | yes |
| `architecture_requirement` | Architecture Requirement | h | hld | yes |
| `application_portfolio` | Application Portfolio Catalog | c | hld | no |
| `interface_catalog` | Interface Catalog | c | hld | no |

### Matrices

| key | artefact | phase | plateau | mandatory |
|---|---|---|---|:--:|
| `stakeholder_map` | Stakeholder Map | a | psa | yes |
| `gap_analysis` | Gap Analysis Matrix | e | hld | yes |
| `data_entity_business_function` | Data Entity/Business Function Matrix | c | hld | no |
| `application_data` | Application/Data Matrix | c | hld | no |
| `application_organization` | Application/Organization Matrix | c | hld | no |
| `role_application` | Role/Application Matrix | c | hld | no |
| `application_function` | Application/Function Matrix | c | hld | no |
| `application_interaction` | Application Interaction Matrix | c | hld | no |
| `application_technology_matrix` | Application/Technology Matrix | d | hld | no |
| `system_technology_matrix` | System/Technology Matrix | d | hld | no |

### Diagrams

| key | artefact | phase | plateau | mandatory |
|---|---|---|---|:--:|
| `principle_derivation` | Principle Derivation Diagram | preliminary | psa | yes |
| `principle_realization` | Principle Realization Diagram | preliminary | psa | yes |
| `solution_concept` | Solution Concept Diagram | a | psa | yes |
| `business_capability_map` | Business Capability Map | b | hld | yes |
| `business_footprint` | Business Footprint Diagram | b | hld | no |
| `functional_decomposition` | Functional Decomposition Diagram | b | hld | no |
| `value_stream_stages` | Value Stream Stages Diagram | b | hld | no |
| `project_context_diagram` | Project Context Diagram | e | hld | yes |
| `benefits_diagram` | Benefits Diagram | e | hld | yes |
| `conceptual_data` | Conceptual Data Diagram | c | hld | no |
| `logical_data` | Logical Data Diagram | c | hld | no |
| `data_dissemination` | Data Dissemination Diagram | c | hld | no |
| `application_communication` | Application Communication Diagram | c | hld | no |
| `application_use_case` | Application Use Case Diagram | c | hld | no |
| `process_application_realization` | Process/Application Realization Diagram | c | hld | no |
| `application_migration` | Application Migration Diagram | c | hld | no |
| `software_distribution` | Software Distribution Diagram | c | hld | no |
| `business_use_case` | Business Use Case Diagram | b | hld | no |
| `process_flow` | Process Flow Diagram | b | hld | no |
| `class_diagram` | Class Diagram | c | hld | no |
| `sequence_diagram` | Sequence Diagram | c | hld | no |
| `platform_decomposition` | Platform Decomposition Diagram | d | hld | no |
| `processing` | Processing Diagram | d | hld | no |
| `environments_locations` | Environments and Locations Diagram | d | hld | no |

**Chart groups.** The TOGAF chart's four groups are **catalogues**, **matrices**, **core diagrams**
and **extension diagrams**. The conveyor standard records the first three as the `artifact_kind`
column and carries the mandatory-per-phase flag; the chart's core/extension distinction is not a
separate column today (the phase-mandatory set is the standard's `mandatory` filter) — recorded as
a gap, not invented. The three Phase B chart artefacts (`business_footprint`, `functional_decomposition`,
`value_stream_stages`, P-BA-08) are created by DB migration 0243 (BA1.3, WP-14 #3111/#3164). The six Phase D Technology Architecture chart artefacts (`technology_portfolio`, `application_technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing`, `environments_locations`; ADM-D-GAP-01/02 closed 2026-12-22) are created by DB migration 0246, non-mandatory at `d`/`hld` — the seeded standard carries only `psa` and `hld` plateaus (no `sd` row); the Board's tailored profile chooses any further plateau wording. Table C artefacts (BMC, three-horizon, SWOT/BSC, Enterprise Continuum) are
#3116; the KPI / heat-map / Goal-Objective-Service view is #3121.

## 2. Required inventory referenced by C-02 / C-U3

- **C-02 Enterprise architecture design (ADM)** owns the artefact standard and the `artifact_type`
  rows; **C-U3** is the delivery unit that binds model-backed ADM artefacts and the staleness gate.
- Every artefact names its standard type: `architecture_artifact.artifact_type_id →
  artifact_type(id)` (`migrations/0054_architecture.sql:144-195`), and a phase gate resolves the
  mandatory set through `adm_profile.artifact_requirements[phase][plateau]`, which filters the
  standard (`docs/plans/T9-architecture-capability.md` §4.1–§4.2).
- A tenant adds a type through `architecture.types_create` (`crates/actions/src/architecture.rs`);
  the standard grows with the assessed maturity (`SPEC_V2.md` §8.1).

## 3. The mandatory metadata standard

Derived from `SPEC_V2.md` §8.1 ("The artefact standard") and the schema
(`migrations/0054_architecture.sql:144-195`).

### Common metadata (every artefact)

| Field | Column | Enforced in the artefact unit |
|---|---|---|
| Title (non-blank) | `title` NOT NULL + CHECK `btrim(title) <> ''` | **yes** — schema (`migrations/0054_architecture.sql:183`) |
| Type | `artifact_type_id` → `artifact_type`; required at approval | **yes** — store `ArtifactTypeRequired` (`crates/store/src/architecture.rs`, approve) |
| Kind | `artifact_kind` CHECK catalog \| matrix \| diagram \| principles_catalog | **yes** — schema (`:152-153`) |
| Phase and plateau | `phase_code` CHECK preliminary–h; `plateau` CHECK psa \| hld \| sd | **yes** — schema (`:149-151`) and store `require_phase`/`require_plateau` |
| Status | `status` CHECK draft \| in_review \| approved \| superseded \| archived | **yes** — schema (`:155-156`) |
| Version | `artifact_version` (+ row `version`), incremented only by supersession; an approved artefact is immutable | **yes** — store `update_artifact_tx` / `approve_artifact_tx` (`ApprovedImmutable`) |
| Author and date | `author_id` set from the acting user, `authored_at = now()` on create | **yes** — `create_artifact_tx` INSERT (`crates/store/src/architecture.rs:1349-1371`) |
| Reviewer and review date | `reviewer_id`, `reviewed_at = now()` set at approval | **yes** — `approve_artifact_tx` UPDATE (`crates/store/src/architecture.rs:1605-1616`) |
| Related project / change initiative | `project_id` required by `architecture.artifacts_create` (an artefact must name its project); `change_initiative` column | **project: yes** (action refuses a missing `project_id`); `change_initiative`: **yes** — approval refuses blank at `ensure_artifact_complete_tx` (#3152) |
| Rationale — purpose, stakeholders, scope | `purpose`, `stakeholders`, `scope` columns | **yes** — approval refuses blank or empty values at `ensure_artifact_complete_tx` (#3152) |
| Published document or contract | `document_id` → `document`, `contract_id` → `architecture_contract` | **yes** — diagrams require `document_id`; catalogues, principles catalogues and matrices require `document_id` or `contract_id` (#3152) |

### Type-specific metadata

| Kind | Field | Enforced in the artefact unit |
|---|---|---|
| `catalog`, `principles_catalog` | Unique identifier, item name, description — one `architecture_artifact_entry` row per item (`axis_a`, `value`) | **yes** — approval refuses an empty catalogue: `ensure_artifact_complete_tx` → `ArtifactIncomplete { missing: "entries" }` (`crates/store/src/architecture.rs:1523-1570`) |
| `matrix` | Two axes (`axis_a`, `axis_b`) and `value` in each `architecture_artifact_entry` row | **yes** — same non-empty entries rule; entries are `(axis_a, axis_b, value)` rows |
| `diagram` | Building block/metamodel and viewpoint; content is a document | **yes** — approval refuses a diagram without `document_id` (`missing: "document_id"`) and without `meta.viewpoint` (`missing: "meta.viewpoint"`) (`crates/store/src/architecture.rs:1530-1552`) |

**Proof tests (existing):** `crates/api/tests/architecture_artifacts.rs`
(`a_catalog_is_queryable_rows`, `an_approved_artefact_is_immutable`,
`a_diagram_without_a_viewpoint_is_refused`, the missing-document diagram refusal at `:342`, the
empty-catalogue refusal at `:433`, and `a_type_can_be_created` at `:518`);
`crates/actions/tests/architecture_artifact_type.rs` (`approve_requires_a_type` at `:30`,
`approve_with_type_succeeds` at `:59`); `crates/store/tests/architecture_gates.rs` (seeded-type
tests).

## 4. Adopted mandatory subset and recorded gaps

The mandatory standard adopted here is **exactly the set the artefact unit enforces at approval**:
title, type, kind, phase, plateau, status, version, author and date, reviewer and review date,
project, `change_initiative`, `purpose`, `stakeholders`, `scope`, a published document or contract
for non-diagram kinds, and the kind-specific fields (catalog/matrix entries; diagram document +
viewpoint).

The three gaps recorded at adoption — `change_initiative` not required, `purpose` /
`stakeholders` / `scope` not refused when blank, and `document_id` / `contract_id` optional for a
catalogue or matrix — were closed by #3152 in `crates/store/src/architecture.rs`
(`ensure_artifact_complete_tx`). Approval refuses blank mandatory metadata naming the missing
field(s), refuses a non-diagram artefact naming neither `document_id` nor `contract_id`, and keeps
the diagram document + viewpoint rule (#1090, #3149). No schema migration was needed: the columns
already exist and the store gate runs at approval.
