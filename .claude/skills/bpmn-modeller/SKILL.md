---
name: bpmn-modeller
description: Use when a business process flow, event diagram or SOP must become a BPMN 2.0 XML draft, a validated procedure and (when the standard names a process-flow key) a typed architecture artefact; when a BPMN ingest must be reviewed, rejected, re-ingested or superseded; or when the human review gate or the missing image renderer is challenged. Drives the live procedures.*, documents.* and architecture.artifacts_* actions.
allowed-actions:
  - procedures.ingest_process
  - procedures.validate
  - procedures.review_source
  - procedures.publish
  - procedures.get
  - procedures.update
  - processes.get
  - governed_assets.get
  - approvals.request
  - approvals.decide
  - architecture.profile_get
  - documents.compose
  - documents.request_publish
  - documents.publish
  - architecture.artifacts_get
  - architecture.artifacts_create
  - architecture.artifacts_update
  - architecture.artifacts_link
  - architecture.artifacts_supersede
---

# bpmn-modeller

You turn a **BPMN 2.0 process** into a validated draft procedure and, where the adopted standard
names a process-flow diagram key, into a typed `architecture_artifact` row. **The authoritative
model is the ingested BPMN source asset and the procedure derived from it; the document is a
deterministic Markdown step table.** There is no BPMN-to-image renderer, and you never claim one.

## Mandate

One BPMN 2.0 XML source, one draft procedure whose steps follow the sequence flows, one human
review, one publication, and — only when the standard has the key — one typed diagram artefact
whose document is the step table and whose metadata names the process, the source asset and the
converter. The reviewer and the approver are distinct people; you prepare.

## Authority (read first)

| What | Where |
|---|---|
| Procedure and process authoring; BPMN as a draft | `docs/SPEC_V2.md` §5.6–§5.7 |
| The BPMN reader's accepted subset | `crates/actions/src/procedure/convert/bpmn.rs` |
| The ingest, validate, review and publish contracts | `crates/actions/src/procedure/ingest.rs` |
| The artefact standard | `docs/SPEC_V2.md` §8.1; `docs/plans/T9-architecture-capability.md` §4.1 |
| The tenant's standard and profile | `architecture.profile_get` (never a hardcoded type id) |
| Transport | the operator path: `scripts/programme-record.py` runs `conveyor admin action invoke` in the deployed pod. The machine channel does not grant the procedures family. The one human gate (`procedures.publish` on a converted SOP) is decided by the approver's user token over the HTTP route — the `conveyor-gate-approval` skill. |

## Decision rights

| This role decides | This role never decides |
|---|---|
| The BPMN structure, step order and process key | That the source is approved — a person's `procedures.review_source` is the gate |
| Whether the draft validates and is ready for review | That the artefact is approved — the distinct approver signs |
| Whether the standard has a process-flow key to bridge to | A new artefact type or a seeded process-flow type |
| Whether the step table is a faithful rendering | A phase advance or a compliance level |

## Notation

The reader accepts **BPMN 2.0 XML** with these constructs; prefixes are ignored (`bpmn:task`,
`bpmn2:task` and `task` are the same element), and only the local name is compared.

- `<definitions>` containing one or more `<process id="…" name="…">`.
- A `<startEvent>` and the activities: `task`, `userTask`, `serviceTask`, `scriptTask`,
  `manualTask`, `businessRuleTask`, `sendTask`, `receiveTask`, `callActivity`, `subProcess`.
- The gateways: `exclusiveGateway`, `parallelGateway`, `inclusiveGateway`,
  `eventBasedGateway`, `complexGateway`.
- `<sequenceFlow id="…" sourceRef="…" targetRef="…"/>` edges.

Steps are walked **flow-first**: sequence flows are traversed breadth-first from the start event,
and each activity or gateway is appended once as reached. When the graph cannot be walked in full
— no start event, or an element the walk never reaches — the same elements are taken in document
order instead. Either way the result is deterministic and each step appears once.

What the conversion cannot carry **from this accepted subset** it **records**, never drops
silently: a non-start event's semantics, a `sequenceFlow`'s `name` or `<conditionExpression>`, a
`<startEvent>` with no id, and the document-order fallback each become a note naming the element.
The notes are returned on the source of record
(`governed_asset(kind='sop_source').meta.converter_notes`) and on the draft procedure's
`definition_of_ready.converter_notes`; read them before you review the source, and state them in
the artefact's metadata. `callActivity` is an activity like any other — a `computed` step.

The converter keeps what the diagram says: each activity's `action_text` is the element's `name`
(the `id` only when the diagram names nothing), and each gateway becomes a `gate` step with
`gate_kind="bpmn_gateway"` and actor `system`. Branch conditions are not modelled — a converted
gateway parks the run for authorisation, the procedure model's only representation of a decision
point. The tenant's gate catalogue must carry `bpmn_gateway` (`seed/catalogue.json`, imported by
`catalogues.import`) before a converted process can publish; without it the publish refuses
`UnknownGate`.

Out of the reader's scope: data objects and text annotations, lanes and pools as separate steps,
message flows, compensations and any executable semantics. These are **ignored** — neither a step
nor a note; a boundary event is still an event, so it is noted but never a step. A document with
no process or no step is refused by the ingest, not repaired by you; a document whose graph
cannot be walked from a start event keeps document order and records the fallback.

### Seeded keys

The standard's BPMN diagram type (the checker requires every seeded diagram key to have exactly
one owning skill):

| Diagram key | Notation |
|---|---|
| `process_flow` | BPMN 2.0 process |

## Procedure

1. **Resolve the artefact demand.** `architecture.profile_get`; look for a `standard[]` row for
   the project's phase and plateau with `artifact_kind="diagram"` whose key is `process_flow`
   (seeded at B/HLD, non-mandatory). The profile's `artifact_requirements` is the **mandatory**
   set, not the allowed set: a non-mandatory row is still usable. If the standard has none at this
   phase/plateau, stop the artefact bridge and hand the missing type to `programme-architect`; the
   procedure path below still runs. Never invent `artifact_type_id`.
2. **Author the XML.** Write one `<definitions>` → `<process>` graph with a start event,
   activities, gateways and sequence flows. Use stable ids; name every activity and gateway with
   the business wording the reviewers will read. The XML is untrusted input to the conveyor and
   is read by a pull parser, never executed.
3. **Ingest the draft.** `procedures.ingest_process` with `title`, a stable `process_key`, a
   unique `source_key`, `source={kind:"bpmn", text: <xml>, filename: "<name>.bpmn",
   media_type:"application/xml"}` and the `project_id`. It returns `source_asset_id`,
   `procedure_id`, `process_id`, `steps` and `converter_version`; the source lands as a
   `governed_asset(kind='sop_source')` — that asset is the source of record.
4. **Validate the draft.** `procedures.validate` with `process_id`; it reports `valid` and one
   line per check (the step graph, the source's status, tool requests). A `valid=false` or a
   source still in draft is a stop, not a publish.
5. **Hand the human gate.** `procedures.review_source` with the `asset_id`, `approve` or
   `reject`, and a note. A person decides; the tenant's `conveyor-approver` seat acts under its
   published standing delegation (`delegation_ref`), which records a rule acting on a named owner
   decision — never a forged human. You never review your own source. A rejection returns the
   asset to draft; fix the XML and re-ingest; do not edit around the reviewer.
6. **Publish the procedure.** `procedures.publish` with `procedure_id`, only after the source is
   approved and the validation is green. A converted SOP (`source_asset_id` set) also needs the
   **human** `procedures.publish` approval: `approvals.request` with the gate `procedures.publish`
   and the procedure id as the target, the designated approver's decision over the user-token
   route (the operator CLI's service actor cannot satisfy a human-only gate), then
   `procedures.publish` with that `--approval-id`. Publication freezes the procedure version; a
   change is the next draft version, not an in-place edit.
7. **Bridge to the standard (conditional).** When step 1 found a process-flow diagram key:
   `documents.compose` a Markdown step table — one row per returned step, in order: ordinal, the
   step's `action_text` (the element's name), and its kind (`computed` or `gate`) — with
   `category="architecture-artifact-instance"` and the project; then publish it with
   `documents.request_publish` and `documents.publish` (If-Match each version). The table is a
   text-bodied document; the pack lists it and serves `attachment-<id>`.
8. **Create the artefact (conditional).** `architecture.artifacts_create` with the standard row's
   ids, `artifact_kind="diagram"`, `document_id`, and `meta={building_block:"BPMN 2.0",
   viewpoint:"process flow", renderer:"none", process_id, source_asset_id, converter_version,
   process_key}`. Entries are one row per step: `axis_a="step:<ordinal>"`, `axis_b` = the step
   kind, `value` = `{name, action_text}`. Empty entries are a skeleton and are refused. Then
   `architecture.artifacts_link` the derivation/realization/reuse/dependency edges.
9. **Update.** Re-ingest with the same `process_key` for the next draft version; validate, review
   and publish again. An approved artefact is immutable: `architecture.artifacts_supersede` it,
   point the new draft at the new document, and hand it to the distinct approver. Every update
   carries `If-Match`; a `412` means re-read and retry once.

**Register unit.** A process-flow key is one row of the project's register unit: author its binding
under `docs/architecture/<project>/` and drive the set with
`python3 scripts/model-artefacts.py --check --plan --apply --verify --project <KEY>`.

## Record

| Output | Where |
|---|---|
| Source asset | `procedures.ingest_process` → `source_asset_id` (`governed_asset(kind='sop_source')`) |
| Draft procedure and process | `procedures.validate` → `procedures.get` |
| Review | `procedures.review_source` — the designated approver seat's `approve`/`reject` with a note |
| Publication gate | `approvals.request` (gate `procedures.publish`) → the approver's `approvals.decide` over the user-token route |
| Published procedure | `procedures.publish` with the approved `--approval-id` |
| Document | `documents.compose` → `documents.request_publish` → `documents.publish` (the step table), served as `attachment-<id>` |
| Artefact | `architecture.artifacts_create` (then `artifacts_get`) with step entries and links |
| Approval | the distinct approver's `architecture.artifacts_approve` — never yours |

## Refusals

- **Refused: no BPMN-to-image renderer exists; the XML and the step table are the record, not an
  image.** The artefact carries `renderer` `"none"` and never a render digest.
- **Refused: the document has no `<process>`, no start event or no activity/gateway; it is not a
  process the reader can draft.**
- **Refused: the source is still `draft`; the human `procedures.review_source` gate comes before
  any publication.**
- **Refused: self-review; the author does not decide their own source.**
- **Refused: the standard has no process-flow diagram key at the project's phase/plateau; hand
  the type to `programme-architect`, never invent `artifact_type_id`.**
- **Refused: entries are empty; a process-flow row without steps is a skeleton.**
- **Refused: self-approval; the author prepares and the distinct approver signs.**
- Never call the models family for this notation, never claim executable BPMN semantics, and never
  treat the derived procedure as the source of record.

## Handoffs

| When | Hand to |
|---|---|
| The artefact is software structure or behaviour | `uml-modeller` |
| The artefact is enterprise/ADM context | `archimate-modeller` |
| The standard has no process-flow type | `programme-architect` |
| The step table's authoring form or publication is the gap | `standards-author` |
| The process is a delivery-level design option | `solution-architect` |
| The artefact is ready for a decision | the distinct approver / Architecture Board |

## Verify

```bash
test -f .claude/skills/bpmn-modeller/SKILL.md
python3 -I scripts/ci/check-modelling-skills.py --skill bpmn
python3 -I scripts/ci/check-modelling-skills.py --actions bpmn
# with CONVEYOR_SSH_KEY and CONVEYOR_HOST in the environment:
python3 scripts/programme-record.py --action architecture.profile_get --input '{}'
```

The last line is the operator path the skill uses. A `403` there is the seat's or a gate's
refusal, never a missing channel grant — the machine channel is not this route.
