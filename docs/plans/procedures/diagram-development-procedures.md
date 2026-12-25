---
document: procedures/diagram-development-procedures
version: 1
status: draft — authored 2026-12-22; none is published; no live procedure, artefact, model publication, BDD execution or approval row is written
owner: enterprise-architect (proposed seat; the Board/owner approves)
reviewer: Board
review_date: 2027-01-15
category: procedure-draft
related_project: T16, T17, T9, T10
decision: owner direction 2026-12-22; DECISION-REGISTER.md R-15
rationale: standardise diagram and BDD authoring — which seeded diagram or BDD artefact is created when, by which role, through which modelling skill and through which gates across ArchiMate 3.2, UML 2.5.1, BPMN 2.0 and BDD delivery-item artefacts.
---

# Diagram development procedures and authoring matrix — drafts

This pack binds the seeded diagram types and the BDD acceptance artefacts to their authoring
lifecycle. It sits beside the two architecture capability packs —
[`line-management-architecture-procedures.md`](line-management-architecture-procedures.md) (LMA-AS-1)
and [`change-management-architecture-procedures.md`](change-management-architecture-procedures.md)
(CMA-AS-1) — and the fourteen `PR-ARCH-01…14` procedure drafts in
[`architecture-and-pm-procedures.md`](architecture-and-pm-procedures.md). The roles are defined in
[`../architecture/architecture-roles-and-capabilities.md`](../architecture/architecture-roles-and-capabilities.md)
and the mandatory artefact metadata in
[`../architecture/preliminary/artifact-taxonomy-and-metadata.md`](../architecture/preliminary/artifact-taxonomy-and-metadata.md).
It adds four diagram/BDD procedures `PR-DIAG-01…04`; none is a published procedure row.

**Authority.** The seeded standard is `seed_standard_tx` in
`crates/store/src/architecture.rs` (64 `artifact_type` rows; 39 `diagram` rows). The modelling
skills are `.claude/skills/archimate-modeller/SKILL.md`,
`.claude/skills/uml-modeller/SKILL.md`, `.claude/skills/bpmn-modeller/SKILL.md` and
`.claude/skills/bdd-delivery/SKILL.md`; the profiles are `crates/domain/src/profile/archimate.rs`,
`uml.rs` and `bpmn.rs`; the actions are declared in `crates/actions/src/`.

**Namespace note.** The categories listed in LMA-AS-1 / CMA-AS-1 (`seed/output-standard.json`,
93 document categories such as `phase-b`, `work-package-spec`, `definition-of-done`) are the
**output-standard document-category namespace**. They are a different namespace from the seeded
`artifact_type` rows (`seed_standard_tx`, 64 rows: `catalog`, `matrix`, `diagram`,
`principles_catalog`). A diagram row's `Seeded key` is an `artifact_type.key`, not an
output-standard category; no new `artifact_type` row is created by this pack.

## 1. Diagram and BDD authoring matrix

One row per seeded `diagram` key (all 39 from `seed_standard_tx`) and one row per BDD artefact
family. `Lead role` names the accountable role key from `seed/organisation.json`; the skills are
the four modelling/BDD skills; the procedures are `PR-DIAG-01…04` below.

| Family | Seeded key | Name | Seeded phase/plateau + mandatory? | When (trigger) | Lead role | Skill | Procedure | Gate |
|---|---|---|---|---|---|---|---|---|
| ArchiMate 3.2 | `principle_derivation` | Principle Derivation Diagram | preliminary/psa, mandatory | Preliminary phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement | `enterprise_architect` (handoff to `strategic_architect` for Motivation/Strategy views) | `archimate-modeller` | PR-DIAG-01 | mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `principle_realization` | Principle Realization Diagram | preliminary/psa, mandatory | Preliminary phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement | `enterprise_architect` (handoff to `strategic_architect` for Motivation/Strategy views) | `archimate-modeller` | PR-DIAG-01 | mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `solution_concept` | Solution Concept Diagram | a/psa, mandatory | Phase A phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `business_capability_map` | Business Capability Map | b/hld, mandatory | Phase B phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement | `enterprise_architect` (handoff to `strategic_architect` for Strategy views) | `archimate-modeller` | PR-DIAG-01 | mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `business_footprint` | Business Footprint Diagram | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `functional_decomposition` | Functional Decomposition Diagram | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `value_stream_stages` | Value Stream Stages Diagram | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` (handoff to `strategic_architect` for Strategy views) | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `conceptual_data` | Conceptual Data Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `logical_data` | Logical Data Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `data_dissemination` | Data Dissemination Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `application_communication` | Application Communication Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `process_application_realization` | Process/Application Realization Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `application_migration` | Application Migration Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `software_distribution` | Software Distribution Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `platform_decomposition` | Platform Decomposition Diagram | d/hld, optional | tenant profile names the key at d/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `processing` | Processing Diagram | d/hld, optional | tenant profile names the key at d/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `environments_locations` | Environments and Locations Diagram | d/hld, optional | tenant profile names the key at d/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `project_context_diagram` | Project Context Diagram | e/hld, mandatory | Phase E phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `benefits_diagram` | Benefits Diagram | e/hld, mandatory | Phase E phase-advance mandatory set (PR-ARCH-13) or a tenant profile requirement | `enterprise_architect` (handoff to `strategic_architect` for Strategy views) | `archimate-modeller` | PR-DIAG-01 | mandatory key blocks `architecture.phases_advance`; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `organization` | Organization | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `business_process_cooperation` | Business Process Cooperation | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `product` | Product | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `application_cooperation` | Application Cooperation | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `application_structure` | Application Structure | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `application_usage` | Application Usage | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `service_realization` | Service Realization | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `physical` | Physical | d/hld, optional | tenant profile names the key at d/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `requirements_realization` | Requirements Realization | a/psa, optional | tenant profile names the key at a/psa, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` (handoff to `strategic_architect` for Motivation/Strategy views) | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `strategy` | Strategy | a/psa, optional | tenant profile names the key at a/psa, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` (handoff to `strategic_architect` for Strategy views) | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `outcome_realization` | Outcome Realization | a/psa, optional | tenant profile names the key at a/psa, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` (handoff to `strategic_architect` for Strategy views) | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `resource` | Resource Map | a/psa, optional | tenant profile names the key at a/psa, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` (handoff to `strategic_architect` for Strategy views) | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| ArchiMate 3.2 | `layered` | Layered | preliminary/psa, optional | tenant profile names the key at preliminary/psa, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `archimate-modeller` | PR-DIAG-01 | gates only when the tenant profile names it; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; profile/matrix legality; render `graph_hash` = publish `content_hash` |
| UML 2.5.1 | `business_use_case` | Business Use Case Diagram | b/hld, optional | tenant profile names the key at b/hld, or the project register unit notation determination requires it (gates only when named) | `enterprise_architect` | `uml-modeller` | PR-DIAG-02 | gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| UML 2.5.1 | `application_use_case` | Application Use Case Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `solution_architect` (with `system_architect` where a system's architecture) | `uml-modeller` | PR-DIAG-02 | gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| UML 2.5.1 | `class_diagram` | Class Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `solution_architect` (with `system_architect` where a system's architecture) | `uml-modeller` | PR-DIAG-02 | gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| UML 2.5.1 | `sequence_diagram` | Sequence Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `solution_architect` (with `system_architect` where a system's architecture) | `uml-modeller` | PR-DIAG-02 | gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| UML 2.5.1 | `component_diagram` | Component Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `solution_architect` (with `system_architect` where a system's architecture) | `uml-modeller` | PR-DIAG-02 | gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| UML 2.5.1 | `package_diagram` | Package Diagram | c/hld, optional | tenant profile names the key at c/hld, or the project register unit notation determination requires it (gates only when named) | `solution_architect` (with `system_architect` where a system's architecture) | `uml-modeller` | PR-DIAG-02 | gates only when the tenant profile names it; `uml_diagram` `meta.diagram_kind` one of eight families; endpoint rules; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| BPMN 2.0 | `process_flow` | Process Flow Diagram | b/hld, optional | tenant profile names the key at b/hld, or a programme/tranche or project delivery process needs its procedure route (gates only when named) | `programme_architect` (programme/tranche; `solution_architect` for a project delivery process) | `bpmn-modeller` | PR-DIAG-03 | gates only when the tenant profile names it; human review gate (`procedures.review_source` / `approvals.decide` on the procedure route); BPMN flow legality rules and XSD/semantic validation; `architecture_artifact_model_stale`; approval `architecture.artifacts_approve` (a distinct approver is enforced: the author is refused as approver with `409 requester_is_approver`; a legacy NULL-author row is allowed through); `document_id` + `meta.viewpoint`; render `graph_hash` = publish `content_hash` |
| BDD | — (not a seeded artifact_type; document categories in `seed/output-standard.json`) | Service BDD — service work-package spec | n/a (BDD) | a capability has no service contract, or a service needs its BDD before delivery (PR-ARCH-07 step 4), after the capability/service model is approved | `enterprise_architect` | `bdd-delivery` | PR-DIAG-04 | `cards.spec_put` / `cards.spec_get`; `422 work_package_scenarios_missing` / `422 work_package_dor_unmet`; PR contract and scenario-attest; contract approval (PR-ARCH-07) |
| BDD | — (not a seeded artifact_type; document categories in `seed/output-standard.json`) | Delivery-item BDD — unit issue / card work-package spec | n/a (BDD) | every delivery unit issue and card work-package spec; an artefact/diagram is reviewable only with its BDD acceptance scenarios authored (ordering rule) | authoring role of the unit/card (a seeded job key; e.g. `solution_architect`) | `bdd-delivery` | PR-DIAG-04 | `cards.spec_put` / `cards.spec_get`; `422 work_package_scenarios_missing` / `422 work_package_dor_unmet` / `422 work_package_evidence_unmet`; PR contract and scenario-attest |

### Unseeded strategy-architect keys — not diagrams

The `archimate-modeller` skill's "Viewpoints — strategy-architect keys" table names three keys
that are **not** seeded diagram types. They are recorded here as Matrix/Catalog facts; no
`artifact_type` row is invented for them.

| Key | Seeded fact | Kind | Authoring route |
|---|---|---|---|
| `stakeholder_map` | seeded at a/psa, mandatory | **matrix** (not diagram) | `standards-author` entries route (`architecture.artifacts_create` with entries, two axes, `document_id` or `contract_id`) |
| `driver_goal_objective` | seeded at a/psa, mandatory | **catalog** (not diagram) | `standards-author` entries route (`architecture.artifacts_create` with entries, `document_id` or `contract_id`) |
| `value_stream_map` | **not seeded** — no `artifact_type` row exists | none | no artifact_type is invented; the seeded value-stream diagram key is `value_stream_stages` (ArchiMate 3.2, b/hld, optional) in the matrix above |

## 2. Diagram authoring procedures

### PR-DIAG-01 — ArchiMate 3.2 diagram authoring

- **Lead seat:** `enterprise_architect` (Motivation/Strategy views may be handed to
  `strategic_architect`; see Handoffs). **Approver:** a distinct approver / the Architecture Board.
- **Skill:** `archimate-modeller`.
- **Trigger:** a seeded ArchiMate 3.2 diagram key is required by the phase-advance mandatory set
  (`architecture.phases_advance`, PR-ARCH-13), by the tenant profile's
  `artifact_requirements`, or by the project register unit notation determination.
- **Seeded keys covered (32):** `principle_derivation`, `principle_realization`, `solution_concept`,
  `business_capability_map`, `business_footprint`, `functional_decomposition`,
  `value_stream_stages`, `conceptual_data`, `logical_data`, `data_dissemination`,
  `application_communication`, `process_application_realization`, `application_migration`,
  `software_distribution`, `platform_decomposition`, `processing`, `environments_locations`,
  `project_context_diagram`, `benefits_diagram`, `organization`, `business_process_cooperation`,
  `product`, `application_cooperation`, `application_structure`, `application_usage`,
  `service_realization`, `physical`, `requirements_realization`, `strategy`,
  `outcome_realization`, `resource`, `layered`.

**Steps — the one authoritative lifecycle.**

1. **Resolve the demand.** `architecture.profile_get`; choose the `standard[]` row for the
   project's phase and plateau whose `key` is the diagram key; copy its `artifact_type_id`,
   `phase_code`, `plateau` and `artifact_kind="diagram"`. The profile's `artifact_requirements` is
   the mandatory set, not the allowed set: a non-mandatory row is usable, a row at another
   phase/plateau is not. Refuse a key absent from the standard, a phase mismatch, or a
   `catalog`/`matrix` kind.
2. **Reuse or create the model.** `models.list` for the project; reuse the ArchiMate model whose
   `meta.phase_code`/`meta.plateau` match, else `models.create` with `language="archimate"`,
   `language_version="3.2"`, `project_id` and `meta={artifact_type_key, phase_code, plateau}`.
3. **Author the graph.** `model_elements.create` and `model_relationships.create` with only the
   profile's 61 element kinds and 11 relationship kinds; every edge must be legal under the
   `conveyor-archimate-3.2-v1` registry matrix (direction is the edge's meaning:
   realizer → realized).
4. **Create the view.** `model_views.create` with `kind="archimate_view"`, `meta.viewpoint` and
   `meta.metamodel="ArchiMate 3.2"`. `model_views.generate` lays out every element (overview
   only); a viewpoint places its subset with `view_objects.create` and draws its edges with
   `view_connections.create`.
5. **Validate, then wait.** `models.validate` returns the graph's `content_hash`; poll
   `models.get` (bounded, ≤60 s) until `latest_validation_run.content_hash` equals it. Stop on a
   timeout, a newer hash, or any `severity="error"` finding; never publish around a finding.
6. **Publish.** `models.publish` freezes the revision and returns `revision_id` and
   `content_hash`. A graph over the 256 KiB revision cap is split or trimmed by a deliberate
   design change, never truncated silently.
7. **Render.** `models.render` with the `view_id` and `format` `svg`/`png`/`pdf`; assert the
   returned `graph_hash` equals the publish `content_hash`. A mismatch is a post-publish edit:
   re-publish or restore, never ship the older document.
8. **Document.** `documents.create` (`category="architecture-artifact-instance"`, the matching
   content type and bytes, `meta={model_id, view_id, graph_hash, renderer_version}`), then
   `documents.request_publish` and `documents.publish` (If-Match each version); record the
   published `document_id`.
9. **Type it.** `architecture.artifacts_create` with the `artifact_type_id` for the seeded key,
   `artifact_kind="diagram"`, the published `document_id`, `entries` (one row per drawn element;
   non-empty entries is enforced at approval for `catalog`, `principles_catalog` and `matrix`, not
   for a diagram at HEAD) and `meta` carrying `meta.viewpoint`, `meta.metamodel`, `meta.model_id`,
   `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`,
   `meta.ruleset="conveyor-archimate-3.2-v1"`. The metadata fields the action accepts are
   `project_id`, `artifact_type_id`, `phase_code`, `plateau`, `title`, `change_initiative`,
   `purpose`, `stakeholders`, `scope`, `document_id`, `contract_id`, `meta` and `entries`;
   `author_id` is recorded from the acting principal, and `reviewer_id`, `reviewed_at` and the
   artefact version are set at approval.
10. **Relate.** `architecture.artifacts_link` the derivation, realization, reuse and dependency
    edges, and `trace_links.create` to the model_element (a goal is a `model_element` of kind
    `goal`) / capability / strategy ends the diagram serves.
11. **Approve (distinct approver).** `architecture.artifacts_approve` — the procedure requires a
    distinct approver (never the author; the Architecture Board or its delegated approver, AP-03
    dual control). The action records `ctx.actor_id` as `reviewer_id` and refuses the artefact's
    author as approver (`409 requester_is_approver`); a legacy row with no recorded author is
    allowed through, mirroring `architecture.contracts_approve`. An approved artefact is
    immutable; change it only by `architecture.artifacts_supersede` and re-approve.

**Gates.** The six mandatory seeded keys (`principle_derivation`, `principle_realization`,
`solution_concept`, `business_capability_map`, `project_context_diagram`, `benefits_diagram`)
block `architecture.phases_advance` (PR-ARCH-13) until approved; a model-bound artefact whose
model is stale refuses with `architecture_artifact_model_stale`; approval refuses a diagram
missing `document_id` or `meta.viewpoint` (and blank `change_initiative`/`purpose`/`stakeholders`/`scope`);
non-empty `entries` is required for `catalog`, `principles_catalog` and `matrix`, not for a
diagram; profile/matrix legality; render `graph_hash` equals publish `content_hash`; a distinct
approver is enforced by `architecture.artifacts_approve` (`409 requester_is_approver`; a legacy
NULL-author row is allowed through).

**Failure branches.**
- An out-of-profile element/relationship kind, or an edge illegal under the registry matrix:
  `models.validate` reports an error finding; no publication; return to step 3.
- A catalog/matrix key or a key absent at the project's phase/plateau: refused at step 1; never
  invent `artifact_type_id`; hand the missing type to `programme_architect`.
- A validation timeout, newer hash or error finding: stop, do not publish; fix and re-validate.
- A render `graph_hash` different from publish `content_hash`: re-publish or restore; never ship.
- A diagram without `document_id` or `meta.viewpoint` (or blank common metadata): approval
  refuses (`architecture_artifact_incomplete`). A diagram with empty `entries` is not refused at
  HEAD; non-empty entries is enforced only for `catalog`, `principles_catalog` and `matrix`.
- Self-approval: refused by `architecture.artifacts_approve` (`409 requester_is_approver`) with
  the row's status, version and reviewer unchanged (the author prepares and the distinct
  approver signs, AP-03); a legacy row with no recorded author is allowed through.
- A stale model-bound artefact: refused with `architecture_artifact_model_stale`; re-publish the
  model and refresh the artefact.

**Handoffs.**
| When | Hand to |
|---|---|
| Motivation/Strategy views (principle derivation/realization, capability map, value-stream stages, benefits) and strategy-set/campaign/benefit traces | `strategic_architect` |
| A bounded domain's baseline/target views and standards conformance | `domain_architect` |
| One system's architecture inside a delivery | `system_architect` |
| A delivery-level design option | `solution_architect` |
| Software structure/behaviour or a process flow | `uml-modeller` / `bpmn-modeller` |
| A catalog or matrix | `standards-author` |
| A decision | the distinct approver / Architecture Board |

### PR-DIAG-02 — UML 2.5.1 diagram authoring

- **Lead seats:** `enterprise_architect` for `business_use_case`; `solution_architect` for
  `application_use_case`, `class_diagram`, `sequence_diagram`, `component_diagram` and
  `package_diagram`, with `system_architect` where the diagram is a system's architecture.
- **Skill:** `uml-modeller`.
- **Trigger:** the tenant profile names a seeded UML diagram key at the project's phase/plateau,
  or the project register unit notation determination requires one.
- **Seeded keys covered (6):** `business_use_case` (b/hld, `use_case` family), `application_use_case`
  (c/hld, `use_case`), `class_diagram` (c/hld, `class`), `sequence_diagram` (c/hld, `sequence`),
  `component_diagram` (c/hld, `component`), `package_diagram` (c/hld, `package`).
- **Eight diagram families:** `class`, `package`, `component`, `use_case`, `sequence`,
  `activity`, `state_machine`, `deployment`. The view is `model_views.create` with
  `kind="uml_diagram"` and `meta.diagram_kind` one of the eight families. Timing is outside
  `conveyor-uml-2.5.1-v1` and is refused, not renamed.

**Steps — the same eleven-step lifecycle as PR-DIAG-01, with the UML language and family.**

1. **Resolve the demand.** `architecture.profile_get`; choose the seeded UML row for the project's
   phase/plateau; never invent an `artifact_type_id`.
2. **Reuse or create the model.** `models.list`; else `models.create` with `language="uml"`,
   `language_version="2.5.1"`, `project_id` and `meta={artifact_type_key, phase_code, plateau}`.
3. **Author the graph.** `model_elements.create` and `model_relationships.create` with the 25
   profile kinds and 9 relationship kinds; endpoint rules: `include`/`extend` connect
   `use_case` → `use_case`; `message` connects `lifeline` → `lifeline`; `realization` targets
   `interface` or `component`; `association`, `aggregation`, `composition`, `generalization` and
   `dependency` connect any legal pair.
4. **Create the view.** `model_views.create` with `kind="uml_diagram"` and `meta.diagram_kind`
   one of `class`, `package`, `component`, `use_case`, `sequence`, `activity`, `state_machine`,
   `deployment`; `model_views.generate` or
   `view_objects.create` / `view_connections.create` place the subset.
5. **Validate, then wait.** `models.validate`; poll `models.get` (bounded ≤60 s) for the matching
   `content_hash`; stop on timeout, newer hash or error finding.
6. **Publish.** `models.publish` (256 KiB revision cap; split or trim, never truncate).
7. **Render.** `models.render` (`svg`/`png`/`pdf`); assert `graph_hash == content_hash`.
8. **Document.** `documents.create`, `documents.request_publish`, `documents.publish`; record the
   published `document_id`.
9. **Type it.** `architecture.artifacts_create` with `artifact_type_id` for the seeded key,
   `document_id`, `entries` (one row per drawn element; non-empty entries is enforced at approval
   for catalogs and matrices, not for a diagram at HEAD), `meta.viewpoint`, `meta.diagram_kind`,
   `meta.building_block="UML 2.5.1"`, `meta.ruleset="conveyor-uml-2.5.1-v1"`, `meta.model_id`,
   `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`, and the metadata fields the action
   accepts (`project_id`, `phase_code`, `plateau`, `title`, `change_initiative`, `purpose`,
   `stakeholders`, `scope`, `contract_id`, `meta`, `entries`); `author_id` is recorded from the
   acting principal, and `reviewer_id`, `reviewed_at` and the version are set at approval.
10. **Relate.** `architecture.artifacts_link` and `trace_links.create` to the model_element /
    capability / strategy ends (a goal is a `model_element` of kind `goal`).
11. **Approve (distinct approver).** `architecture.artifacts_approve` — a distinct approver
    approves (AP-03 dual control; never self-approve): the action refuses the artefact's author
    (`409 requester_is_approver`); a legacy NULL-author row is allowed through.

**XMI interchange.** Where interchange with a UML tool is needed, `models.export_xmi` exports
the model and `models.import_xmi` (≤1 MiB) writes a **draft** revision; compare it with
`models.compare`, validate, and publish only after review.

**Gates.** The same as PR-DIAG-01: phased mandatory set via `architecture.phases_advance` when a
tenant profile names the key; `architecture_artifact_model_stale`; a distinct approver is an
AP-03 rule enforced by `architecture.artifacts_approve` (`409 requester_is_approver`; a legacy
NULL-author row is allowed through); approval refuses missing `document_id` or
`meta.viewpoint`; `meta.diagram_kind` legal family; endpoint rules;
non-empty entries only for catalogs/matrices (not a diagram at HEAD); render hash equality.

**Failure branches.**
- `meta.diagram_kind` not one of the eight families, or an out-of-profile subject: 422 refusal.
- An `include`/`extend`, `message` or `realization` edge breaking an endpoint rule: refused.
- Missing `meta.viewpoint`/`document_id` or a stale model-bound artefact: refused as in
  PR-DIAG-01. Empty entries is not refused for a diagram at HEAD; self-approval is refused by
  `architecture.artifacts_approve` (`409 requester_is_approver`).

### PR-DIAG-03 — BPMN 2.0 process_flow authoring and procedure route

- **Lead seats:** `programme_architect` for the programme/tranche procedure route;
  `solution_architect` for a project delivery process (with `system_architect` where a system's
  architecture is in scope).
- **Skill:** `bpmn-modeller`.
- **Seeded key covered:** `process_flow` (b/hld, optional; gates only when the tenant profile
  names it).
- **Trigger:** the tenant profile names `process_flow`, a programme/tranche needs its governed
  procedure, or a project delivery needs a BPMN process route.

**Two routes — use the one the demand names; when both are needed, Route B supplies the source
asset and procedure and Route A links the typed artefact to it.** Use Route A when the demand is
a typed `process_flow` diagram artefact; use Route B when a BPMN 2.0 XML process must become a
governed procedure.

#### Route A — model graph (typed `process_flow` artefact)

1. **Resolve the demand.** `architecture.profile_get`; find `process_flow` at the project's
   phase/plateau; never invent `artifact_type_id`.
2. **Reuse or create the model.** `models.list`; else `models.create` with `language="bpmn"`,
   `language_version="2.0"`, `project_id` and `meta={artifact_type_key, phase_code, plateau}`.
3. **Author the graph.** `model_elements.create` and `model_relationships.create` with the 12
   BPMN profile kinds (`task`, `sub_process`, `exclusive_gateway`, `inclusive_gateway`,
   `parallel_gateway`, `event_based_gateway`, `start_event`, `end_event`,
   `intermediate_catch_event`, `intermediate_throw_event`, `pool`, `lane`) and the 3 relationship
   kinds (`sequence_flow`, `message_flow`, `association`).
4. **Create the view.** `model_views.create` with `kind="diagram"` and `meta.diagram_kind`
   `process` or `collaboration`.
5. **Validate, then wait.** `models.validate` enforces the BPMN flow legality rules
   (`unresolved_endpoint`, `flow_endpoint_not_flow_node`, `dead_end_event`, `unreachable_node`,
   `unbounded_loop`, `duplicate_outcome_name`); poll
   `models.get` (bounded ≤60 s) for the matching `content_hash`; stop on timeout, newer hash or
   error finding. Where a BPMN 2.0 XML source is supplied, validate it with
   `scripts/ci/bpmn-validate.py` (official OMG BPMN 2.0 XSD under `vendor/bpmn20/xsd/` plus
   semantic rules; exit 0 clean / 1 findings / 2 unreadable input).
6. **Publish.** `models.publish` (256 KiB revision cap).
7. **Render.** `models.render` (`svg`/`png`/`pdf`); assert `graph_hash == content_hash`. The
   model route renders through `models.render`; the renderer draws BPMN shapes per
   `crates/render/src/svg.rs` and `crates/render/tests/bpmn.rs` (the older `bpmn-modeller`
   skill prose's renderer statement is reconciled with the renderer, 2026-12-22). Use
   `models.export_bpmn` when BPMN XML interchange is needed.
8. **Document.** `documents.create`, `documents.request_publish`, `documents.publish`; record the
   published `document_id`.
9. **Type it.** `architecture.artifacts_create` with `artifact_type_id` for `process_flow`,
   `document_id`, `entries` (one per element/step; non-empty entries is enforced at approval for
   catalogs and matrices, not for a diagram at HEAD), `meta.viewpoint`, `meta.diagram_kind`,
   `meta.model_id`, `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`,
   `meta.ruleset="conveyor-bpmn-2.0-v1"`, and the metadata fields the action accepts
   (`project_id`, `phase_code`, `plateau`, `title`, `change_initiative`, `purpose`,
   `stakeholders`, `scope`, `contract_id`, `meta`, `entries`); `author_id` is recorded from the
   acting principal, and `reviewer_id`, `reviewed_at` and the version are set at approval.
10. **Relate.** `architecture.artifacts_link` and `trace_links.create`.
11. **Approve (distinct approver).** `architecture.artifacts_approve` — a distinct approver
    approves (AP-03): the author is refused as approver (`409 requester_is_approver`; a legacy
    NULL-author row is allowed through).

#### Route B — procedure ingestion (T16 conversion)

1. **Ingest the draft.** `procedures.ingest_process` with the BPMN 2.0 XML source; the source
   lands as a `governed_asset(kind='sop_source')` and the procedure draft is returned.
2. **Validate the draft.** `procedures.validate` with the process id; a non-valid result is a
   stop.
3. **Human review gate.** `procedures.review_source` with the source asset id, approve or reject
   and a note — a person decides; the author never reviews their own source.
4. **Publish the procedure.** `procedures.publish` only after the source is approved and the
   validation is green; a converted SOP also needs the human `procedures.publish` approval via
   `approvals.request` and `approvals.decide` (the user-token/approver route), then
   `procedures.publish` with that approval. Publication freezes the procedure version; a change
   is the next draft version.
5. **Bridge to the artefact (conditional).** When the standard names `process_flow`, compose the
   Markdown step table (`documents.compose`, `documents.request_publish`, `documents.publish`)
   and create the typed `process_flow` artefact with its own procedure-route metadata, not the
   Route A model-bound metadata: `architecture.artifacts_create` with the standard row's ids,
   `artifact_kind="diagram"`, the published `document_id`, `meta={building_block:"BPMN 2.0",
   viewpoint:"process flow", renderer:"none", process_id, source_asset_id, converter_version,
   process_key}` and `entries` (one row per step, `axis_a="step:<ordinal>"`) — then
   `architecture.artifacts_link`, `trace_links.create` and approval of the artefact by a distinct
   approver (enforced: the author is refused `409 requester_is_approver`; a legacy NULL-author
   row is allowed through).

See [`architecture-and-pm-procedures.md`](architecture-and-pm-procedures.md) §4.1 for the T16
conversion route and §4.3 for the gate that stops an unreviewed procedure binding.

**Gates.** The human review gate is mandatory on Route B (`procedures.review_source` by a person;
no self-review — the action refuses `source.self_review_forbidden`; the `procedures.publish`
approval where a converted SOP is published); XSD and semantic validation via
`scripts/ci/bpmn-validate.py` where a BPMN XML source is supplied; BPMN flow legality rules in
`models.validate` on Route A; `architecture_artifact_model_stale`; a distinct approver is
enforced by `architecture.artifacts_approve` (`409 requester_is_approver`; a legacy NULL-author
row is allowed through); approval refuses missing `document_id` or `meta.viewpoint`; the phase
mandatory gate applies only if the tenant
profile names `process_flow`.

**Failure branches.**
- No `<process>`, no start event or no activity/gateway: refused by the ingest, not repaired.
- A source still in `draft` or a failed `procedures.validate`: no publish.
- Self-review or an unreviewed procedure binding: refused.
- A non-valid BPMN graph (unresolved endpoint, flow endpoint not a flow node, dead-end event,
  unreachable node, unbounded loop, duplicate outcome name): `models.validate` error; no
  publication.
- Missing `meta.viewpoint`/`document_id`: refused. Empty entries is not refused for a diagram at
  HEAD (enforced for catalogs/matrices).

### PR-DIAG-04 — BDD acceptance artefacts

- **Skill:** `bdd-delivery`.
- **Lead seats:** `enterprise_architect` for the service BDD (PR-ARCH-07 step 4); for a
  delivery-item BDD, the authoring role of the unit/card (a seeded job key named on the card,
  e.g. `solution_architect`).
- **When:** every delivery unit issue and every card work-package spec; the service BDD after the
  capability/service model is approved (PR-ARCH-07 step 4).

**The artefact.** One BDD user story (`As a <role>, I want <capability>, so that <value>`);
Gherkin `Feature`/`Scenario`/`Given`/`When`/`Then` per part; a unique space-free
`@verify=<id>` above each scenario, unique across the repository's harnesses; the six INVEST
Definition-of-Ready rows with unit-specific evidence; and a Definition of Done **derived** per
scenario (one row per scenario key with command → result → sha at the PR head). The
`bdd-delivery` skill is the canonical overlay; the authority is `docs/SPEC_V2.md` §5.8 and
`docs/plans/03-DELIVERY.md`.

**Ordering rule.** An artefact or diagram is reviewable only with its BDD acceptance scenarios
authored and its `@verify` ids bound to a `Verify` command. BDD scenarios **never replace** the
architecture artefact's own gates (profile/matrix legality, model validation, render hash,
distinct-approver approval by procedure (AP-03), phase gate).

**Steps.**
1. **Write the story** — one `As a …, I want …, so that …` story for the unit or service.
2. **Write the Gherkin** — one `Feature:` block per part with `Scenario:` Given/When/Then and a
   unique `@verify=<id>` on every scenario.
3. **Write the INVEST DoR** — six rows with this unit's own evidence, not the template's
   restatement.
4. **Bind the acceptance** — every `@verify` id has a `Verify:` command or `path::test`, and the
   derived Definition of Done has one row per scenario.
5. **Persist the spec** — `cards.spec_put` for a card work-package spec, then read it back with
   `cards.spec_get` to check the Definition of Ready; for a unit issue, the issue body is the
   work package (`board.py --contract/--dor`).
6. **Relate to architecture** — `trace_links.create` card → `model_element` / `architecture_artifact`
   where a diagram or artefact implements or is accepted by the card.
7. **Prove at the PR head** — the PR contract gate (`pr_contract.py`) and the scenario-attest
   gate (`scenario_attest.py`) verify the `@verify` ids were executed at the PR head; an
   unfilled, skipped or absent node refuses.

**Gates and refusal codes.** `cards.spec_put` / `cards.spec_get`; `422
work_package_scenarios_missing` (a scenario has no `@verify`); `422 work_package_dor_unmet`
(the INVEST Definition of Ready is unmet); `422 work_package_evidence_unmet` (a card is not
done while any scenario is unverified); the PR contract gate (`pr_contract.py`) and the
scenario-attest gate (`scenario_attest.py`); PR-ARCH-07 contract approval for the service BDD.

**Failure branches.**
- No story, a missing scenario or an unbound `@verify`: `cards.spec_put` refuses
  `422 work_package_scenarios_missing`.
- INVEST rows restating the template or lacking evidence: `422 work_package_dor_unmet`.
- A done claim with an unverified scenario: `422 work_package_evidence_unmet`.
- A DoD row whose `Verify:` differs from the issue's declared command: refused as
  `unit_scenario_rewritten`; an unexecuted id is refused as `unit_scenario_unverified`.

## 3. Gherkin acceptance

```gherkin
Feature: Diagram and BDD authoring procedures assign every artefact to a family, role, skill and gate

  @verify=DIAG.1
  Scenario: Every seeded diagram key is assigned once in the authoring matrix
    Given the 64 seeded artifact_type rows and their 39 diagram keys
    When the diagram and BDD authoring matrix is read
    Then each of the 39 seeded diagram keys appears exactly once with its family and one of the three modeller skills, and no key is missing or extra

  @verify=DIAG.2
  Scenario: Every matrix row names a trigger, a seeded lead role, a procedure and a skill
    Given the matrix rows and the seeded organisation jobs
    When each row and the PR-DIAG-01 lifecycle are read
    Then every row has a non-empty trigger, a lead role in seed/organisation.json, a PR-DIAG procedure and a skill, and PR-DIAG-01 names the 11 ordered lifecycle actions and gates

  @verify=DIAG.3
  Scenario: PR-DIAG-02 covers the six seeded UML keys and eight diagram families
    Given the UML 2.5.1 diagram procedure and the UML profile
    When its keys, families and actions are read
    Then it names business_use_case, application_use_case, class_diagram, sequence_diagram, component_diagram and package_diagram, all eight families and the validate, publish, export_xmi and import_xmi actions

  @verify=DIAG.4
  Scenario: PR-DIAG-03 names both BPMN routes and the human review gate
    Given the BPMN 2.0 process_flow procedure
    When the model route and the procedure ingestion route are read
    Then process_flow, models.create, models.validate, procedures.ingest_process, procedures.publish and the human review gate are named

  @verify=DIAG.5
  Scenario: PR-DIAG-04 binds BDD acceptance artefacts and their ordering rule
    Given the BDD acceptance procedure
    When its skill, artefacts, actions and ordering rule are read
    Then bdd-delivery, the @verify and DoD pieces, cards.spec_put, cards.spec_get, trace_links.create and the ordering rule that BDD never replaces the artefact's own gates are named

  @verify=DIAG.6
  Scenario: A tampered matrix or acceptance block is refused
    Given a tampered copy of the procedure document
    When a key row is removed, a role is blanked, a verify id is dropped or duplicated, or a skill is unknown
    Then each check fails closed with a named error
```

Verify: `bash scripts/ci/tests/diagram_development_process.sh DIAG.1` — DIAG.1 every seeded diagram key assigned once.
Verify: `bash scripts/ci/tests/diagram_development_process.sh DIAG.2` — DIAG.2 matrix rows and PR-DIAG-01 lifecycle.
Verify: `bash scripts/ci/tests/diagram_development_process.sh DIAG.3` — DIAG.3 PR-DIAG-02 UML keys, families and XMI actions.
Verify: `bash scripts/ci/tests/diagram_development_process.sh DIAG.4` — DIAG.4 PR-DIAG-03 both BPMN routes and human review gate.
Verify: `bash scripts/ci/tests/diagram_development_process.sh DIAG.5` — DIAG.5 PR-DIAG-04 BDD artefacts, gates and ordering rule.
Verify: `bash scripts/ci/tests/diagram_development_process.sh DIAG.6` — DIAG.6 tampered matrix/acceptance refused.

## 4. What this does not claim

- **Drafts, not published procedure rows.** `PR-DIAG-01…04` are drafts; no `procedures.publish`
  row, owner row or approval row is written, and no live artefact, model publication, BDD
  execution or approval is claimed.
- **No new `artifact_type` rows.** The 64 seeded rows (39 diagrams) are existing `seed_standard_tx`
  rows; this pack adds none. `stakeholder_map` and `driver_goal_objective` are seeded matrix and
  catalog rows, and `value_stream_map` is not seeded — no type is invented for it.
- **Namespace.** The LMA-AS-1 / CMA-AS-1 `output-standard` categories are document categories,
  a different namespace from the seeded `artifact_type` rows.
- **BPMN renderer.** The model route renders through `models.render`; the older `bpmn-modeller`
  skill text with the renderer was reconciled on 2026-12-22 (the skill now states the shared
  renderer and no stale "missing renderer" claim remains).
- **No live database or network.** All gates and lifecycles are described as they are declared in
  the code and skills; no live invocation, database row or CI run is claimed by this document.
