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

## 1. The required artefact inventory — the seeded standard (64 types)

The standard is `artifact_type`, seeded per tenant from `crates/store/src/architecture.rs`
(`seed_standard_tx`, 64 rows) and the seed migrations
(`migrations/0102_phase_e_h_artifacts.sql`, `0117_phase_c_artifacts.sql`,
`0118_phase_b_notation_artifacts.sql`, `0168_uml_class_sequence_artifacts.sql`,
`0273_phase_b_business_artifact_types.sql`, `0276_phase_d_technology_artifact_types.sql`,
`0277_architecture_standard_diagram_types.sql`, `0263_artifact_type_chart_extent.sql`). The 2026-12-10
live receipt `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`profile_get.standard`)
reads 36 rows because it predates `class_diagram`/`sequence_diagram` (migration 0168); the
committed standard is 64 rows (47 rows before migration 0277 added 17) in `seed_standard_tx`. Each row carries `key`, `name`, `artifact_kind`, `phase_code`,
`plateau`, `mandatory`, `position` and nullable `chart_extent` (`core` / `extension` for a
diagram row only; migration 0263).

### Catalogues (catalog | principles_catalog)

| key | artefact | phase | plateau | mandatory |
|---|---|---|---|:--:|
| `principles_catalog` | Principles Catalog | preliminary | psa | yes |
| `terminology_register` | Terminology Register | preliminary | psa | no |
| `project_plan` | Architecture Capability Project Plan | preliminary | psa | no |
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
| `component_diagram` | Component Diagram | c | hld | no |
| `package_diagram` | Package Diagram | c | hld | no |
| `organization` | Organization | b | hld | no |
| `business_process_cooperation` | Business Process Cooperation | b | hld | no |
| `product` | Product | b | hld | no |
| `application_cooperation` | Application Cooperation | c | hld | no |
| `application_structure` | Application Structure | c | hld | no |
| `application_usage` | Application Usage | c | hld | no |
| `service_realization` | Service Realization | c | hld | no |
| `physical` | Physical | d | hld | no |
| `requirements_realization` | Requirements Realization | a | psa | no |
| `strategy` | Strategy | a | psa | no |
| `outcome_realization` | Outcome Realization | a | psa | no |
| `resource` | Resource Map | a | psa | no |
| `layered` | Layered | preliminary | psa | no |

**Chart groups.** The TOGAF chart's four groups are **catalogues**, **matrices**, **core diagrams**
and **extension diagrams**. The conveyor standard records the first three as the `artifact_kind`
column and carries the mandatory-per-phase flag; the chart's core/extension distinction is the
nullable `artifact_type.chart_extent` column from migration 0263 (owner decision 2026-12-22): 19
of the 39 seeded diagrams are classified — 13 `core`, 6 `extension` — while catalogues/matrices
are NULL and the twenty diagrams the committed chart does not classify (`principle_derivation`,
`principle_realization`, `class_diagram`, `sequence_diagram`, `value_stream_stages`, plus the 15
diagram types added by migration 0277: `component_diagram`, `package_diagram`, `organization`,
`business_process_cooperation`, `product`, `application_cooperation`, `application_structure`,
`application_usage`, `service_realization`, `physical`, `requirements_realization`, `strategy`,
`outcome_realization`, `resource`, `layered`) stay NULL, unmeasured rather than guessed. The phase-mandatory set remains the standard's `mandatory` filter.
The three Phase B chart artefacts (`business_footprint`, `functional_decomposition`,
`value_stream_stages`, P-BA-08) are created by DB migration 0273 (BA1.3, WP-14 #3111/#3164). The six Phase D Technology Architecture chart artefacts (`technology_portfolio`, `application_technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing`, `environments_locations`; ADM-D-GAP-01/02 closed 2026-12-22) are created by DB migration 0276, non-mandatory at `d`/`hld` — the seeded standard carries only `psa` and `hld` plateaus (no `sd` row); the Board's tailored profile chooses any further plateau wording. Table C artefacts (BMC, three-horizon, SWOT/BSC, Enterprise Continuum) are
#3116; the KPI / heat-map / Goal-Objective-Service view is #3121.

**Namespace. Two different namespaces.** The 93 `seed/output-standard.json` categories
(`phase-b`, `work-package-spec`, `definition-of-done`, …) are **document categories** — authored
and published through `documents.compose` / `documents.publish` by `standards-author`. They are
not the 64 seeded `artifact_type` rows listed above (`catalog`, `matrix`, `diagram`,
`principles_catalog`). A diagram key is an `artifact_type.key`, never an output-standard
category; the seven strategic categories (`business-model-canvas`, `target-operating-model`,
`go-to-market`, `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`,
`strategic-workshop-sequence`) are document templates, not `artifact_type` rows.

### Ownership — lead role, procedure, skill, trigger and gate

Companion to the inventory tables above (same 64 keys). Diagram rows match
[`diagram-development-procedures.md`](../../procedures/diagram-development-procedures.md) §1
key-for-key; catalogue and matrix rows use the existing `PR-ARCH` / `PR-LMA` seats; the BDD rows
are not seeded types. Lead roles are seeded job keys in `seed/organisation.json`; the modelling
skills `archimate-modeller`, `uml-modeller`, `bpmn-modeller` and `bdd-delivery` are harness-only
execution playbooks of the named lead roles, not seed agent rows. `PR-DIAG-01…04`, `PR-ARCH-*`
and `PR-LMA-*` are drafts.

**Catalogue rows (`catalog` and `principles_catalog`, 15).**

| key | Lead role | Procedure | Skill | When / trigger | Gate |
|---|---|---|---|---|---|
| `principles_catalog` | `enterprise_architect` | PR-LMA-02 | `principles-author` + `artifact-taxonomy` | Preliminary phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id`; principles citation lint |
| `terminology_register` | `enterprise_architect` | PR-LMA-02 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at preliminary/psa, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `project_plan` | `enterprise_architect` | PR-LMA-02 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at preliminary/psa, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `driver_goal_objective` | `strategic_architect` | PR-LMA-01 | `strategic-architect` + `artifact-taxonomy` | Phase A phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `requirements_catalog` | `enterprise_architect` | PR-ARCH-04 | `enterprise-architect` + `artifact-taxonomy` | Phase A phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `data_entity_catalog` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Phase C phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `technology_standards` | `enterprise_architect` | PR-LMA-02 | `enterprise-architect` + `artifact-taxonomy` | Phase D phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `technology_portfolio` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `candidate_solutions` | `solution_architect` | PR-ARCH-09 | `solution-architect` + `architecture-rcda` + `artifact-taxonomy` | Phase E phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `implementation_migration_plan` | `enterprise_architect` | PR-ARCH-06 | `enterprise-architect` + `artifact-taxonomy` | Phase F phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `compliance_review` | `programme_architect` | PR-ARCH-11 | `programme-architect` + `artifact-taxonomy` | Phase G phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id`; one compliance level |
| `architecture_change_request` | `programme_architect` | PR-ARCH-13 | `programme-architect` + `artifact-taxonomy` | Phase H phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id`; Phase-H one outcome |
| `architecture_requirement` | `programme_architect` | PR-ARCH-13 | `programme-architect` + `artifact-taxonomy` | Phase H phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id`; Phase-H one outcome |
| `application_portfolio` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |
| `interface_catalog` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries; `document_id` or `contract_id` |

**Matrix rows (`matrix`, 10).**

| key | Lead role | Procedure | Skill | When / trigger | Gate |
|---|---|---|---|---|---|
| `stakeholder_map` | `strategic_architect` | PR-LMA-01 | `strategic-architect` + `artifact-taxonomy` (`standards-author` entries route) | Phase A phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `gap_analysis` | `enterprise_architect` | PR-ARCH-04 | `enterprise-architect` + `artifact-taxonomy` | Phase E phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory key blocks `architecture.phases_advance`; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `data_entity_business_function` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `application_data` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `application_organization` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `role_application` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `application_function` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `application_interaction` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `application_technology_matrix` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |
| `system_technology_matrix` | `enterprise_architect` | PR-ARCH-03 | `enterprise-architect` + `artifact-taxonomy` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when the tenant profile names it; distinct-approver `architecture.artifacts_approve`; non-empty entries with two axes; `document_id` or `contract_id` |

**Diagram rows (`diagram`, 39).** Gate shorthand: mandatory rows block
`architecture.phases_advance`; optional rows gate only when the tenant profile names the key. All
diagram rows also carry `architecture_artifact_model_stale`, distinct-approver
`architecture.artifacts_approve`, `document_id` + `meta.viewpoint`, non-empty entries, profile /
matrix legality and render `graph_hash` = publish `content_hash`; UML adds the `uml_diagram`
`meta.diagram_kind` family and endpoint rules; BPMN adds the BPMN flow legality rules, XSD/semantic
validation and the Route B human review gate.

| key | Lead role | Procedure | Skill | When / trigger | Gate |
|---|---|---|---|---|---|
| `principle_derivation` | `enterprise_architect` (handoff `strategic_architect` for Motivation/Strategy views) | PR-DIAG-01 | `archimate-modeller` | Preliminary phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory gate (blocks `architecture.phases_advance`; model stale; distinct approver; `document_id` + `meta.viewpoint`; profile/matrix legality; render hash equality) |
| `principle_realization` | `enterprise_architect` (handoff `strategic_architect` for Motivation/Strategy views) | PR-DIAG-01 | `archimate-modeller` | Preliminary phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory gate (as above) |
| `solution_concept` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Phase A phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory gate (as above) |
| `business_capability_map` | `enterprise_architect` (handoff `strategic_architect` for Strategy views) | PR-DIAG-01 | `archimate-modeller` | Phase B phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory gate (as above) |
| `business_footprint` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `functional_decomposition` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `value_stream_stages` | `enterprise_architect` (handoff `strategic_architect` for Strategy views) | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `conceptual_data` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `logical_data` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `data_dissemination` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `application_communication` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `process_application_realization` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `application_migration` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `software_distribution` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `platform_decomposition` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `processing` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `environments_locations` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `project_context_diagram` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Phase E phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory gate (as above) |
| `benefits_diagram` | `enterprise_architect` (handoff `strategic_architect` for Strategy views) | PR-DIAG-01 | `archimate-modeller` | Phase E phase-advance mandatory set (PR-ARCH-13) or tenant profile requirement | Mandatory gate (as above) |
| `business_use_case` | `enterprise_architect` | PR-DIAG-02 | `uml-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |
| `application_use_case` | `solution_architect` (with `system_architect` where a system's architecture) | PR-DIAG-02 | `uml-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |
| `class_diagram` | `solution_architect` (with `system_architect` where a system's architecture) | PR-DIAG-02 | `uml-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named; `uml_diagram` `meta.diagram_kind` = `class`; endpoint rules; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |
| `sequence_diagram` | `solution_architect` (with `system_architect` where a system's architecture) | PR-DIAG-02 | `uml-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named; `uml_diagram` `meta.diagram_kind` = `sequence`; endpoint rules; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |
| `process_flow` | `programme_architect` (programme/tranche; `solution_architect` for a project delivery process) | PR-DIAG-03 | `bpmn-modeller` | Tenant profile names the key at b/hld, or a programme/tranche procedure or project delivery process needs its route | Gates only when named; Route B human review gate (`procedures.review_source`, no self-review; `approvals.decide` where a converted SOP is published); BPMN flow legality and XSD/semantic validation; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |
| `organization` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `business_process_cooperation` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `product` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at b/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `application_cooperation` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `application_structure` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `application_usage` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `service_realization` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `physical` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at d/hld, or the project register unit notation determination requires it | Gates only when named (as above) |
| `requirements_realization` | `enterprise_architect` (handoff `strategic_architect` for Motivation/Strategy views) | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at a/psa, or the project register unit notation determination requires it | Gates only when named (as above) |
| `strategy` | `enterprise_architect` (handoff `strategic_architect` for Strategy views) | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at a/psa, or the project register unit notation determination requires it | Gates only when named (as above) |
| `outcome_realization` | `enterprise_architect` (handoff `strategic_architect` for Strategy views) | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at a/psa, or the project register unit notation determination requires it | Gates only when named (as above) |
| `resource` | `enterprise_architect` (handoff `strategic_architect` for Strategy views) | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at a/psa, or the project register unit notation determination requires it | Gates only when named (as above) |
| `layered` | `enterprise_architect` | PR-DIAG-01 | `archimate-modeller` | Tenant profile names the key at preliminary/psa, or the project register unit notation determination requires it | Gates only when named (as above) |
| `component_diagram` | `solution_architect` (with `system_architect` where a system's architecture) | PR-DIAG-02 | `uml-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named; `uml_diagram` `meta.diagram_kind` = `component`; endpoint rules; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |
| `package_diagram` | `solution_architect` (with `system_architect` where a system's architecture) | PR-DIAG-02 | `uml-modeller` | Tenant profile names the key at c/hld, or the project register unit notation determination requires it | Gates only when named; `uml_diagram` `meta.diagram_kind` = `package`; endpoint rules; model stale; distinct approver; `document_id` + `meta.viewpoint`; render hash equality |

**BDD rows (not seeded `artifact_type` rows; 2 families).**

| family | Lead role | Procedure | Skill | When / trigger | Gate |
|---|---|---|---|---|---|
| Service BDD (service work-package spec; output-standard document categories) | `enterprise_architect` | PR-DIAG-04 (PR-ARCH-07 step 4) | `bdd-delivery` | A capability has no service contract, or a service needs its BDD before delivery, after the capability/service model is approved | `cards.spec_put` / `cards.spec_get`; `422 work_package_scenarios_missing` / `422 work_package_dor_unmet`; PR contract and scenario-attest; PR-ARCH-07 contract approval |
| Delivery-item BDD (unit issue / card work-package spec) | Authoring role of the unit/card (a seeded job key; e.g. `solution_architect`, `product_owner` for a card spec) | PR-DIAG-04 | `bdd-delivery` | Every delivery unit issue and card work-package spec; a diagram or artefact is reviewable only with its BDD acceptance scenarios authored | `cards.spec_put` / `cards.spec_get`; `422 work_package_scenarios_missing` / `422 work_package_dor_unmet` / `422 work_package_evidence_unmet`; PR contract (`pr_contract.py`) and scenario-attest (`scenario_attest.py`) |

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
