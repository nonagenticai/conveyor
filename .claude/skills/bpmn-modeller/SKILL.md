---
name: bpmn-modeller
description: Use when a business process flow, event diagram or SOP must become a BPMN 2.0 model, a validated procedure draft and (when the standard names process_flow) a typed architecture artefact; when a BPMN source or export must be reviewed, re-ingested or superseded; or when the human review gate, a flow-legality finding or the BPMN renderer is challenged. Drives the live models.*, procedures.*, documents.* and architecture.artifacts_* actions.
allowed-actions:
  - models.create
  - models.get
  - models.list
  - models.update
  - models.validate
  - models.publish
  - models.render
  - models.export_bpmn
  - models.traceability
  - models.gaps
  - models.impact
  - models.completeness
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
  - view_objects.create
  - view_objects.update
  - view_objects.delete
  - view_connections.create
  - view_connections.update
  - view_connections.delete
  - procedures.ingest_process
  - procedures.validate
  - procedures.review_source
  - procedures.publish
  - procedures.get
  - procedures.update
  - processes.get
  - governed_assets.get
  - approvals.request
  - architecture.profile_get
  - documents.compose
  - documents.create
  - documents.request_publish
  - documents.publish
  - trace_links.create
  - trace_links.list
  - trace_links.view
  - trace_links.delete
  - architecture.artifacts_get
  - architecture.artifacts_entries
  - architecture.artifacts_create
  - architecture.artifacts_update
  - architecture.artifacts_link
  - architecture.artifacts_supersede
---

# bpmn-modeller

You turn a **BPMN 2.0 process** into a profile-legal model rendered as SVG/PNG/PDF (Route A) and, where a governed procedure is needed, into a validated draft procedure (Route B). **The authoritative record is the published model snapshot (Route A) or the ingested source asset and published procedure (Route B); the document is the model render or the deterministic Markdown step table.** The model route renders through `models.render`; the procedure route's step table is text-bodied and records `renderer="none"`.

## Mandate
One model or one procedure per demand: Route A creates, validates, publishes and renders a BPMN 2.0 model and (only when the standard names `process_flow`) a typed diagram artefact; Route B converts one BPMN 2.0 XML source into a validated, human-reviewed, published procedure. The reviewer and the approver are distinct people; you prepare.

## Authority (read first)

| What | Where |
|---|---|
| Procedure and process authoring; BPMN as a draft and as a model language | `docs/SPEC_V2.md` §5.6–§5.7, D53 |
| BPMN semantics decision and official validation | `docs/plans/T9-architecture-capability.md` BPMN semantics decision; `scripts/ci/bpmn-validate.py` (`vendor/bpmn20/xsd/`) |
| The BPMN model profile (12 kinds, 3 relationships, 2 diagram kinds) | `crates/domain/src/profile/bpmn.rs` (`conveyor-bpmn-2.0-v1`) |
| The flow-legality rules | `crates/domain/src/validate.rs` (`check_bpmn_flows`) |
| The BPMN renderer and its test | `crates/render/src/svg.rs`, `crates/render/tests/bpmn.rs` |
| The BPMN export | `crates/actions/src/model/exchange.rs` (`models.export_bpmn`); `crates/render/src/bpmn.rs` |
| The procedure reader's accepted subset and ingest contracts | `crates/actions/src/procedure/convert/bpmn.rs`, `crates/actions/src/procedure/ingest.rs` |
| The artefact standard | `docs/SPEC_V2.md` §8.1; `docs/plans/T9-architecture-capability.md` §4.1 |
| The tenant's standard and profile | `architecture.profile_get` (never a hardcoded type id) |
| The diagram-development procedures | `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-03 (and PR-DIAG-01..04 for the lead roles) |
| Transport | the operator path: `scripts/programme-record.py` runs `conveyor admin action invoke` in the deployed pod. The machine channel does not grant the procedures or model family. The one human gate (`procedures.publish` on a converted SOP) is decided by the approver's user token over the HTTP route — the `conveyor-gate-approval` skill. |

## Decision rights

| This role decides | This role never decides |
|---|---|
| The BPMN structure, step order, process key and model view | That the source is approved — a person's `procedures.review_source` is the gate |
| Whether the draft or graph validates and is ready for review | That the artefact is approved — the distinct approver signs |
| Whether the standard has a process-flow key to bridge to | A new artefact type or a seeded process-flow type |
| Whether the render is the published graph | A phase advance or a compliance level |

## Notation

**Model profile (`conveyor-bpmn-2.0-v1`, language `bpmn`, version `2.0`):** 12 element kinds `task`, `sub_process`, `exclusive_gateway`, `inclusive_gateway`, `parallel_gateway`, `event_based_gateway`, `start_event`, `end_event`, `intermediate_catch_event`, `intermediate_throw_event`, `pool`, `lane`; 3 relationship kinds `sequence_flow`, `message_flow`, `association`; view kind `diagram`; `meta.diagram_kind` one of `process`, `collaboration`. Anything else is out-of-profile and refused.

**Procedure reader:** the T16 converter accepts **BPMN 2.0 XML** with prefixes ignored (`bpmn:task`, `bpmn2:task` and `task` are one local name): `<definitions>` with one or more `<process id name>`; a `<startEvent>`; activities `task`, `userTask`, `serviceTask`, `scriptTask`, `manualTask`, `businessRuleTask`, `sendTask`, `receiveTask`, `callActivity`, `subProcess`; gateways `exclusiveGateway`, `parallelGateway`, `inclusiveGateway`, `eventBasedGateway`, `complexGateway`; and `<sequenceFlow id sourceRef targetRef/>` edges. Steps are walked **flow-first** (breadth-first from the start event, each element once), falling back to document order when the graph cannot be walked in full.

What the converter cannot carry **from this subset** it **records**, never drops silently, as `converter_notes` on the `governed_asset(kind='sop_source').meta` and the draft's `definition_of_ready.converter_notes`: a non-start event's semantics, a flow's `name`/`<conditionExpression>`, a start event with no id, and the document-order fallback. Out of scope and ignored: data objects, text annotations, lanes/pools as steps, message flows, compensations and executable semantics (a boundary event is noted, never a step). Each activity's `action_text` is its `name`; each gateway becomes a `gate` step (`gate_kind="bpmn_gateway"`, actor `system`); the tenant catalogue must carry `bpmn_gateway` before a converted process can publish (else `UnknownGate`).

### Seeded keys

| Diagram key | Notation |
|---|---|
| `process_flow` | BPMN 2.0 process |

`process_flow` is seeded at b/hld, non-mandatory.

## Procedure

### Route A — BPMN 2.0 model and typed `process_flow` artefact

1. **Resolve the demand.** `architecture.profile_get`; find the `standard[]` row for the project's phase and plateau with `artifact_kind="diagram"` and key `process_flow`. The profile's `artifact_requirements` is the mandatory set, not the allowed set. If the standard has no such row, stop the artefact bridge and hand the missing type to `programme-architect`; never invent `artifact_type_id`.
2. **Reuse or create the model.** `models.list` for the project; else `models.create` with `language="bpmn"`, `language_version="2.0"`, `project_id` and `meta={artifact_type_key, phase_code, plateau}`.
3. **Author the graph.** `model_elements.create` (`{model_id, kind, name, documentation, meta}`) and `model_relationships.create` (`{model_id, kind, source_id, target_id}`) with the 12 element and 3 relationship kinds; `model_elements.list` / `model_relationships.list` and their `update` actions correct mistakes.
4. **Create the view.** `model_views.create` with `kind="diagram"` and `meta.diagram_kind` `process` or `collaboration`; place the subset with `view_objects.create` / `view_connections.create` (update or delete to adjust).
5. **Validate, then wait.** `models.validate` enforces the BPMN flow-legality rules (`unresolved_endpoint`, `flow_endpoint_not_flow_node`, `dead_end_event`, `unreachable_node`, `unbounded_loop`, `duplicate_outcome_name`). `flow_endpoint_not_flow_node` applies to both `sequence_flow` and `message_flow`: both ends must be flow nodes (task, sub_process, gateway or event); `pool` and `lane` are containers, so a message flow crossing pools joins flow nodes in different pools, never a pool or lane itself. Poll `models.get` (bounded, ≤60 s) until `latest_validation_run.content_hash` matches; stop on a timeout, a newer hash, or any `severity="error"` finding. Where a BPMN 2.0 XML source is supplied, also validate it with `scripts/ci/bpmn-validate.py` (official OMG BPMN 2.0 XSD plus semantic rules).
6. **Publish.** `models.publish` (256 KiB revision cap; split or trim, never truncate) → `revision_id`, `content_hash`.
7. **Render and interchange.** `models.render` with `view_id` and `format` `svg`/`png`/`pdf`; assert `graph_hash` equals the published `content_hash`. The shared renderer draws the BPMN forms — gateways as diamonds, events as circles, pools and lanes as containers, `sequence_flow` solid and `message_flow` dashed (`crates/render/src/svg.rs`, `crates/render/tests/bpmn.rs`). `models.export_bpmn` exports BPMN 2.0 XML with unsupported constructs reported, never dropped. XMI is not a BPMN format: a BPMN model is refused there with a typed 422.
8. **Store and publish the document.** `documents.create` with `category="architecture-artifact-instance"`, the matching content type and bytes, and `meta={model_id, view_id, diagram_kind, graph_hash, renderer_version, render_sha256}`; then `documents.request_publish` and `documents.publish` (If-Match each version); the pack serves `attachment-<id>`.
9. **Type the artefact.** `architecture.artifacts_create` with the standard row's ids, `artifact_kind="diagram"`, `document_id`, `meta={building_block:"BPMN 2.0", viewpoint, diagram_kind, model_id, view_id, graph_hash, render_sha256, ruleset:"conveyor-bpmn-2.0-v1"}`, and `entries` (one row per drawn element: `axis_a` element id, `axis_b` kind, `value` `{name, view_object_id}`; non-empty entries is enforced at approval for catalogs and matrices, not for a diagram at HEAD). Then `architecture.artifacts_link` the edges and `trace_links.create` to the model_element / capability / goal (a `model_element` of kind `goal`) / strategy ends. Read analysis with `models.traceability`, `models.gaps`, `models.impact`, `models.completeness`.
10. **Approval and update.** Hand the artefact to the tenant's `conveyor-approver` seat under its published standing delegation (`--actor-id` on the operator CLI); never approve your own diagram (`architecture.artifacts_approve` is the distinct approver's act by procedure, AP-03; at HEAD the action records `ctx.actor_id` as `reviewer_id` and does not refuse self-approval). An approved artefact is immutable: `architecture.artifacts_supersede` it, point the new draft at the new document and re-approve. Every update carries `If-Match`; a `412` means re-read and retry once.

### Route B — procedure ingestion (T16 conversion)

1. **Ingest the draft.** `procedures.ingest_process` with `title`, a stable `process_key`, a unique `source_key`, `source={kind:"bpmn", text:<xml>, filename:"<name>.bpmn", media_type:"application/xml"}` and `project_id`. It returns `source_asset_id`, `procedure_id`, `process_id`, `steps`, `converter_version`; the source lands as a `governed_asset(kind='sop_source')` — the source of record.
2. **Validate the draft.** `procedures.validate` with `process_id`; reports `valid` and one line per check (step graph, source status, tool requests). A `valid=false` result or a draft source is a stop, not a publish.
3. **Human review gate.** `procedures.review_source` with `asset_id`, `approve` or `reject`, and a note. A person decides; the author never reviews their own source (`self-review` is refused). A rejection returns the asset to draft; fix the XML and re-ingest — do not edit around the reviewer.
4. **Publish the procedure.** `procedures.publish` with `procedure_id`, only after the source is approved and validation is green. A converted SOP (`source_asset_id` set) also needs the human `procedures.publish` approval: `approvals.request` for the gate `procedures.publish` with the procedure id as target, the designated approver's decision over the user-token route (the operator's service actor cannot satisfy a human-only gate; see `conveyor-gate-approval`), then `procedures.publish` with that `--approval-id`. Publication freezes the version; a change is the next draft version, not an in-place edit. Re-ingest with the same `process_key` for the next version.
5. **Bridge to the artefact (conditional).** When the standard names `process_flow`: `documents.compose` a Markdown step table (ordinal, `action_text`, kind `computed`/`gate`) with `category="architecture-artifact-instance"`, then `documents.request_publish` and `documents.publish` (If-Match each version). Create the artefact with `architecture.artifacts_create` (standard row ids, `artifact_kind="diagram"`, `document_id`, `meta={building_block:"BPMN 2.0", viewpoint:"process flow", renderer:"none", process_id, source_asset_id, converter_version, process_key}`, `entries` one row per step `axis_a="step:<ordinal>"`, `axis_b` kind, `value` `{name, action_text}`; approval requires `document_id` + `meta.viewpoint` and non-empty entries is enforced for catalogs/matrices, not for a diagram at HEAD — an empty diagram is still a skeleton), then `architecture.artifacts_link`, `trace_links.create` and hand to the distinct approver. The step table records `renderer` `"none"`; a rendered image is a Route A `models.render` output, not a property of the step table.

**Register unit.** Author a process-flow key's binding under `docs/architecture/<project>/` and drive the set with `python3 scripts/model-artefacts.py --check --plan --apply --verify --project <KEY>`.

## Record

| Output | Where |
|---|---|
| Model, revision, validation | `models.create`/`publish`; `models.validate` → `models.get.latest_validation_run` |
| Render / interchange | `models.render` (SVG/PNG/PDF, `graph_hash`); `models.export_bpmn` (BPMN 2.0 XML) |
| Source asset (Route B) | `procedures.ingest_process` → `source_asset_id` (`governed_asset(kind='sop_source')`) |
| Draft procedure and process | `procedures.validate` → `procedures.get` |
| Review | `procedures.review_source` — a person's `approve`/`reject` with a note |
| Publication gate | `approvals.request` (gate `procedures.publish`) → the designated approver decides over the user-token route |
| Published procedure | `procedures.publish` with the approved approval id |
| Document | `documents.create`/`compose` → `documents.request_publish` → `documents.publish` (render or step table), served as `attachment-<id>` |
| Artefact | `architecture.artifacts_create` (then `architecture.artifacts_get`) with entries and links; `trace_links.create` links it |
| Approval | the distinct approver's `architecture.artifacts_approve` — never yours |

## Refusals

- **Refused: the document has no `<process>`, no start event or no activity/gateway; it is not a process the reader can draft.**
- **Refused: the source is still `draft`; the human `procedures.review_source` gate comes before any publication.**
- **Refused: self-review; the author does not decide their own source.**
- **Refused: a BPMN graph failing a flow-legality rule, an out-of-profile kind, or a render `graph_hash` that is not the published `content_hash`; fix and re-validate, never publish around a finding.**
- **Refused: the standard has no process-flow diagram key at the project's phase/plateau; hand the type to `programme-architect`, never invent `artifact_type_id`.**
- **Not refused at HEAD: a diagram with empty `entries`.** Approval requires `document_id` + `meta.viewpoint`; non-empty `entries` is enforced for `catalog`, `principles_catalog` and `matrix`, not for a diagram — author the entries anyway (a process-flow row without steps is a skeleton).
- **Governance rule, not a code refusal at HEAD: never self-approve; the author prepares and the distinct approver signs (AP-03); `architecture.artifacts_approve` does not refuse self-approval at HEAD.**
- Never claim executable BPMN semantics from a model (the procedure draft stays the single executable home), never treat the derived procedure as the source of record for a model, and never claim XMI interchange for BPMN.

## Handoffs

| When | Hand to |
|---|---|
| The artefact is software structure or behaviour | `uml-modeller` |
| The artefact is enterprise/ADM context | `archimate-modeller` |
| The standard has no process-flow type | `programme-architect` |
| The step table's authoring form or publication is the gap | `standards-author` |
| The process is a delivery-level design option | `solution-architect` |
| The diagram/BDD authoring procedure and lead seats | `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-01..04 — lead roles `enterprise_architect`, `strategic_architect`, `solution_architect`, `system_architect`, `programme_architect` |
| The artefact is ready for a decision | the distinct approver / Architecture Board |

## Verify

```bash
test -f .claude/skills/bpmn-modeller/SKILL.md
python3 -I scripts/ci/check-modelling-skills.py --skill bpmn
python3 -I scripts/ci/check-modelling-skills.py --actions bpmn
# with CONVEYOR_SSH_KEY and CONVEYOR_HOST in the environment:
python3 scripts/programme-record.py --action architecture.profile_get --input '{}'
```

The last line is the operator path the skill uses. A `403` there is the seat's or a gate's refusal, never a missing channel grant — the machine channel is not this route.
