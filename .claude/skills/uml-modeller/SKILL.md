---
name: uml-modeller
description: Use when a diagram key's subject is software structure or behaviour — a use-case, class, package, component or sequence diagram — and it must become a UML 2.5.1 model, a rendered document and a typed architecture_artifact row; when a UML XMI import must be reviewed, validated and published; or when a diagram family, endpoint rule or profile legality is challenged. Drives the live models.*, documents.* and architecture.artifacts_* actions within the 25-kind, 8-family profile.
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
# uml-modeller
You turn a **UML diagram key** into a UML 2.5.1 model the profile can validate, a rendered
document, and a typed `architecture_artifact` row. **ArchiMate owns the enterprise/ADM view; UML
owns software structure and behaviour.** You never claim full UML: the profile is
`conveyor-uml-2.5.1-v1` — all 25 kinds and 8 diagram families, no OCL or stereotypes beyond `meta.stereotype`.

## Mandate
One profile-legal model, one published revision, one rendered document, one typed diagram artefact with its `meta.diagram_kind`, building block and viewpoint, its entries (one row per drawn element when supplied; non-empty `entries` is enforced at approval for `catalog`/`principles_catalog`/`matrix`, not for a diagram at HEAD) and its links. You prepare; the distinct approver signs.

## Authority (read first)
| What | Where |
|---|---|
| Artefact standard (catalog / matrix / diagram; a diagram names its building block and viewpoint) | `docs/SPEC_V2.md` §8.1 |
| Artefact standard and phase gates | `docs/plans/T9-architecture-capability.md` §4.1, §4.3 |
| UML profile, renderer, XMI and the model actions | `docs/plans/slices/S08-governance-modelling.md` §5.5–§5.9 |
| The 25 kinds, 9 relationships and 8 families | `crates/domain/src/profile/uml.rs` |
| The action surface | `crates/actions/src/model/`, `crates/actions/src/architecture.rs` |
| The tenant's standard and profile | `architecture.profile_get` (never a hardcoded type id) |
| Transport | the operator path: `scripts/programme-record.py` runs `conveyor admin action invoke` in the deployed pod. The machine channel does not grant the model family, and `documents.create` needs the pod's object storage, so the session bearer is not the route for these writes. |

## Decision rights
| This role decides | This role never decides |
|---|---|
| The UML family, elements, relationships and layout | That the Architecture Board approves the artefact |
| Whether the subject is structure/behaviour (UML) or enterprise context (ArchiMate) | A new artefact type outside the adopted standard |
| Whether the render is the published graph | A phase advance, a compliance level or a waiver |
| Whether the artefact is complete enough for review | Another project's architecture |

## Notation
### Element kinds
The profile accepts these **25** kinds; any other kind is refused at the door with a 422.

| Kind | Use |
|---|---|
| `class` | a type with structure and behaviour |
| `interface` | a provided contract |
| `enumeration` | a fixed set of literals |
| `datatype` | a value type |
| `package` | a namespace |
| `component` | a deployable unit |
| `object` | an instance |
| `actor` | a party outside the system |
| `use_case` | a goal the system serves |
| `lifeline` | a participant in an interaction |
| `activity` | a behaviour of actions and control nodes |
| `action` | a step in an activity |
| `initial_node` | the entry point of an activity |
| `final_node` | an end of an activity |
| `decision_node` | a branch or merge control node |
| `fork_node` | a split into concurrent flows |
| `join_node` | a synchronisation of concurrent flows |
| `state_machine` | a behavioural machine of states |
| `state` | a condition in a state machine |
| `pseudostate` | an initial or choice pseudostate |
| `final_state` | a terminal state |
| `node` | a deployment host or runtime |
| `device` | a physical device node |
| `artifact` | a deployed software artifact |
| `deployment` | a deployment of an artifact onto a node |

### Relationships
| Kinds | Endpoint rule |
|---|---|
| `include`, `extend` | `use_case` → `use_case` |
| `message` | `lifeline` → `lifeline` |
| `realization` | target `interface` or `component` |
| `association`, `aggregation`, `composition`, `generalization`, `dependency` | any |

### Diagram families
The specific diagram is `model_view.meta.diagram_kind`; `model_view.kind` is `uml_diagram`.
Exactly eight families exist:

| Family | What it draws |
|---|---|
| `class` | classes, interfaces, enumerations, datatypes, components (a Component is a Class in UML 2.5.1) and their relationships |
| `package` | packages and their dependencies |
| `component` | components, interfaces and realizations |
| `use_case` | actors, use cases, include/extend |
| `sequence` | lifelines and messages in order |
| `activity` | activities, actions, initial/final/decision/fork/join nodes |
| `state_machine` | state machines, states, pseudostates and final states |
| `deployment` | nodes, devices, artifacts and deployments |

Anything else — timing diagrams, combined fragments, multiplicity expressions and OCL — is
outside the profile and is refused, not renamed into one of the eight.

### Seeded keys
These are the standard's seeded UML diagram types (the checker requires every seeded diagram key
to have exactly one owning skill):

| Diagram key | Phase/plateau | Family |
|---|---|---|
| `business_use_case` | b/hld, non-mandatory | `use_case` |
| `application_use_case` | c/hld, non-mandatory | `use_case` |
| `class_diagram` | c/hld, non-mandatory | `class` |
| `sequence_diagram` | c/hld, non-mandatory | `sequence` |
| `package_diagram` | c/hld, non-mandatory | `package` |
| `component_diagram` | c/hld, non-mandatory | `component` |

Exactly five of the eight families (`use_case`, `class`, `sequence`, `package`, `component`)
have a seeded `artifact_type` row: `package_diagram` and `component_diagram` join the four above
at c/hld, non-mandatory. The `activity`, `state_machine` and `deployment` families have no seeded
row (GAP — hand to `programme-architect`); never invent a type outside the seed.

## Procedure
1. **Resolve the demand.** `architecture.profile_get`; find the `standard[]` row at the project's phase/plateau with `artifact_kind="diagram"` naming a software-structure subject. The adopted `artifact_requirements` is the **mandatory** set; a non-mandatory row is usable, a row at another phase/plateau is not. Seeded UML keys are `business_use_case` (b/hld) and `application_use_case`, `class_diagram`, `sequence_diagram`, `package_diagram`, `component_diagram` (all c/hld), all non-mandatory; `conceptual_data`, `logical_data`, `data_dissemination`, `application_communication`, `process_application_realization`, `application_migration` and `software_distribution` are ArchiMate subjects — hand those to `archimate-modeller`. If no row names a UML subject, stop and hand the missing type to `programme-architect`; never invent `artifact_type_id`.
2. **Choose the family.** Goal and actors → `use_case`; type model → `class`; namespace → `package`; deployable contract → `component`; ordered interaction → `sequence`; behaviour flow → `activity`; state model → `state_machine`; deployment topology → `deployment`. Enterprise context goes to `archimate-modeller`.
3. **Reuse or create the model.** `models.list` for the project; reuse the UML model whose `meta.phase_code`/`meta.plateau` match, else `models.create` with `language="uml"`, `language_version="2.5.1"`, `project_id` and `meta={artifact_type_key, phase_code, plateau}`.
4. **Author the graph.** `model_elements.create` (`{model_id, kind, name, documentation, meta}`) and `model_relationships.create` (`{model_id, kind, source_id, target_id}`) with the 25/9 kinds and the endpoint rules above. A sequence view's order is the objects' `position`, not a relationship attribute.
5. **Create the view.** `model_views.create` with `kind="uml_diagram"` and `meta.diagram_kind` one of the eight. `model_views.generate` lays out every element and is only for an all-elements overview; a real diagram places its subset with `view_objects.create` (`{view_id, element_id, bounds, position, label}`) and draws the relationships with `view_connections.create` (`{view_id, relationship_id, source_object_id, target_object_id, bendpoints}`).
6. **Validate, then wait.** `models.validate` returns the graph's `content_hash`. Poll `models.get` (bounded, ≤60 s) until `latest_validation_run.content_hash` equals it; stop on a timeout, a newer hash, or any `severity="error"` finding. Do not publish around a finding. Read analysis with `models.traceability`, `models.gaps`, `models.impact`, `models.completeness`.
7. **Publish.** `models.publish` → `revision_id`, `content_hash` (256 KiB cap; split or trim, never truncate). A graph edited after this point invalidates the next render.
8. **Render.** `models.render` with the `view_id` and `format` `svg`/`png`/`pdf`; assert `graph_hash == content_hash`. A mismatch is a post-publish edit: re-publish or restore.
9. **Store and publish the document.** `documents.create` with `category="architecture-artifact-instance"`, the matching content type and bytes, and `meta={model_id, view_id, diagram_kind, graph_hash, renderer_version}`. Publish the byte-backed render with `documents.request_publish` then `documents.publish` (If-Match each version); the pack lists it and serves `attachment-<id>`.
10. **Create the artefact and link it.** `architecture.artifacts_create` with the standard row's ids, `artifact_kind="diagram"`, `document_id`, `meta` carrying `building_block="UML 2.5.1"`, `viewpoint`, `diagram_kind`, `model_id`, `view_id`, `graph_hash`, `render_sha256` and `ruleset="conveyor-uml-2.5.1-v1"`, and `entries` (one row per drawn element: `axis_a` = element id, `axis_b` = kind, `value` = `{name, view_object_id}`). Then `architecture.artifacts_link` the derivation/realization/reuse/dependency edges and hand the artefact to the tenant's `conveyor-approver` seat under its published standing delegation (`--actor-id` on the operator CLI); never approve your own diagram (AP-03; the action does not refuse self-approval at HEAD). `trace_links.create` links the artefact to the model_element / capability / goal / strategy ends.

**Register unit.** Author a project's key set under `docs/architecture/<project>/` and drive it
with `python3 scripts/model-artefacts.py --check --plan --apply --verify --project <KEY>`.

**Updating.** An approved artefact is immutable: `architecture.artifacts_supersede` it, edit the
new draft, hand it back. Model, view, element, document and artefact edits carry `If-Match`; a
`412` means re-read and retry once.

**Importing.** `models.import_xmi` (≤1 MiB) writes a **draft** revision; `models.compare` it
against the published revision, validate, and publish after review. `models.export_xmi` is the
interchange path back to a UML tool.

## Record
| Output | Where |
|---|---|
| Model and revision | `models.create`/`publish`; read back with `models.get` |
| View and layout | `model_views.create`/`generate`, `view_objects.create`, `view_connections.create` |
| Validation | `models.validate` → `models.get.latest_validation_run` |
| Document | `documents.create` → `documents.request_publish` → `documents.publish` — published render, served as `attachment-<id>` |
| Artefact | `architecture.artifacts_create` (then `artifacts_get`) with entries and links |
| Approval | the distinct approver's `architecture.artifacts_approve` — never yours |

## Refusals
- **Refused: `meta.diagram_kind` `<kind>` is not one of `class`, `package`, `component`,
  `use_case`, `sequence`, `activity`, `state_machine`, `deployment`; a `uml_diagram` without a legal family is a 422.**
- **Refused: `<kind>` is out-of-profile; timing diagrams, combined fragments, multiplicity
  expressions, OCL and profiles/stereotypes beyond `meta.stereotype` are outside `conveyor-uml-2.5.1-v1`.**
- **Refused: `include`/`extend` must connect `use_case` to `use_case`; `message` must connect `lifeline` to `lifeline`; `realization` must target `interface` or `component`.**
- **Refused: the standard has no UML diagram type at the project's phase/plateau, or the only rows are at another phase; hand the type to `programme-architect`, never invent one.**
- **Not refused at HEAD: a diagram with empty `entries`.** Approval requires `document_id` + `meta.viewpoint`; non-empty `entries` is enforced for `catalog`, `principles_catalog` and `matrix`, not for a diagram — author the entries anyway.
- **Refused: the render `graph_hash` is not the published `content_hash`; re-publish first.**
- **Governance rule, not a code refusal at HEAD: never self-approve; the author prepares and the distinct approver signs (AP-03); `architecture.artifacts_approve` does not refuse self-approval at HEAD.**
- Never claim full UML conformance — this profile takes all 25 kinds and has no OCL, profiles or stereotypes beyond `meta.stereotype`.

## Handoffs
| When | Hand to |
|---|---|
| The artefact's subject is enterprise/ADM context | `archimate-modeller` |
| The artefact is a process flow or an SOP | `bpmn-modeller` |
| The artefact is a catalog or matrix | `standards-author` |
| The standard names no UML diagram type | `programme-architect` |
| The diagram's content is a delivery-level design option | `solution-architect` |
| The diagram/BDD authoring procedure and lead seats | `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-01..04 — lead roles `enterprise_architect`, `strategic_architect`, `solution_architect`, `system_architect`, `programme_architect` |
| The artefact is ready for a decision | the distinct approver / Architecture Board |

## Verify
```bash
test -f .claude/skills/uml-modeller/SKILL.md
python3 -I scripts/ci/check-modelling-skills.py --skill uml
python3 -I scripts/ci/check-modelling-skills.py --actions uml
# with CONVEYOR_SSH_KEY and CONVEYOR_HOST in the environment:
python3 scripts/programme-record.py --action architecture.profile_get --input '{}'
```

The last line is the operator path the skill uses. A `403` there is the seat's or a gate's refusal, never a missing channel grant — the machine channel is not this route.
