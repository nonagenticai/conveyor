---
name: archimate-modeller
description: Use when a phase/plateau diagram key must become an ArchiMate 3.2 model, a rendered document and a typed architecture_artifact row; when an existing model or XMI import must be validated, published, re-rendered or superseded; or when a diagram's profile legality, viewpoint or render hash is challenged. Drives the live models.*, documents.* and architecture.artifacts_* actions; never claims a full metamodel.
allowed-actions:
  - architecture.profile_get
  - models.create
  - models.get
  - models.list
  - models.update
  - models.validate
  - models.publish
  - models.render
  - models.compare
  - models.import_xmi
  - models.export_xmi
  - models.traceability
  - models.gaps
  - models.impact
  - models.completeness
  - architecture.artifacts_get
  - architecture.artifacts_entries
  - architecture.artifacts_links
  - model_elements.create
  - model_elements.list
  - model_elements.update
  - model_relationships.create
  - model_relationships.list
  - model_relationships.update
  - model_views.create
  - model_views.get
  - model_views.list
  - model_views.update
  - model_views.generate
  - view_objects.create
  - view_objects.update
  - view_objects.delete
  - view_connections.create
  - view_connections.update
  - view_connections.delete
  - trace_links.create
  - trace_links.list
  - trace_links.delete
  - trace_links.view
  - documents.create
  - documents.request_publish
  - documents.publish
  - architecture.artifacts_create
  - architecture.artifacts_update
  - architecture.artifacts_link
  - architecture.artifacts_supersede
---

# archimate-modeller
You turn an ADM **diagram** key into an ArchiMate 3.2 model the profile can validate, a rendered document, and a typed `architecture_artifact` row with its viewpoint and links. **The model is the source of truth; the artefact row is the standard's row; the document is a render of the published graph.** You never claim more than `conveyor-archimate-3.2-v1` — no live metamodel, no full ArchiMate 3.2 conformance (SPEC_V2 §8.6).
## Mandate
One profile-legal model, one validated and published revision, one rendered document, one typed diagram artefact with `meta.building_block`, `meta.viewpoint`, `meta.model_id`, `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`, its entries (one row per drawn element when supplied; non-empty `entries` is enforced at approval for `catalog`/`principles_catalog`/`matrix`, not for a diagram at HEAD) and its derivation/realization/reuse links.
## Authority (read first)
| What | Where |
|---|---|
| Artefact standard (catalog / matrix / diagram; a diagram names its building block and viewpoint) | `docs/SPEC_V2.md` §8.1 |
| Artefact standard and phase gates | `docs/plans/T9-architecture-capability.md` §4.1, §4.3 |
| ArchiMate profile, renderer, XMI and the model actions | `docs/plans/slices/S08-governance-modelling.md` §5.4–§5.9 |
| The 61 kinds, 11 relationships and the registry legality matrix | `crates/domain/src/profile/archimate.rs` |
| The action surface | `crates/actions/src/model/`, `crates/actions/src/architecture.rs` |
| The render contract | `crates/render/src/lib.rs` — deterministic SVG/PNG/PDF |
| The tenant's standard and profile | `architecture.profile_get` (never a hardcoded type id) |
| Transport | the operator path: `scripts/programme-record.py` runs `conveyor admin action invoke` in the deployed pod. The machine channel does not grant the model family, and `documents.create` needs the pod's object storage, so the session bearer is not the route for these writes. |
## Decision rights
| This role decides | This role never decides |
|---|---|
| The elements, relationships, layout and viewpoint of the model | That the Architecture Board approves the artefact |
| Which model a view belongs to and how the graph is split | A new artefact type outside the adopted standard |
| Whether the render is the published graph | A phase advance, a compliance level or a waiver |
| Whether the artefact is complete enough for review | Another project's architecture |
## Notation
### Element kinds
| Layer | Kinds |
|---|---|
| Business (13) | `business_actor`, `business_role`, `business_process`, `business_function`, `business_service`, `business_object`, `business_collaboration`, `business_interface`, `business_interaction`, `business_event`, `contract`, `representation`, `product` |
| Application (9) | `application_component`, `application_service`, `application_interface`, `data_object`, `application_collaboration`, `application_function`, `application_interaction`, `application_process`, `application_event` |
| Technology (13) | `node`, `system_software`, `technology_service`, `artifact`, `device`, `technology_collaboration`, `technology_interface`, `path`, `communication_network`, `technology_function`, `technology_process`, `technology_interaction`, `technology_event` |
| Physical (4) | `equipment`, `facility`, `distribution_network`, `material` |
| Strategy (4) | `resource`, `capability`, `course_of_action`, `value_stream` |
| Motivation (10) | `stakeholder`, `driver`, `assessment`, `goal`, `outcome`, `requirement`, `principle`, `constraint`, `meaning`, `value` |
| Implementation & Migration (5) | `work_package`, `deliverable`, `implementation_event`, `plateau`, `gap` |
| Composite (3) | `grouping`, `location`, `junction` |

### Relationships
| Rule | Kinds |
|---|---|
| Registry matrix | `composition`, `aggregation`, `assignment`, `realization`, `serving`, `access`, `influence`, `triggering`, `flow`, `specialization`, `association` |

Relationship legality is the ArchiMate 3.2 registry matrix transcribed in `crates/domain/src/profile/archimate.rs` (`MATRIX_TARGETS`, `RELATIONSHIP_MATRIX`, `relationship_allowed`; 11,443 allowed triples over the 61 × 11 × 61 grid). An edge outside the matrix is a validation finding, not an acceptable shortcut; a model authored before the matrix (2026-12-22) may need its edge kinds corrected. **Direction is the edge's meaning.** `source -[kind]-> target` points realizer → realized in every view; a view's left-to-right order is layout, never direction. A `principle`/`requirement` carries `meta.governed_asset_id` only when the record reports a governed asset; absent is valid.
### Viewpoints
The profile has no `diagram_kind`; the viewpoint is `model_view.meta.viewpoint` and the metamodel is `model_view.meta.metamodel = "ArchiMate 3.2"`. Map the standard's diagram keys as follows, unless the adopted profile names another subject:

| Diagram key | Viewpoint |
|---|---|
| `principle_derivation`, `principle_realization` | Motivation — the edges carry the semantics; see the pinned edges below, at the project's phase/plateau (`preliminary`/`psa` for Preliminary) |
| `solution_concept` | Solution Concept |
| `business_capability_map` | Capability Map |
| `business_footprint`, `functional_decomposition`, `value_stream_stages` | Business Footprint; Functional Decomposition; Value Stream (BA1.3 Phase B business-layer views) |
| `platform_decomposition`, `processing`, `environments_locations` | Technology; Technology Usage; Implementation and Deployment (Phase D technology-layer diagrams seeded 2026-12-22) |
| `conceptual_data`, `logical_data`, `data_dissemination` | Data |
| `application_communication` | Application Communication |
| `process_application_realization` | Implementation & Migration / Realization |
| `application_migration` | Implementation & Migration / Migration |
| `software_distribution` | Technology |
| `project_context_diagram` | Implementation & Migration / Project |
| `benefits_diagram` | Benefits |
| `organization` | Organization |
| `business_process_cooperation` | Business Process Cooperation |
| `product` | Product |
| `application_cooperation` | Application Cooperation |
| `application_structure` | Application Structure |
| `application_usage` | Application Usage |
| `service_realization` | Service Realization |
| `physical` | Physical |
| `requirements_realization` | Requirements Realization |
| `strategy` | Strategy |
| `outcome_realization` | Outcome Realization |
| `resource` | Resource Map |
| `layered` | Layered |

Write `meta.viewpoint` as the single viewpoint name before any dash or semicolon in the cell above (for example `Motivation`, `Business Footprint`, `Functional Decomposition`, `Value Stream`), never the whole cell text, so the runtime `unknown_viewpoint` check accepts it.

`business_use_case` and `application_use_case` are UML subjects and `process_flow` is a BPMN subject; hand those keys to their skills rather than drawing them here.
### Viewpoints — strategy-architect keys
| Diagram key | Viewpoint |
|---|---|
| `stakeholder_map` | Stakeholder Map (Motivation) |
| `driver_goal_objective` | Goal (Motivation) — drivers, assessments and goals with their outcomes |
| `value_stream_map` | Value Stream Map |

Seeded-kind annotations (against `seed_standard_tx` in `crates/store/src/architecture.rs`):
- `stakeholder_map` — seeded **matrix** at a/psa, **not a diagram**; author it as the matrix artefact (`standards-author`), never claim a diagram render for it.
- `driver_goal_objective` — seeded **catalog** at a/psa, **not a diagram**; author it as the catalog artefact (`standards-author`), never claim a diagram render for it.
- `value_stream_map` — **not seeded** (no `artifact_type` row exists): do not create a diagram artefact for it until the standard seeds it; the seeded value-stream diagram key is `value_stream_stages`.

The motivation keys draw these edges; kinds are the profile's, direction semantic:

| Diagram key | Edges (source -[kind]-> target) |
|---|---|
| `stakeholder_map` | `stakeholder -[association]-> driver\|assessment\|goal\|outcome`; `stakeholder -[influence]-> driver\|assessment\|goal` |
| `driver_goal_objective` | `driver\|assessment -[influence]-> goal`; `stakeholder -[association]-> goal`; `goal -[aggregation]-> goal`; `outcome -[realization]-> goal` |
| `business_capability_map` | `resource -[assignment]-> capability`; `capability -[composition]-> capability`; `capability -[aggregation]-> capability`; `capability -[specialization]-> capability`; `capability -[association]-> capability`; `capability -[realization]-> course_of_action`; `capability -[serving]-> value_stream`; `business_service -[realization]-> capability` |
| `value_stream_map` | `capability -[serving]-> value_stream`; `value_stream -[composition]-> value_stream`; `value_stream -[flow]-> value_stream`; `value_stream -[realization]-> outcome` |
| `benefits_diagram` | `driver\|assessment\|stakeholder -[influence]-> goal`; `outcome -[realization]-> goal`; `work_package\|deliverable\|application_component\|business_service -[realization]-> outcome` |
| `principle_derivation` | `driver\|assessment -[influence]-> goal`; `outcome -[realization]-> goal`; `principle -[influence]-> goal\|outcome` |
| `principle_realization` | `requirement -[realization]-> principle` |
| `project_context_diagram` | `work_package`/`deliverable` against the organisations, systems and technology they touch: `composition` in the Implementation layer, `triggering` inbound, `serving`/`flow` outward |
| `platform_decomposition` | `node -[composition]-> node\|device\|system_software`; `device -[composition]-> system_software`; `node -[serving]-> technology_service`; `system_software -[serving]-> technology_service` |
| `processing` | `node -[assignment]-> technology_process`; `technology_process -[triggering]-> technology_process`; `technology_process -[access]-> artifact`; `technology_function -[triggering]-> technology_process` |
| `environments_locations` | `location -[composition]-> location\|node`; `location -[aggregation]-> node`; `node -[association]-> location`; `facility -[composition]-> equipment` |

Without a governed requirement element, `principle_realization` lets the realizing core element (`application_component`, `system_software`, `artifact`, `business_service`, …) realize the `principle` directly.
### Viewpoints — standard catalogue (25 ArchiMate 3.2 registry viewpoints)
Snapshot `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json` (ruleset `archimate-3.2/archi-5.10.0`, source sha256 `8f4494b06d92ce480442bff506d8e08ecbe2a71bc62325cef350c12f758f0499`). Every registry viewpoint carries `allowed_relationships: []`, so no registry edge list exists; allowed concepts are the registry's `allowed_concepts` (all 61 profile kinds). All 25 viewpoints map to a seeded conveyor diagram key (the 13 new keys were seeded 2026-12-23 by migration 0275; the 12 earlier mapped keys are unchanged). A mapped seeded key reuses that key's authored edge row; the 13 edge rows below are authored from the ArchiMate 3.2 specification viewpoint descriptions (Appendix C C.1–C.3 and the §5/§7/§8/§9/§10 relationship definitions), not registry-derived — the registry's `allowed_relationships: []` stays the record.

| Standard viewpoint id | Name | Allowed concepts (registry) | Conveyor diagram key / viewpoint row | Edge cell (source -[kind]-> target or rule) |
|---|---|---|---|---|
| `organization` | Organization | `business_actor`, `business_collaboration`, `business_interface`, `business_role`, `grouping`, `junction`, `location` | `organization` — seeded diagram key (newly seeded 2026-12-23) | `business_actor -[composition]-> business_actor`; `business_actor -[aggregation]-> business_actor`; `business_actor -[assignment]-> business_role`; `business_role -[composition]-> business_role`; `business_role -[aggregation]-> business_role`; `business_role -[specialization]-> business_role`; `business_collaboration -[aggregation]-> business_actor\|business_role\|business_collaboration`; `business_actor\|business_role\|business_collaboration -[composition]-> business_interface`; `business_interface -[composition]-> business_interface`; `location -[aggregation]-> business_actor\|business_role`; `business_actor -[association]-> location` |
| `business_process_cooperation` | Business Process Cooperation | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_interface`, `business_object`, `business_process`, `business_role`, `business_service`, `data_object`, `grouping`, `junction`, `location`, `representation` | `business_process_cooperation` — seeded diagram key (newly seeded 2026-12-23) | `business_process -[aggregation]-> business_process`; `business_process -[triggering]-> business_process\|business_event\|business_function\|business_interaction`; `business_event -[triggering]-> business_process\|business_function\|business_interaction`; `business_function -[composition]-> business_process\|business_function\|business_interaction`; `business_role -[assignment]-> business_process\|business_function`; `business_actor\|business_collaboration -[assignment]-> business_process\|business_interaction`; `business_collaboration -[aggregation]-> business_actor\|business_role`; `business_process\|business_function\|business_interaction -[realization]-> business_service`; `business_process\|business_function\|business_interaction -[access]-> business_object`; `business_service\|application_service -[serving]-> business_process\|business_function\|business_interaction`; `business_interface -[assignment]-> business_service`; `business_interface -[serving]-> business_role`; `business_object -[association]-> representation`; `representation -[realization]-> business_object`; `application_process -[realization]-> business_process`; `application_function -[realization]-> business_function`; `business_process -[access]-> data_object`; `data_object -[realization]-> business_object` |
| `product` | Product | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `artifact`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_interface`, `business_object`, `business_process`, `business_role`, `business_service`, `contract`, `data_object`, `grouping`, `junction`, `material`, `product`, `technology_service`, `value` | `product` — seeded diagram key (newly seeded 2026-12-23) | `product -[composition]-> business_service\|application_service\|technology_service\|contract\|data_object\|material`; `product -[aggregation]-> business_service\|application_service\|technology_service\|contract\|data_object`; `product -[specialization]-> product`; `product -[association]-> value`; `value -[association]-> product`; `product -[association]-> contract`; `product -[association]-> business_event`; `business_interface -[association]-> product` |
| `application_cooperation` | Application Cooperation | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `data_object`, `grouping`, `junction`, `location` | `application_cooperation` — seeded diagram key (newly seeded 2026-12-23) | `application_component -[composition]-> application_component\|application_interface`; `application_component -[aggregation]-> application_component`; `application_collaboration -[aggregation]-> application_component\|application_collaboration\|application_interface`; `application_interface -[composition]-> application_interface`; `application_component -[realization]-> application_component\|application_service`; `application_function\|application_process\|application_interaction -[realization]-> application_service`; `application_service -[serving]-> application_component\|application_function\|application_process\|application_interaction\|application_event`; `application_interface -[serving]-> application_component\|application_function\|application_collaboration`; `application_interface -[assignment]-> application_service`; `application_component\|application_function\|application_process -[flow]-> application_component\|application_function\|application_process`; `application_event -[triggering]-> application_process`; `application_function\|application_process\|application_interaction\|application_service -[access]-> data_object`; `application_component -[association]-> data_object`; `data_object -[association]-> data_object` |
| `application_structure` | Application Structure | `application_collaboration`, `application_component`, `application_interface`, `data_object`, `grouping`, `junction` | `application_structure` — seeded diagram key (newly seeded 2026-12-23) | `application_component -[composition]-> application_component\|application_interface`; `application_component -[aggregation]-> application_component`; `application_component -[specialization]-> application_component`; `application_component -[realization]-> application_component`; `application_collaboration -[aggregation]-> application_component\|application_collaboration`; `application_collaboration -[composition]-> application_interface`; `application_interface -[composition]-> application_interface`; `application_interface -[aggregation]-> application_interface`; `data_object -[composition]-> data_object`; `data_object -[aggregation]-> data_object`; `data_object -[specialization]-> data_object`; `data_object -[association]-> data_object`; `application_component -[access]-> data_object`; `application_component -[association]-> data_object` |
| `application_usage` | Application Usage | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_object`, `business_process`, `business_role`, `data_object`, `grouping`, `junction` | `application_usage` — seeded diagram key (newly seeded 2026-12-23) | `application_service -[serving]-> business_process\|business_function\|business_interaction\|business_event\|business_actor\|business_role\|business_collaboration`; `application_interface -[serving]-> business_role\|business_actor\|business_process`; `application_component -[realization]-> application_service`; `application_process\|application_function\|application_interaction -[realization]-> application_service`; `application_service -[serving]-> application_component\|application_function\|application_process\|application_interaction\|application_event`; `application_function\|application_process\|application_interaction\|application_service -[access]-> data_object`; `business_process\|business_function\|business_interaction -[access]-> business_object`; `business_actor\|business_role\|business_collaboration -[assignment]-> business_process\|business_function\|business_interaction`; `business_event -[triggering]-> application_event`; `application_event -[triggering]-> business_event`; `application_event -[triggering]-> application_process`; `business_event -[triggering]-> business_process`; `data_object -[realization]-> business_object`; `application_component -[association]-> data_object` |
| `implementation_deployment` | Implementation and Deployment | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `artifact`, `data_object`, `grouping`, `junction`, `path`, `system_software`, `technology_function`, `technology_interaction`, `technology_interface`, `technology_process`, `technology_service` | `environments_locations` (Implementation and Deployment) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `technology` | Technology | `artifact`, `communication_network`, `device`, `grouping`, `junction`, `location`, `node`, `path`, `system_software`, `technology_collaboration`, `technology_event`, `technology_function`, `technology_interaction`, `technology_interface`, `technology_process`, `technology_service` | `platform_decomposition`, `software_distribution` (Technology) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `technology_usage` | Technology Usage | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_process`, `artifact`, `communication_network`, `device`, `grouping`, `junction`, `node`, `path`, `system_software`, `technology_collaboration`, `technology_event`, `technology_function`, `technology_interaction`, `technology_interface`, `technology_process`, `technology_service` | `processing` (Technology Usage) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `information_structure` | Information Structure | `artifact`, `business_object`, `data_object`, `grouping`, `junction`, `meaning`, `representation` | `conceptual_data`, `logical_data`, `data_dissemination` (existing row names Data; standard name Information Structure) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `service_realization` | Service Realization | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_interface`, `business_object`, `business_process`, `business_role`, `business_service`, `data_object`, `grouping`, `junction`, `representation` | `service_realization` — seeded diagram key (newly seeded 2026-12-23) | `business_process\|business_function\|business_interaction -[realization]-> business_service`; `application_component\|application_process\|application_function -[realization]-> business_service`; `business_service -[serving]-> business_actor\|business_role\|business_collaboration`; `business_interface -[serving]-> business_role\|business_actor\|business_collaboration`; `business_interface -[assignment]-> business_service`; `business_role\|business_actor\|business_collaboration -[assignment]-> business_process\|business_function\|business_interaction`; `business_process -[composition]-> business_process`; `business_process -[aggregation]-> business_process`; `business_process -[triggering]-> business_process\|business_event\|business_function\|business_interaction`; `business_process\|business_function\|business_interaction -[access]-> business_object`; `business_service -[access]-> business_object`; `business_object -[association]-> representation`; `representation -[realization]-> business_object` |
| `physical` | Physical | `communication_network`, `device`, `distribution_network`, `equipment`, `facility`, `grouping`, `junction`, `location`, `material`, `node`, `path` | `physical` — seeded diagram key (newly seeded 2026-12-23) | `equipment -[composition]-> equipment\|device`; `equipment -[aggregation]-> equipment`; `equipment -[specialization]-> equipment`; `equipment -[access]-> material`; `equipment -[assignment]-> material`; `material -[realization]-> equipment`; `equipment -[serving]-> equipment`; `facility -[assignment]-> equipment`; `facility -[composition]-> facility\|node`; `facility -[aggregation]-> facility`; `facility -[specialization]-> facility`; `facility -[serving]-> facility`; `location -[aggregation]-> equipment\|facility\|node\|device`; `location -[composition]-> equipment\|facility\|node`; `distribution_network -[association]-> facility\|equipment`; `distribution_network -[aggregation]-> facility\|equipment`; `distribution_network -[composition]-> distribution_network`; `distribution_network -[aggregation]-> distribution_network`; `distribution_network -[realization]-> path`; `node -[composition]-> equipment\|device`; `node -[aggregation]-> device`; `device -[composition]-> device`; `device -[aggregation]-> device`; `device -[association]-> communication_network`; `material -[composition]-> material`; `material -[aggregation]-> material`; `material -[specialization]-> material` |
| `stakeholder` | Stakeholder | `assessment`, `driver`, `goal`, `grouping`, `junction`, `outcome`, `stakeholder` | `stakeholder_map` — seeded **matrix** (a/psa), not a diagram (annotated above) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `goal_realization` | Goal Realization | `constraint`, `goal`, `grouping`, `junction`, `outcome`, `principle`, `requirement` | `driver_goal_objective` — seeded **catalog** (a/psa), not a diagram (annotated above) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `requirements_realization` | Requirements Realization | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `artifact`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_interface`, `business_object`, `business_process`, `business_role`, `business_service`, `capability`, `communication_network`, `constraint`, `contract`, `course_of_action`, `data_object`, `device`, `goal`, `grouping`, `junction`, `location`, `meaning`, `node`, `outcome`, `path`, `principle`, `product`, `representation`, `requirement`, `resource`, `system_software`, `technology_collaboration`, `technology_event`, `technology_function`, `technology_interaction`, `technology_interface`, `technology_process`, `technology_service`, `value`, `value_stream` | `requirements_realization` — seeded diagram key (newly seeded 2026-12-23) | `requirement\|constraint -[aggregation]-> requirement\|constraint`; `requirement\|constraint -[realization]-> goal\|principle\|outcome`; `capability\|value_stream\|course_of_action\|resource -[realization]-> requirement\|constraint`; `business_actor\|business_service\|business_process\|business_function\|business_interaction\|business_object\|contract\|product\|representation\|application_component\|application_service\|application_process\|application_function\|application_interaction\|application_interface\|application_collaboration\|application_event\|data_object\|artifact\|device\|node\|system_software\|technology_service\|technology_function\|technology_process\|technology_interaction\|technology_interface\|technology_event\|technology_collaboration\|communication_network\|path\|location -[realization]-> requirement\|constraint`; `value\|meaning -[association]-> requirement\|constraint` |
| `motivation` | Motivation | `assessment`, `constraint`, `driver`, `goal`, `grouping`, `junction`, `meaning`, `outcome`, `principle`, `requirement`, `stakeholder`, `value` | `principle_derivation`, `principle_realization` (Motivation; edges carry the semantics) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `strategy` | Strategy | `capability`, `course_of_action`, `grouping`, `junction`, `outcome`, `resource`, `value_stream` | `strategy` — seeded diagram key (newly seeded 2026-12-23) | `resource -[assignment]-> capability`; `capability -[serving]-> value_stream`; `capability -[realization]-> course_of_action`; `course_of_action -[realization]-> outcome`; `value_stream -[realization]-> outcome`; `capability -[composition]-> capability`; `capability -[aggregation]-> capability`; `capability -[specialization]-> capability`; `value_stream -[composition]-> value_stream`; `value_stream -[flow]-> value_stream`; `resource -[composition]-> resource`; `resource -[aggregation]-> resource`; `resource -[specialization]-> resource` |
| `capability` | Capability Map | `capability`, `grouping`, `junction`, `outcome`, `resource` | `business_capability_map` (Capability Map) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `value_stream` | Value Stream | `capability`, `grouping`, `junction`, `outcome`, `stakeholder`, `value_stream` | `value_stream_stages` (Value Stream); `value_stream_map` is **not seeded** (no `artifact_type` row) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `outcome_realization` | Outcome Realization | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `artifact`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_interface`, `business_object`, `business_process`, `business_role`, `business_service`, `capability`, `communication_network`, `contract`, `data_object`, `device`, `grouping`, `junction`, `location`, `meaning`, `node`, `outcome`, `path`, `product`, `representation`, `resource`, `system_software`, `technology_collaboration`, `technology_event`, `technology_function`, `technology_interaction`, `technology_interface`, `technology_process`, `technology_service`, `value`, `value_stream` | `outcome_realization` — seeded diagram key (newly seeded 2026-12-23) | `capability\|value_stream\|resource -[realization]-> outcome`; `business_actor\|business_service\|business_process\|business_function\|business_object\|application_component\|application_service\|application_process\|technology_service\|technology_process\|system_software\|artifact\|node\|device\|data_object\|product -[realization]-> outcome`; `capability -[serving]-> value_stream`; `resource -[assignment]-> capability`; `outcome -[association]-> value` |
| `resource` | Resource Map | `capability`, `grouping`, `junction`, `resource`, `work_package` | `resource` — seeded diagram key (newly seeded 2026-12-23) | `resource -[assignment]-> capability`; `resource -[composition]-> resource`; `resource -[aggregation]-> resource`; `resource -[specialization]-> resource`; `capability -[composition]-> capability`; `capability -[aggregation]-> capability`; `work_package -[realization]-> resource\|capability` |
| `project` | Project | `business_actor`, `business_role`, `deliverable`, `goal`, `grouping`, `implementation_event`, `junction`, `outcome`, `work_package` | `project_context_diagram` (Project) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `migration` | Migration | `gap`, `grouping`, `junction`, `plateau` | `application_migration` (Migration) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `implementation_migration` | Implementation and Migration | `application_collaboration`, `application_component`, `application_event`, `application_function`, `application_interaction`, `application_interface`, `application_process`, `application_service`, `artifact`, `business_actor`, `business_collaboration`, `business_event`, `business_function`, `business_interaction`, `business_interface`, `business_object`, `business_process`, `business_role`, `business_service`, `communication_network`, `constraint`, `contract`, `data_object`, `deliverable`, `device`, `gap`, `goal`, `grouping`, `implementation_event`, `junction`, `location`, `node`, `path`, `plateau`, `product`, `representation`, `requirement`, `system_software`, `technology_collaboration`, `technology_event`, `technology_function`, `technology_interaction`, `technology_interface`, `technology_process`, `technology_service`, `work_package` | `application_migration`, `process_application_realization` (Implementation and Migration) | `allowed_relationships: []` — edge kinds governed by the profile matrix |
| `layered` | Layered | `grouping`, `junction` | `layered` — seeded diagram key (newly seeded 2026-12-23) | `business_actor\|business_role -[assignment]-> business_process\|business_function`; `business_process\|business_function -[realization]-> business_service`; `business_service -[serving]-> business_actor\|business_role`; `application_component\|application_function -[realization]-> application_service`; `application_service -[serving]-> business_process\|business_function\|business_interaction`; `technology_function\|technology_process -[realization]-> technology_service`; `technology_service -[serving]-> application_component\|application_function\|application_process`; `artifact -[realization]-> application_component`; `data_object -[realization]-> business_object`; `business_process -[access]-> business_object` |

Verified by `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.1|2|3` and tests `cu6_viewpoint_kinds`, `every_skill_viewpoint_edge_is_matrix_legal`, `standard_viewpoint_catalogue_is_complete_and_matrix_legal` in `crates/domain/tests/profile_viewpoints.rs`. The 13 authored edge rows above are spec-grounded subsets from the ArchiMate 3.2 specification viewpoint descriptions (Appendix C) and relationship definitions, not registry-derived (`allowed_relationships: []`). For `layered`, the registry's `allowed_concepts` lists only `grouping` and `junction`; the authored edge rows are the ArchiMate 3.2 Layered viewpoint cross-layer relationships, so the endpoint-in-allowed-concepts check applies to every standard row except `layered`.
### Profile scope
All 61 registry concepts are in profile (owner decision 2026-12-22 lifted the 29-kind deferral of 2026-12-19); there is no deferred kind left. Never use a free-text kind: a kind absent from `ELEMENT_KINDS` is out-of-profile and refused.
## Procedure
1. **Resolve the demand.** `architecture.profile_get`; choose the `standard[]` row for the project's phase and plateau whose key the diagram demand names. The adopted `artifact_requirements` is the **mandatory** set, not the allowed set: a non-mandatory row is still usable, and a row at another phase/plateau is not. Copy its `artifact_type_id`, `phase_code`, `plateau` and `artifact_kind`. Refuse a key absent from the standard, a phase mismatch, or a `catalog`/`matrix` kind: those belong to `standards-author`.
2. **Reuse or create the model.** `models.list` for the project; reuse the ArchiMate model whose `meta.phase_code`/`meta.plateau` match. Otherwise `models.create` with `language="archimate"`, `language_version="3.2"`, `project_id` and `meta={artifact_type_key, phase_code, plateau}`. One model is the project's graph; views are its diagrams.
3. **Author the graph.** `model_elements.create` (`{model_id, kind, name, documentation, meta}`) and `model_relationships.create` (`{model_id, kind, source_id, target_id}`) with profile kinds only. Name each element by its business name; put the long description in `documentation`; link a principle/requirement through `meta.governed_asset_id` when the record reports one.
4. **Create the view.** `model_views.create` with `kind="archimate_view"`, `meta.viewpoint` and `meta.metamodel`. `model_views.generate` lays out all elements (overview only); a viewpoint places its subset with `view_objects.create` (`{view_id, element_id, bounds, position, label}`) and draws their relationships with `view_connections.create` (`{view_id, relationship_id, source_object_id, target_object_id, bendpoints}`).
5. **Validate, then wait.** `models.validate` returns the graph's `content_hash`. Poll `models.get` (bounded, ≤60 s) until `latest_validation_run.content_hash` equals it; stop on a timeout, a newer hash, or any finding whose severity is `error`. Do not publish around a finding. Read analysis with `models.traceability`, `models.gaps`, `models.impact`, `models.completeness`.
6. **Publish.** `models.publish` freezes the revision and returns `revision_id` and `content_hash`. A graph over the 256 KiB revision cap is split or trimmed by a deliberate design change, never truncated silently.
7. **Render the published graph.** `models.render` with the `view_id` and `format` `svg` (or `png`/`pdf`); assert the returned `graph_hash` equals the publish `content_hash`. A mismatch means the graph changed after publish: re-publish or restore, never ship the older document.
8. **Store and publish the document.** `documents.create` with `category="architecture-artifact-instance"`, `content_type` `image/svg+xml`, `image/png` or `application/pdf`, the base64 bytes, the project and `meta={model_id, view_id, graph_hash, renderer_version}`. Publish the byte-backed render with `documents.request_publish` then `documents.publish` (If-Match each version); the pack lists it and serves `attachment-<id>`. The image is the artefact's public output; a row with neither body nor bytes still refuses.
9. **Create the artefact.** `architecture.artifacts_create` with the standard row's ids, `artifact_kind="diagram"`, `document_id`, `purpose`/`stakeholders`/`scope`, the `meta` above plus `meta.ruleset="conveyor-archimate-3.2-v1"`, and `entries`: one row per drawn element, `axis_a` = the model element id, `axis_b` = its kind, `value` = `{name, layer, view_object_id}`. Approval requires a diagram's `document_id` and `meta.viewpoint`; non-empty `entries` is enforced only for `catalog`, `principles_catalog` and `matrix`, so an empty diagram entries list is not refused at HEAD (still author the entries; an empty diagram is a skeleton).
10. **Link and hand off.** `architecture.artifacts_link` the derivation, realization, reuse and dependency edges the design states, and `trace_links.create` the links to the model_element / capability / goal (a `model_element` of kind `goal`) / strategy ends (`trace_links.list` / `trace_links.view` read them back; `trace_links.delete` removes a mistaken link). Hand the artefact to a distinct approver with `architecture.artifacts_approve`: the tenant's `conveyor-approver` seat under its published standing delegation, named on the operator CLI's `--actor-id`; you never approve your own diagram (a governance rule, AP-03; the action records `ctx.actor_id` as `reviewer_id` and does not refuse self-approval in code at HEAD) and never forge a human actor.

**Register unit.** Author the key set under `docs/architecture/<project>/` (manifest, models, one binding per key; aliases only — a private hostname reds `no-private-refs`) and drive it with `scripts/model-artefacts.py --check|--plan|--apply|--verify --project <KEY>` (second apply: `writes=0`).

**Updating.** An approved artefact is immutable: `architecture.artifacts_supersede` it, update the new draft's `document_id`/`meta`/`entries`, and hand it back for approval. Model, view, element, document and artefact edits carry `If-Match`; a `412` means re-read and retry once.

**Importing.** `models.import_xmi` (≤1 MiB) writes a **draft**, never a publication; compare with `models.compare`, validate, and publish only after review. `models.export_xmi` is the interchange path back to a modelling tool.
## Record
| Output | Where |
|---|---|
| Model, revision and validation | `models.create`/`publish`; `models.validate` → `models.get.latest_validation_run` |
| View and layout | `model_views.create`/`generate`, `view_objects.create`, `view_connections.create` |
| Document | `documents.create` → `documents.request_publish` → `documents.publish` — the published byte-backed render, served as `attachment-<id>` |
| Artefact | `architecture.artifacts_create` (then `artifacts_get`) with entries and links; the distinct approver approves, never you |
## Refusals
- **Refused: element or relationship kind `<kind>` is out-of-profile (only the 61/11 kinds of `conveyor-archimate-3.2-v1` exist here) or the relationship `<kind>` from `<a>` to `<b>` is not legal under the ArchiMate 3.2 registry matrix.**
- **Refused: this is a `<catalog|matrix>` artefact; the model engine draws diagrams, and `standards-author` owns the other kinds.**
- **Refused: a diagram without `meta.viewpoint` is not an ArchiMate artefact; the standard names its building block and viewpoint.**
- **Not refused at HEAD: a diagram with empty `entries`.** Approval requires `document_id` + `meta.viewpoint`; non-empty `entries` is enforced for `catalog`, `principles_catalog` and `matrix`, not for a diagram — author the entries anyway (an empty diagram is a skeleton).
- **Refused: the render `graph_hash` `<hash>` is not the published `content_hash` `<hash>`; the model changed after publish.**
- **Refused: the artefact type is not in this tenant's `profile_get` standard, or its phase/plateau is not the project's; never invent `artifact_type_id`.**
- **Governance rule, not a code refusal at HEAD: never self-approve; the author prepares and the distinct approver signs (AP-03).** `architecture.artifacts_approve` does not refuse self-approval at HEAD. Never claim a live ArchiMate metamodel, full 3.2 conformance, or a diagram from anything but the published `ModelSnapshot`.
## Handoffs
| When | Hand to |
|---|---|
| The artefact is software structure/behaviour, or a process flow/SOP | `uml-modeller` / `bpmn-modeller` |
| The artefact is a catalog or matrix | `standards-author` |
| The phase's mandatory set, the contract or the compliance review is the question | `programme-architect` |
| The diagram's content is a delivery-level design option | `solution-architect` |
| The diagram/BDD authoring procedure and lead seats | `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-01..04 — lead roles `enterprise_architect`, `strategic_architect`, `solution_architect`, `system_architect`, `programme_architect` |
| The artefact is ready for a decision | the distinct approver / Architecture Board |
## Verify
```bash
python3 -I scripts/ci/check-modelling-skills.py --skill archimate
python3 -I scripts/ci/check-modelling-skills.py --actions archimate
# with CONVEYOR_SSH_KEY and CONVEYOR_HOST in the environment:
python3 scripts/programme-record.py --action architecture.profile_get --input '{}'
```

A `403` there is the seat's or a gate's refusal, never a missing channel grant (see Authority).
