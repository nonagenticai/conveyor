---
document: architecture/service-catalogue
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, T20, C1, C2
rationale: a service-oriented catalogue derived from the capability model's layered service map, with a contract per service, composition rules and the delivery mapping, so each application service can be delivered as a BDD unit.
---

# Service catalogue — service-oriented architecture

This catalogue turns the layered service map in
[`capability-model.md`](capability-model.md) §5 into a service-oriented architecture: business,
application and technology services, the rules that compose them, the contract each service
honours, and the delivery project that builds it. It is a derivation of that model and
[`programme-architecture.md`](programme-architecture.md), not a second model: the capabilities are
`C-01`–`C-17` (§2 of the capability model), the resources are `R-A*`/`R-T*` (§3), and the action
families are those in [`docs/design/data/actions.json`](../../design/data/actions.json) (1382
actions, version 1) or §10.4/§12 of `docs/SPEC_V2.md`.

**Status is not here.** A service's built state is `docs/design/data/coverage.json`, never this
page (`docs/SPEC_V2.md` §0.2, §0.7). A project key below is a delivery mapping, not a claim that
the project is built.

**What changed from the model.** The model names 44 application-service rows, most of them a
single action family. This catalogue keeps that map intact but defines the **delivery service
set** — the services that carry a service-level BDD now — as 18 rows, chosen so every
business service from BS-01 to BS-11 and BS-15 to BS-17 is covered, all five services the model
§6 marks "BDD first" are included, and the three remaining business services (BS-12–BS-14,
content and web) form one clean later pass. The other 26 application-service ids stay in the map
as **deferred**, each with the `to create` path its BDD will land at (§3.2). This is a scoped
first delivery, stated, not a silent omission.

## 1. Layers and reading rules

| ArchiMate layer | This catalogue's rows | Provider of the row |
|---|---|---|
| Business | `BS-01`–`BS-17` — what a seat or job can invoke | an application service, never a technology service |
| Application | `AS-nn` — one capability slice exposed by one action family | `apps/server` (R-A01), `crates/actions` (R-A05), `apps/web`/`apps/walk` (R-A02/R-A03) |
| Technology | `TS-01`–`TS-09` — infrastructure capabilities | a node or external technology service (R-T*) |

A row is **exposed** when its action family is in `actions.json`; it is **`ABSENT`** when the
spec names an intent the registry does not serve. An ABSENT row is a design target with an
observable BDD, never a callable service. At HEAD every listed application service has a family
(`capability-model.md` §5); AS-31 and AS-33 have served families while their delivery projects
M3/M4 remain unmeasured (§7.2).

## 2. Business layer — business service catalogue

A business service is what a seat or job invokes to get a capability outcome. It is realised by
one or more application services; it never calls a technology service directly (§5, rule B2).

| ID | Business service | Capability | Realising application services | Consumer | SLA / evidence |
|---|---|---|---|---|---|
| **BS-01** | Portfolio and programme | C-01 | AS-01–AS-05 | operator UI, PM (AS-08) | synchronous read/write; in-flight set recomputes from rows — `crates/actions/tests/portfolio.rs` |
| **BS-02** | Architecture management (ADM) | C-02 | AS-06, AS-07 | AS-08 design gate, AS-15 | artefact/contract writes are gated; every phase advance names its mandatory artefacts — `crates/actions/tests/togaf_phase_g.rs` |
| **BS-03** | Project delivery | C-03 | AS-08, AS-09 | AS-10, AS-14 | one row per lifecycle transition; self-approval refused — `crates/actions/tests/project_types.rs` |
| **BS-04** | Work-package completion | C-04 | AS-10–AS-13 | AS-14, AS-29 | no transition without an action; no completion without evidence — `crates/actions/tests/board.rs` |
| **BS-05** | Decision forums | C-05 | AS-14, AS-15 | AS-12, AS-10 | quorum and decision rule recompute per item; one decision row per qualifying seat — `crates/api/tests/meetings_decision.rs` |
| **BS-06** | Accountability (RACI) | C-06 | AS-16–AS-19 | AS-12, AS-14, AS-08 | one accountable seat per subject; `R ≠ A` unless the D77 exception holds — `crates/actions/tests/raci.rs` |
| **BS-07** | Measurement and improvement | C-07 | AS-20–AS-24 | AS-23, AS-08 | every metric recomputes from rows; adoption needs an instrument — `crates/actions/tests/metrics.rs` |
| **BS-08** | Tool governance | C-08 | AS-25–AS-28 | AS-29, AS-30 | every call is one `tool_call` row; schema-invalid input refused before the backend — `crates/actions/tests/tool_platform.rs` |
| **BS-09** | Software delivery | C-09 | AS-29, AS-30 | AS-13, AS-08 | lane → PR → CI → merge → deploy → verify; rollback tested — `crates/actions/tests/dev_family.rs` |
| **BS-10** | Marketing | C-10 | AS-31, AS-32 | AS-33 | `campaign.*` (3), `lead.*` (7) served; M4 `planned` — 0 actions / 0 modules / 0 tables measured; typed-card contract and BDD acceptance pending (§7.2) |
| **BS-11** | Sales | C-11 | AS-33 | AS-10 | `sales.*` (2: `sales.advance`, `sales.approve`) served; C-11 `DEFERRED`; M3 `unproven` — 0 actions / 0 modules / 0 tables measured (§7.2) |
| **BS-12** | Content production | C-12 | AS-34–AS-37 | AS-40, AS-13 | produced artefact + content hash; QC evidence — `crates/produce/tests/qc.rs` |
| **BS-13** | Content analysis | C-13 | AS-38 | AS-34, AS-10 gate | an analysis result is evidence for a gate, not a score of our process — `crates/analysis/tests/content.rs` |
| **BS-14** | Website review and redesign | C-14 | AS-39 | AS-40 | redesign is produced, the runtime stays external — `crates/actions/tests/webdesign.rs` |
| **BS-15** | Web presence | C-15 | AS-40 | AS-32, AS-36 | publish is versioned and gated; the harness is external — `crates/api/tests/publish_action.rs` |
| **BS-16** | Knowledge and memory | C-16 | AS-41, AS-42 | AS-34, AS-38, AS-28 | a hit carries its pack and layer; a lesson needs two evidence refs — `crates/actions/tests/knowledge_binding.rs` |
| **BS-17** | Agent integration | C-17 | AS-43, AS-44 | external agent platform (R-E01) | task-level `projects.execute`; approvals as task input requests — `crates/actions/tests/mcp_tasks_contract.rs` |

## 3. Application layer — service catalogue

### 3.1 Delivery service set (18 services)

Each row is one capability slice, exposed by exactly one action family (§5, rule A1), with a
BDD file in `docs/plans/architecture/services/`.

| ID | Service | Capability | Provider resource | Exposed action family / rows | Consumer services | SLA / evidence | BDD |
|---|---|---|---|---|---|---|---|
| **AS-01** | Portfolio and in-flight read | C-01 | R-A01, R-A05 | `portfolios.*`, `portfolio.in_flight` | AS-02–AS-05, AS-08 | sync read/write; in-flight is one scoped read | [`AS-01`](services/AS-01-portfolio-and-in-flight.md) |
| **AS-04** | Benefits | C-01 | R-A01, R-A05 | `benefits.*` | AS-01, AS-08 | baselines, transition readings and evidence gate realization; read-only trace over the model graph and campaigns | [`AS-04`](services/AS-04-benefits.md) |
| **AS-05** | Capability register | C-01 | R-A01, R-A05 | `capabilities.*`, `capability_domains.*` | AS-04, AS-06, AS-07 | seven default domains; human-gated publish; portfolio roll-up by C-ID | [`AS-05`](services/AS-05-capability-register.md) |
| **AS-06** | Architecture repository and ADM | C-02 | R-A01, R-A05 | `architecture.*` | AS-07, AS-15, AS-08 | artefact/contract writes gated; phase advance checks mandatory artefacts | [`AS-06`](services/AS-06-architecture-repository-and-adm.md) |
| **AS-07** | Models, elements and views | C-02 | R-A01, R-A05 | `models.*`, `model_elements.*`, `model_relationships.*`, `model_views.*`, `view_objects.*`, `view_connections.*` | AS-06, AS-15 | canonical element keys and traces bindings; published content_hash anchors consumers | [`AS-07`](services/AS-07-models-and-views.md) |
| **AS-08** | Project lifecycle and PM | C-03 | R-A01, R-A05 | `projects.*`, `pm.*` | AS-09, AS-10, AS-03 | one row per transition; PM cannot approve its own gate | [`AS-08`](services/AS-08-project-lifecycle-and-pm.md) |
| **AS-10** | Board and card | C-04 | R-A01, R-A05 | `cards.*`, `boards.*` | AS-11, AS-14, AS-17 | no transition without an action; spec get/put is the §5.8 contract | [`AS-10`](services/AS-10-board-and-card.md) |
| **AS-14** | Meeting | C-05 | R-A01, R-A05 | `meetings.*` | AS-15, AS-12, AS-10 | quorum/rule recompute; `close_item` writes one decision row per seat | [`AS-14`](services/AS-14-meeting.md) |
| **AS-15** | Architecture Board sitting | C-05 | R-A01, R-A05 | `architecture.board_*` | AS-06, AS-14 | draft body convenes only through its own decision; a sitting opens a meeting and approval, one decision per qualifying seat | [`AS-15`](services/AS-15-architecture-board-sitting.md) |
| **AS-16** | Position and authority | C-06 | R-A01, R-A05 | `positions.*`, `authority.*` | AS-17, AS-12, AS-18 | authority resolves to the lowest ancestor; `409 no_authority_in_chain` | [`AS-16`](services/AS-16-position-and-authority.md) |
| **AS-20** | Metrics and metering | C-07 | R-A01, R-A05 | `metrics.*`, `billing.*` | AS-21, AS-23, AS-24 | every figure recomputes from rows; reconciliation exact or incident | [`AS-20`](services/AS-20-metrics-and-metering.md) |
| **AS-25** | Tool estate and broker | C-08 | R-A01, R-A05 | `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*` | AS-26, AS-29, AS-30 | one `tool_call` row per call; invalid input refused pre-backend | [`AS-25`](services/AS-25-tool-estate-and-broker.md) |
| **AS-29** | Development execution | C-09 | R-A01, R-A05 | `dev.*` | AS-30, AS-13, AS-08 | lane → PR → CI → merge → deploy → verify; rollback | [`AS-29`](services/AS-29-development-execution.md) |
| **AS-31** | Marketing campaign and lead intake | C-10 | R-A01, R-A05 | `campaign.*` (3), `lead.*` (7) | AS-32, AS-33 | families served in `actions.json`; BDD Verify lines `to create` until M4 builds them (M4 `planned`, 0/0/0) | [`AS-31`](services/AS-31-marketing-campaign-and-lead-intake.md) |
| **AS-33** | Sales lead-to-order | C-11 | R-A01, R-A05 | `sales.*` (2: `sales.advance`, `sales.approve`) | AS-10, AS-31 | family served in `actions.json`; C-11 `DEFERRED`; BDD Verify lines `to create` until M3 builds them (M3 `unproven`, 0/0/0) | [`AS-33`](services/AS-33-sales-lead-to-order.md) |
| **AS-40** | Publication seam | C-15 | R-A01, R-A05 | `publish.start`, `publish.status` | AS-32, AS-36, AS-39 | versioned, gated publish; harness external (R-E02) | [`AS-40`](services/AS-40-publication-seam.md) |
| **AS-41** | Knowledge query | C-16 | R-A01, R-A05 | `knowledge.query`, `retrieval.query` | AS-34, AS-38, AS-28 | a hit carries `pack` and `layer`; conveyor owns the binding, strata the bytes | [`AS-41`](services/AS-41-knowledge-query.md) |
| **AS-43** | MCP task surface | C-17 | R-A01, R-A05 | `projects.execute` | external agent platform, AS-44 | task-level contract; approvals as task input requests; no fourth surface | [`AS-43`](services/AS-43-mcp-task-surface.md) |

### 3.2 Deferred application-service ids (26)

These keep their model row and action family; each gets a service-level BDD in a later pass at the
named `to create` path. They are not ABSENT — the family exists.

| ID | Service | Action family | Delivering project | BDD path (to create) |
|---|---|---|---|---|
| AS-02 | Programme, tranche and cadence | `programmes.*`, `tranches.*`, `programme_config.*`, `cadences.*` | T1, T10 | `services/AS-02-programme-tranche-cadence.md` |
| AS-03 | WBS, baseline, register and dependency | `wbs.*`, `baselines.*`, `registers.*`, `project_dependencies.*` | T1 | `services/AS-03-wbs-baseline-register.md` |
| AS-09 | Delivery project record | `development_projects.*` | T6 | `services/AS-09-delivery-project-record.md` |
| AS-11 | Run | `runs.*` | T0 | `services/AS-11-run.md` |
| AS-12 | Approval | `approvals.*`, `approval_policies.*` | T0 | `services/AS-12-approval.md` |
| AS-13 | Proof and evidence | `proofs.*` | T1 | `services/AS-13-proof-and-evidence.md` |
| AS-17 | RACI | `raci.*` | T20 | `services/AS-17-raci.md` |
| AS-18 | Collaboration and messaging | `collaboration.*`, `messages.*` | T20 | `services/AS-18-collaboration-and-messaging.md` |
| AS-19 | Queues | `queues.*` | T20 | `services/AS-19-queues.md` |
| AS-21 | Eval and benchmark | `evals.*`, `eval_*`, `benchmark_*` | S17–S20, T11 | `services/AS-21-eval-and-benchmark.md` |
| AS-22 | Coach | `coach.*` | T4 | `services/AS-22-coach.md` |
| AS-23 | Kata | `kata.*` | T5 | `services/AS-23-kata.md` |
| AS-24 | Lessons | `lessons.*`, `programme_lessons.*` | T8 | `services/AS-24-lessons.md` |
| AS-26 | Tool authoring | `tool_authoring.*` | T15 | `services/AS-26-tool-authoring.md` |
| AS-27 | Credentials and endpoints | `secrets.*`, `service_endpoint.*` | T13, T15 | `services/AS-27-credentials-and-endpoints.md` |
| AS-28 | Procedures and asset authoring | `procedures.*`, `authoring.*` | T16, T17 | `services/AS-28-procedures-and-authoring.md` |
| AS-30 | Operations | `ops.*` | T7 | `services/AS-30-operations.md` |
| AS-32 | Blog | `blog.*` | BLOG-PROGRAMME | `services/AS-32-blog.md` |
| AS-34 | Production | `produce.*` | M5A, M5T | `services/AS-34-production.md` |
| AS-35 | Media and studio | `media.*`, `studio.*` | M5V, ASSET | `services/AS-35-media-and-studio.md` |
| AS-36 | Documents | `documents.*` | S09, T17 | `services/AS-36-documents.md` |
| AS-37 | Decks, sheets, music and speech | `decks.*`, `sheets.*`, `music.*`, `speech.*` | M5T | `services/AS-37-decks-sheets-music-speech.md` |
| AS-38 | Analysis | `analyse.*` | M5B | `services/AS-38-analysis.md` |
| AS-39 | Web design and scrape | `webdesign.*`, `webscraper.*` | M5C, W1 | `services/AS-39-web-design-and-scrape.md` |
| AS-42 | Memory | `memory.*` | T8, T16 | `services/AS-42-memory.md` |
| AS-44 | Channels and agent capability | `channels.*`, `capability_agents.*` | A1, T19 | `services/AS-44-channels-and-agent-capability.md` |

## 4. Technology layer — technology service catalogue

| ID | Technology service | Supports capabilities | Provider resource | Exposed action family / mediation | Consumer application services | SLA / evidence |
|---|---|---|---|---|---|---|
| **TS-01** | Application database | C-01–C-17 | R-T01 PostgreSQL 19 | mediated — no public family; one schema | all AS | durable system of record; a down database refuses all writes — `crates/store/tests/` |
| **TS-02** | Object storage | C-02, C-12, C-15 | R-T02 MinIO | `storage.get`, `storage.put` | AS-06, AS-13, AS-34, AS-36, AS-40 | content hash and size cap; tenant-prefixed key — `crates/actions/tests/storage_actions.rs` |
| **TS-03** | Event bus | C-04, C-09 | R-T03 Redis | mediated — a nudge, never the record | AS-10, AS-11, AS-29 | at-least-once nudge; the row is the truth — `crates/actions/tests/bus_delivery.rs` |
| **TS-04** | Text generation | C-07, C-10–C-13 | R-T04 inference-router | `inference.chat` | AS-21, AS-31, AS-32, AS-34, AS-38, AS-39 | every call ledgered and budgeted; refuse on missing budget — `crates/actions/tests/inference_refusal.rs` |
| **TS-05** | System-1 choice/score | C-07, C-05 | R-T05 laya | `laya.classify`, `laya.judge` | AS-14, AS-21 | a System-1 result has no state transition — `crates/actions/tests/decision_ladder.rs` |
| **TS-06** | Domain knowledge | C-16, C-13 | R-T06 strata | `knowledge.query`, `retrieval.query` | AS-41, AS-42, AS-38 | strata owns bytes/embeddings; conveyor pins the pack ref — `crates/actions/tests/knowledge_binding.rs` |
| **TS-07** | Identity | C-06, C-17 | R-T07 Keycloak | mediated — session and scopes | AS-16, AS-43, AS-44 | tenant scope on every action; unauthenticated call refused — `crates/actions/tests/browser_auth.rs` |
| **TS-08** | Workload / operations | C-09 | R-T08 Kubernetes | `ops.*` | AS-29, AS-30 | namespaced authority; destructive effect gated — `crates/actions/tests/ops_write.rs` |
| **TS-09** | Entitlement and metering | C-01, C-07 | R-T09 licenses / billing_service | `billing.rollup`, `billing.summary`, `metrics.usage` | AS-20, AS-29 | reconciliation exact or opens an incident — `crates/actions/tests/metrics.rs` |

## 5. Composition rules

These are what make the catalogue a service architecture rather than a table of actions.

| ID | Rule | Consequence |
|---|---|---|
| **A1** | One service = one capability slice = one action family. | A service's BDD names every row it exposes; a row appears in exactly one service. |
| **A2** | A service mutates only through the action registry. | No handler, job or prompt writes a row directly; every transition is an `ActionSpec` (`docs/SPEC_V2.md` §10.4). |
| **B1** | A business service is realised by application services. | A business service never names a technology node as its provider. |
| **B2** | A business service never bypasses the application layer. | It cannot call a technology service directly; it invokes an action family. |
| **T1** | A technology service is reached only through an application service or the broker. | No prompt holds a host, a bucket key or a raw credential. |
| **D1** | One record per fact; services join by pinned reference. | A service never copies another service's row; it stores the id and the version. |
| **D2** | Every read and write is tenant-scoped. | A cross-tenant read is a refusal, not an empty result. |
| **D3** | Fail closed on missing configuration. | Refusal happens before the first backend or model call, naming the missing key. |
| **D4** | No second store, no second workflow engine. | A service adds no table outside its capability slice and no engine beside the one run path. |
| **D5** | No completion without evidence. | A service that can close work must record its proof and make it retrievable. |
| **D6** | The executor never approves its own work. | Where one human is the only member, the D77 sole-holder exception is cited explicitly. |
| **D7** | Every model call is ledgered and budgeted. | A model-calling service refuses when its budget is exhausted. |
| **D8** | An ABSENT family is not callable. | The service is a design target; its BDD describes intended behaviour and its Verify is `to create`. |

The eight model invariants `INV-SVC-1`–`INV-SVC-8` in `capability-model.md` §6 are the test
oracle for these rules; a service BDD cites the invariant each scenario proves.

## 6. Service contract

Every service honours the same four-part contract. A service that cannot state all four is not
ready to be a delivery unit.

| Part | What it states | Test |
|---|---|---|
| **Input** | the caller's seat, the tenant scope, the action name and the closed input schema | a schema-invalid input is `422` before any handler runs |
| **Output** | the typed row(s) written or read, the event recorded, and the pinned references returned | exactly one row per fact; the response carries ids, never copies |
| **Refusal** | the typed error for missing authority, missing configuration, stale binding or an invalid transition | the refusal writes no row and emits no success event |
| **Evidence** | the row, event or proof the call leaves, retrievable by id | the evidence is what the DoD row checks, not a log line |

**Per-service refusal vocabulary.** `403 forbidden` (authority), `409 <reason>` (state or
precondition, e.g. `job_binding_stale`, `accountable_exists`, `no_authority_in_chain`),
`422 <reason>` (schema or policy), `503`/config refusal (missing configuration). A service may add
a reason only if its BDD names it and a test asserts it.

## 7. Delivery mapping

### 7.1 Which project delivers which service

| Service | Delivering project(s) | Prerequisite |
|---|---|---|
| AS-01 Portfolio and in-flight | T1, T10 | T0 spine |
| AS-04 Benefits | T1, T10 | T0 spine; T1 programme rows |
| AS-05 Capability register | T1, T16 | T1, T2 |
| AS-06 Architecture repository and ADM | T9 | T1, T3 |
| AS-07 Models, elements and views | T9 | T1, T2; TS-02 object storage |
| AS-08 Project lifecycle and PM | T3, T6 | T0, T1, T2 |
| AS-10 Board and card | T0, T1 | the run/approval primitives |
| AS-14 Meeting | T19, T19F | T1, T2, T3 |
| AS-15 Architecture Board sitting | T9, T19F | T1, T3, T19 |
| AS-16 Position and authority | T20 | T0, T1, T2 |
| AS-20 Metrics and metering | T11 | the run/approval ledger |
| AS-25 Tool estate and broker | T13, T14, T15 | T2 |
| AS-29 Development execution | T6, T13, T16 | T5, T13 |
| AS-31 Marketing campaign and lead intake | M1–M4 (definition M0) | families exist (`campaign.*` 3, `lead.*` 7); contract and BDD acceptance pending — see §7.2 |
| AS-33 Sales lead-to-order | M3, M6 | family exists (`sales.*` 2); C-11 `DEFERRED`; acceptance pending — see §7.2 |
| AS-40 Publication seam | W1 (unit #2457) | T17, M1/M2 definition increment; external harness R-E02 |
| AS-41 Knowledge query | T8, T16 | T2, T13; strata R-T06 |
| AS-43 MCP task surface | A1 | T0, T19; Keycloak R-T07 |

### 7.2 Marketing and sales services: families exist, acceptance pending

- **AS-31 Marketing campaign and lead intake.** `campaign.*` (3: `campaign.create`,
  `campaign.get`, `campaign.list`) and `lead.*` (7) exist in `actions.json` (1382 actions,
  version 1). The target is a pull-based campaign service whose leads are typed rows. The
  delivery project M4 still measures 0 actions / 0 modules / 0 tables (`planned`), so the BDD in
  `services/AS-31-marketing-campaign-and-lead-intake.md` describes the intended service and its
  Verify lines remain `to create` until M4 builds them. The interim contract is a typed card:
  `cards.create` plus `custom_fields.set_value`, with no outbound message.
- **AS-33 Sales lead-to-order.** `sales.*` (2: `sales.advance`, `sales.approve`) exists in
  `actions.json`. The target is a governed lead-to-order service that moves a qualified lead
  through a published sales procedure. C-11 is `DEFERRED` and the delivery project M3 still
  measures 0 actions / 0 modules / 0 tables (`unproven`); the BDD describes the intended
  observable behaviour and its Verify lines remain `to create` until M3 builds them. The
  typed-card substitution (`cards.*` + `custom_fields.*` + a card type) is still to be decided
  (M3/M6).
- Both remain prerequisites for BS-10/BS-11 acceptance: the action families exist in the census,
  but M3 and M4 have not delivered a measured service (`future-state.md` §3.4), so no delivery
  unit can claim a proven service until the BDD acceptance and the M3/M4 measured triple are
  non-zero.

### 7.3 Deferred BDD split

The 26 deferred ids in §3.2 are grouped into four BDD passes, each one issue:

1. **Organisation and delivery spine** — AS-02, AS-03, AS-09, AS-11, AS-12, AS-13, AS-17, AS-18,
   AS-19.
2. **Improvement and tooling** — AS-21, AS-22, AS-23, AS-24, AS-26, AS-27, AS-28, AS-30, AS-42.
3. **Content and web** — AS-32, AS-34, AS-35, AS-36, AS-37, AS-38, AS-39 (BS-12–BS-14).
4. **Agent integration remainder** — AS-44.

## 8. What this catalogue does not claim

- **Not a new store or model.** It is a view over the capability model and `actions.json`; no
  table, endpoint or action is added (AP-11, AP-09).
- **Not delivery status.** Built state is `coverage.json`; a project key is a mapping.
- **Not a full BDD corpus.** Eighteen services carry a BDD here; the other 26 are listed with the
  exact path their BDD will land at, and the split is §7.3.
- **Not the product runtimes, the website harness or the agent platform.** The conveyor authors
  and publishes; it owns none of them (`docs/SPEC_V2.md` §0.4, §0.6, D81, D82).


## Surfaces

The catalogue is consumed through the three interaction surfaces only (SPEC_V2 §0.3, D83): the
Leptos web UI (`apps/web`), the Bevy Gemba Walk (`apps/walk`) and MCP (`/mcp`). A service is
reached through a surface; no service is a fourth surface.
