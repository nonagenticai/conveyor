---
document: merqi/M2-architecture-design
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — the content workspace architecture

## 1. Context and scope

The legacy w2v application produced sixteen project types over an orchestrator service, media
services and a Studio SPA. M1 measured the current conveyor state (capability inventory 107 rows;
procedure inventory 183 rows) and the duplication/gap map. This design fixes the target: **one
fabric**, no second scheduler, no legacy service. Its companions are `capability-map.md` (the
partition), `procedure-conversion-design.md` (the row schema), `orchestration-design.md` (the run
mapping), `client-surface-map.md` and `dependency-decisions.md`.

Owner decisions 2026-12-10 bound this design: capability slices + family proofs; every GPU service
always BYO; legacy implementations not carried but their functions are; M2 is the single design for
M5A/M5B/M5C; the full video studio is in scope.

## 2. The flows

| Flow | Input | Steps (conceptual) | Output |
|---|---|---|---|
| content creation (M5A) | brief, sources, tenant settings | brief/script/storyboard → stills/decks/speech → compile/render → deliver/publish | documents, media, deliverable manifest |
| content analysis (M5B) | stored content, research sources | capture/scan → assess/critique → report → QC | findings documents, scorecards |
| website review/redesign (M5C) | target URL, brief | capture → assess → redesign → screenshot → deliver | review report + redesign specification/mockup (documents only) |
| app review | app screen captures | capture → inspect/assess → report | review document |
| video studio (M5V) | media, timeline | edit (timeline) → preview → render/propose → collaborate → export | final video + manifest |

Each flow runs as a **project** with a project-type code; its work packages run published
**processes** whose steps are judged **procedures** calling registered **actions**.

## 3. Aggregates and modules

| Aggregate | Store | Actions | Notes |
|---|---|---|---|
| project | existing board/project aggregate | `projects.*` | the content project; the type row selects the process |
| work package | existing planning family | `work_packages.*` | the assigned unit |
| process | existing process aggregate | `processes.*`, `process_runs.start` | the ordered steps |
| procedure | existing procedure aggregate | `procedures.*` | the judged step body |
| run | existing run ledger | `runs.*` | the execution record and events |
| document | existing document store | `documents.*` | every artefact, evidence and report |
| knowledge | capability-bound packs | `knowledge.query` | presets and prompt templates |
| content projects (M5V) | `video_project` card + timeline document | `studio.*` (on #1749) | the editing surface |
| connections | `tenant_service_endpoint` | `service_endpoint.*` | the BYO GPU rows |

No new aggregate duplicates one above. The content family rides the existing board, document,
run, process, procedure and knowledge aggregates; a bundle that needs a new field is a contract
change, not a new store.

## 4. The tool catalogue (present/gap)

The measured families at `main@2d21f4d61a`: `analyse.*` 9, `media.*` 19, `produce.*` 9, `decks.*`
1, `youtube.*` 10, `webscraper.*` 2, `music.*` 3, `media_discovery.*` 5, `storyboards.*` 11,
`annotations.*` 5, `review.*` 6, `procedures.*` 6+7 ingest, `processes.*` 6, `runs.*` 7,
`service_endpoint.*` 5. The gaps this design closes, by unit:

| Gap | Unit |
|---|---|
| executor fidelity (compile/mux/audio/music/captions/transitions/loudness) | #2108 |
| browser capture fields, recording order, authenticated capture | #2109 |
| stills, SVG, generated video and per-dialect transport | #2110 |
| produce script/brief/storyboard/QC/deliver as procedures | produce unit (backlog) |
| deck slides and animation consumption | #2111 |
| storyboard/annotation/review reachability | #2112 |
| YouTube publish live leg | publish unit |
| analysis actions on tenant evidence and audit_video | #2107 |
| BYO vlm/ocr, video dialect, owner URLs | #2106 |
| fabric procedures/processes/knowledge rows | #2105 |
| fabric run lifecycle gaps (pause/checkpoint/restart/regenerate) | **locally built source (WP-M6M2; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending)**: `runs.pause`, `runs.resume`, `runs.regenerate` in `crates/actions/src/m6_reads.rs`; checkpoint and restart reads (`runs.checkpoints_get`, `runs.checkpoints_edit`, `runs.restart_plan`) already served |
| artifact review surface | artifact-review unit |
| video studio W3–W8 | #1749 |

## 5. Orchestration, connections, licences and budget

- **Orchestration**: `orchestration-design.md`. No second scheduler; the run/process primitives
  carry the lifecycle, and the named gaps are actions over the existing tables.
- **Connections**: `service_endpoint.*`; every GPU service is a tenant BYO row; the owner's rows
  may be `https://api.nonagentic.ai/<service>`; `vlm`/`ocr` are registrable; the video registration
  carries its dialect; the probe is bounded and SSRF-refusing (#2039).
- **Licence gates**: the paid actions (`produce.speech`, `media.transcribe`,
  `media.generate_image`, `media.generate_video`, `media.generate_svg`, the LLM compose actions)
  keep their sealed `licence.token`/BYO credential resolution and the run budget gate every
  `captures_usage` action adds (D45). No action bypasses the gate.
- **Budget** (D9): autonomous content is allowed with an audit; each programme carries a spend
  budget and crossing it needs a person. The enforcement point remains `enforce_run_budget`; the
  content design adds no second meter.

## 6. The client surfaces

`client-surface-map.md`: every screen reuses an existing `apps/web` or walk destination; the
run-scoped review pane is #2112; the fabric-wide artifact review surface is the measured gap the
artifact-review unit closes; the video editing surface is #1749's studio; no new walk room (D5).

## 7. Typed artefacts and the contract

The design is delivered with its typed artefacts and a live `delivery_contract` in the programme
record. The artefacts are `architecture_artifact` rows of the live project M2
(`01a260f9-567f-7bf9-a803-d62df315f434`, created by `projects.create` with the seed identity and its
programme-owned meta applied through `projects.programme_meta`; `programme_id`, `tranche_id` and the
seed-only `issues`/`gate` keys land at the next `programmes.refresh` when the M2 seed row deploys).

| Artefact | Standard type (kind, phase/plateau) | Live id | Document | Model / view |
|---|---|---|---|---|
| Capability map and coverage partition | `business_capability_map` (matrix, b/hld) | `01a260fa-6e53-704a-96ce-2d3ef382b150` | — (a matrix carries its entries) | — |
| Content run orchestration | `process_application_realization` (diagram, c/hld) | `01a260fd-7e99-7e6a-972b-7f098c56d620` | `01a260fd-582d-7168-bad5-525aaef11cfe` | `01a260fa-a5c7-76cc-accc-8c53afea9b61` / `01a260fb-e09d-7392-a131-49cade15241b` |
| Client surfaces and destinations | `application_communication` (diagram, c/hld) | `01a260ff-f65e-77ad-a04d-a9a341eeb1d9` | `01a260ff-cf3b-7450-ab0e-2c6e1953c2d0` | `01a260fd-9b99-7033-9828-c83ff2a8414a` / `01a260fe-9c9b-7d78-b3c3-320c14ebea81` |

The matrix carries its 183 entries — 17 project types, 140 stages, 5 presets and 21 prompt
templates; family counts video 108, audit 35, design 7, app_review 7 and fabric 26 — and names
every row's one family owner and one destination kind.

The two diagrams use the model lifecycle `models.create` → `model_elements.create` →
`models.validate` → `models.publish` → `models.render`; each published render was stored as a
byte-backed `documents.create` row (`architecture-artifact-instance`, `image/svg+xml`),
request-published and published, and the artefact row was created through
`architecture.artifacts_create` with one entry per drawn element, `meta.viewpoint`,
`meta.graph_hash` and `meta.render_sha256`. Both models validated against
`conveyor-archimate-3.2-v1` with status `ok`, and each render's `graph_hash` equals its published
revision's `content_hash` (orchestration `491101a4…`, client surfaces `546f8588…`). Each diagram is
linked to the capability matrix by a `realization` edge
(`01a26100-2354-79c6-a903-e0b98e37fd49`, `01a26100-2ef5-7590-afbf-7fc2bcb297b8`).

| Contract | Kind | Phase | Live id | Status | Version | Board approval | Approved by |
|---|---|---|---|---|---|---|---|
| Delivery Contract — M2 content capability and fabric orchestration | `delivery_contract` | `f` | `01a26100-44bd-70f7-bd43-3d1701600ed8` | `live` | 2 | `01a26100-5124-79b6-92ca-b57568c73da5` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (conveyor-approver) |

The contract was requested with `architecture.contracts_request` and read back with
`architecture.contracts_get`; the Board decision is an `architecture.board_decide` on
`conveyor-architecture-board` (`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`) under the published standing
delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` (the owner decision of 2026-11-22), recorded as a
`rule` decision. The contract was approved by the tenant's `conveyor-approver` seat, a distinct
actor from the requester (`01a1cf1e-09dd-7580-99cc-de395f3e86cc`); the session wrote no `owner`,
`approved_by` or approval field — the engine recorded the approver from the actor identity.

- Phase advance (`architecture.phases_advance`) only when the phase's mandatory artefacts are
  approved; this unit does not advance a phase.
- The design pack is the document set in `docs/plans/merqi/M2/` and the published documents.

## 8. Non-functional requirements

- **Tenant isolation**: every row is RLS-scoped (the existing pattern); a cross-tenant read is a
  404/403, never a leak.
- **Determinism**: a render is reproducible from its plan; segment caching keys on the plan hash.
- **Secrets**: write-only end to end; never in a response, event, document or log.
- **Spend**: every paid call is licence-gated and budget-checked; an unconfigured destination is a
  visible typed refusal, never a guess.
- **Failure**: a stage refuses before dispatch when its action is unregistered; a partial run
  stores no false deliverable.

## 9. Deviations and risks

A deviation from D2/D4/D5/D6/D7/D9/D10 is a decision record, never a silent fork. The known risks
are carried by the units: the video live leg is blocked with evidence; the ASR has no word timing
(per-shot captions only); the five refused measurements are declared out with an owner decision;
the editor's W7/W8 work is on the #1749 lane.

## 10. References

`M1/capability-inventory.md`, `M1/procedure-inventory.md`, `M1/disposition-register.md`,
`M1/duplication-map.md`, `M1/drop-register.md`, `M5T/tool-estate-spec.md`,
`docs/plans/08-W2V-GAP-REGISTER.md`, `docs/plans/05-W2V-ABSORPTION.md`, the owner decisions of
2026-12-10, and the build units recorded in the programme backlog.
