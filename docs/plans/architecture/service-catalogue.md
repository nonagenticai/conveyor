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
families are those in [`docs/design/data/actions.json`](../../design/data/actions.json) (1420
actions, version 1) or §10.4/§12 of `docs/SPEC_V2.md`.

**Status is not here.** A service's built state is `docs/design/data/coverage.json`, never this
page (`docs/SPEC_V2.md` §0.2, §0.7). A project key below is a delivery mapping, not a claim that
the project is built.

**What changed from the model.** The model names 44 application-service rows, most of them a
single action family. This catalogue keeps that map intact and defines the **delivery service
set** — the services that carry a service-level BDD now — as 44 rows: every business service
from BS-01 to BS-17 and every application-service id AS-01 to AS-44 is covered, and all five
services the model §6 marks "BDD first" are included. The 26 ids that were deferred in the first
delivery now carry their BDDs in `docs/plans/architecture/services/` (the four passes are recorded
in §7.3), so no application-service id is deferred: §3.2 is empty (0 deferred ids). This is the
complete catalogue, stated, not a silent omission.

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
| **BS-10** | Marketing | C-10 | AS-31, AS-32 | AS-33 | `campaign.*` (27), `lead.*` (7) served; service BDD tested by `crates/actions/tests/campaign_lead.rs`; M4 delivery project row `proposed` (§7.2) |
| **BS-11** | Sales | C-11 | AS-33 | AS-10 | `sales.*` (2: `sales.advance`, `sales.approve`) served; C-11 `DEFERRED`; service BDD tested by `crates/actions/tests/sales_lead_order.rs`; M3 delivery project row `proposed` (§7.2) |
| **BS-12** | Content production | C-12 | AS-34–AS-37 | AS-40, AS-13 | produced artefact + content hash; QC evidence — `crates/produce/tests/qc.rs` |
| **BS-13** | Content analysis | C-13 | AS-38 | AS-34, AS-10 gate | an analysis result is evidence for a gate, not a score of our process — `crates/analysis/tests/content.rs` |
| **BS-14** | Website review and redesign | C-14 | AS-39 | AS-40 | redesign is produced, the runtime stays external — `crates/actions/tests/webdesign.rs` |
| **BS-15** | Web presence | C-15 | AS-40 | AS-32, AS-36 | publish is versioned and gated; the harness is external — `crates/api/tests/publish_action.rs` |
| **BS-16** | Knowledge and memory | C-16 | AS-41, AS-42 | AS-34, AS-38, AS-28 | a hit carries its pack and layer; a lesson needs two evidence refs — `crates/actions/tests/knowledge_binding.rs` |
| **BS-17** | Agent integration | C-17 | AS-43, AS-44 | external agent platform (R-E01) | task-level `projects.execute`; approvals as task input requests — `crates/actions/tests/mcp_tasks_contract.rs` |

## 3. Application layer — service catalogue

### 3.1 Delivery service set (44 services)

Each row is one capability slice, exposed by exactly one action family (§5, rule A1), with a
BDD file in `docs/plans/architecture/services/`.

| ID | Service | Capability | Provider resource | Exposed action family / rows | Consumer services | SLA / evidence | BDD |
|---|---|---|---|---|---|---|---|
| **AS-01** | Portfolio and in-flight read | C-01 | R-A01, R-A05 | `portfolios.*`, `portfolio.in_flight` | AS-02–AS-05, AS-08 | sync read/write; in-flight is one scoped read | [`AS-01`](services/AS-01-portfolio-and-in-flight.md) |
| **AS-02** | Programme, tranche and cadence | C-01 | R-A01, R-A05 | `programmes.*`, `tranches.*`, `programme_config.*`, `cadences.*` | AS-01, AS-03, AS-08, AS-20 | stream × tranche matrix; tranche retire needs a reason and refuses under review; config versioned; cadence demo writes one approval row | [`AS-02`](services/AS-02-programme-tranche-cadence.md) |
| **AS-03** | WBS, baseline, register and dependency | C-01 | R-A01, R-A05 | `wbs.*`, `baselines.*`, `registers.*`, `project_dependencies.*` | AS-08, AS-10, AS-29 | WBS edit after baseline needs an approved change; second baseline via change request; register change cannot be born approved; dependency cycle refused | [`AS-03`](services/AS-03-wbs-baseline-register.md) |
| **AS-04** | Benefits | C-01 | R-A01, R-A05 | `benefits.*` | AS-01, AS-08 | baselines, transition readings and evidence gate realization; read-only trace over the model graph and campaigns | [`AS-04`](services/AS-04-benefits.md) |
| **AS-05** | Capability register | C-01 | R-A01, R-A05 | `capabilities.*`, `capability_domains.*` | AS-04, AS-06, AS-07 | seven default domains; human-gated publish; portfolio roll-up by C-ID | [`AS-05`](services/AS-05-capability-register.md) |
| **AS-06** | Architecture repository and ADM | C-02 | R-A01, R-A05 | `architecture.*` | AS-07, AS-15, AS-08 | artefact/contract writes gated; phase advance checks mandatory artefacts | [`AS-06`](services/AS-06-architecture-repository-and-adm.md) |
| **AS-07** | Models, elements and views | C-02 | R-A01, R-A05 | `models.*`, `model_elements.*`, `model_relationships.*`, `model_views.*`, `view_objects.*`, `view_connections.*` | AS-06, AS-15 | canonical element keys and traces bindings; published content_hash anchors consumers | [`AS-07`](services/AS-07-models-and-views.md) |
| **AS-08** | Project lifecycle and PM | C-03 | R-A01, R-A05 | `projects.*`, `pm.*` | AS-09, AS-10, AS-03 | one row per transition; PM cannot approve its own gate | [`AS-08`](services/AS-08-project-lifecycle-and-pm.md) |
| **AS-09** | Delivery project record | C-03 | R-A01, R-A05 | `development_projects.*` | AS-08, AS-13, AS-29 | every step recorded in order, skipped step refused; red CI refuses the merge gate; implementer cannot decide; closure resolves CI run and merge sha | [`AS-09`](services/AS-09-delivery-project-record.md) |
| **AS-10** | Board and card | C-04 | R-A01, R-A05 | `cards.*`, `boards.*` | AS-11, AS-14, AS-17 | no transition without an action; spec get/put is the §5.8 contract | [`AS-10`](services/AS-10-board-and-card.md) |
| **AS-11** | Run | C-04 | R-A01, R-A05 | `runs.*` | AS-10, AS-13, AS-29 | executor and binding pinned at create; finished run refuses nudge; get names the driving job or null; stale edit writes nothing | [`AS-11`](services/AS-11-run.md) |
| **AS-12** | Approval | C-04 | R-A01, R-A05 | `approvals.*`, `approval_policies.*` | AS-09, AS-10, AS-29, AS-30 | gate names its computed target; requester cannot decide; destructive gate needs evidence or a recorded waiver; policy is tenant data with a strict default | [`AS-12`](services/AS-12-approval.md) |
| **AS-13** | Proof and evidence | C-04 | R-A01, R-A05 | `proofs.*` | AS-08, AS-09, AS-29, AS-30 | caller verdict ignored; attest derives facts and writes no certificate; tampered source refused; catalogue lists only tenant rows and names a missing index | [`AS-13`](services/AS-13-proof-and-evidence.md) |
| **AS-14** | Meeting | C-05 | R-A01, R-A05 | `meetings.*` | AS-15, AS-12, AS-10 | quorum/rule recompute; `close_item` writes one decision row per seat | [`AS-14`](services/AS-14-meeting.md) |
| **AS-15** | Architecture Board sitting | C-05 | R-A01, R-A05 | `architecture.board_*` | AS-06, AS-14 | draft body convenes only through its own decision; a sitting opens a meeting and approval, one decision per qualifying seat | [`AS-15`](services/AS-15-architecture-board-sitting.md) |
| **AS-16** | Position and authority | C-06 | R-A01, R-A05 | `positions.*`, `authority.*` | AS-17, AS-12, AS-18 | authority resolves to the lowest ancestor; `409 no_authority_in_chain` | [`AS-16`](services/AS-16-position-and-authority.md) |
| **AS-17** | RACI | C-06 | R-A01, R-A05 | `raci.*` | AS-14, AS-16, AS-18 | one accountable per subject; R without A refused; same holder A+R refused (D77 sole-holder exception); matrix reports completeness | [`AS-17`](services/AS-17-raci.md) |
| **AS-18** | Collaboration and messaging | C-06 | R-A01, R-A05 | `collaboration.*`, `messages.*` | AS-14, AS-17, AS-19 | review request records one verdict; consultation writes the addressee's C row; thread resolves into its card; vacant seat refused | [`AS-18`](services/AS-18-collaboration-and-messaging.md) |
| **AS-19** | Queues | C-06 | R-A01, R-A05 | `queues.*` | AS-07, AS-10, AS-14 | three computed queues over one predicate; working set is leased or running only; team queue reaches descendants plus R/A overlay; unknown seat 404 | [`AS-19`](services/AS-19-queues.md) |
| **AS-20** | Metrics and metering | C-07 | R-A01, R-A05 | `metrics.*`, `billing.*` | AS-21, AS-23, AS-24 | every figure recomputes from rows; reconciliation exact or incident | [`AS-20`](services/AS-20-metrics-and-metering.md) |
| **AS-21** | Eval and benchmark | C-07 | R-A01, R-A05 | `evals.*`, `eval_*`, `benchmark_*` | AS-20, AS-22, AS-23 | eval draft tenant-scoped, one event per transition; case never returns the answer key; ready needs two sign-offs, metric and locked split; sandbox path jail | [`AS-21`](services/AS-21-eval-and-benchmark.md) |
| **AS-22** | Coach | C-07 | R-A01, R-A05 | `coach.*` | AS-10, AS-20, AS-23 | interruption yields one coach card, one triage, one remedy; low confidence opens a human gate; repeat signature escalates; systemic class opens one measured kata | [`AS-22`](services/AS-22-coach.md) |
| **AS-23** | Kata | C-07 | R-A01, R-A05 | `kata.*` | AS-20, AS-24, AS-30 | unmeasurable kata not opened; prediction recorded before measurement; procedure change measured on held-out split; cannot approve its own adoption | [`AS-23`](services/AS-23-kata.md) |
| **AS-24** | Lessons | C-07 | R-A01, R-A05 | `lessons.*`, `programme_lessons.*` | AS-13, AS-20, AS-28 | two independent evidence refs required; human review promotes a source draft; proposing job cannot review; rejected lesson needs new evidence | [`AS-24`](services/AS-24-lessons.md) |
| **AS-25** | Tool estate and broker | C-08 | R-A01, R-A05 | `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*` | AS-26, AS-29, AS-30 | one `tool_call` row per call; invalid input refused pre-backend | [`AS-25`](services/AS-25-tool-estate-and-broker.md) |
| **AS-26** | Tool authoring | C-08 | R-A01, R-A05 | `tool_authoring.*` | AS-25, AS-27 | draft validated and replayed before publication; no passing replay refuses publication; write-bound job cannot publish a destructive tool; tenant toolkit promotion needs platform review | [`AS-26`](services/AS-26-tool-authoring.md) |
| **AS-27** | Credentials and endpoints | C-08 | R-A01, R-A05 | `secrets.*`, `service_endpoint.*` | AS-25, AS-26, AS-28, AS-30 | secret write-only, never returned; only tenant admin registers a service endpoint; unset model endpoint is a typed refusal; probe refuses unsafe destinations | [`AS-27`](services/AS-27-credentials-and-endpoints.md) |
| **AS-28** | Procedures and asset authoring | C-08 | R-A01, R-A05 | `procedures.*`, `authoring.*` | AS-25, AS-29, AS-36 | procedure versioned with If-Match, published and retired; one published and one draft per key; authoring job cannot review or publish; blocking question refuses review | [`AS-28`](services/AS-28-procedures-and-authoring.md) |
| **AS-29** | Development execution | C-09 | R-A01, R-A05 | `dev.*` | AS-30, AS-13, AS-08 | lane → PR → CI → merge → deploy → verify; rollback | [`AS-29`](services/AS-29-development-execution.md) |
| **AS-30** | Operations | C-09 | R-A01, R-A05 | `ops.*` | AS-13, AS-23, AS-29 | triage writes nothing; destructive cluster write needs approval; resolve links one postmortem and a systemic finding opens one kata; reads broker-only and fail closed | [`AS-30`](services/AS-30-operations.md) |
| **AS-31** | Marketing campaign and lead intake | C-10 | R-A01, R-A05 | `campaign.*` (27), `lead.*` (7) | AS-32, AS-33 | served families tested by `crates/actions/tests/campaign_lead.rs`; M4 delivery project row remains `proposed` (§7.2) | [`AS-31`](services/AS-31-marketing-campaign-and-lead-intake.md) |
| **AS-32** | Blog | C-10 | R-A01, R-A05 | `blog.*` | AS-31, AS-40 | start writes one brief idempotently; draft renders and refuses an unregistered citation; publish opens one branch, one commit and one PR, never a merge; retrieval verify refuses an unmerged PR | [`AS-32`](services/AS-32-blog.md) |
| **AS-33** | Sales lead-to-order | C-11 | R-A01, R-A05 | `sales.*` (2: `sales.advance`, `sales.approve`) | AS-10, AS-31 | served family tested by `crates/actions/tests/sales_lead_order.rs`; C-11 `DEFERRED`; M3 delivery project row remains `proposed` (§7.2) | [`AS-33`](services/AS-33-sales-lead-to-order.md) |
| **AS-34** | Production | C-12 | R-A01, R-A05 | `produce.*` | AS-35, AS-36, AS-37, AS-38, AS-40 | blueprint run follows its plan; QC fail fails step and run; drifted or secret-bearing package refused; still enqueues PNG render, non-image background refused | [`AS-34`](services/AS-34-production.md) |
| **AS-35** | Media and studio | C-12 | R-A01, R-A05 | `media.*`, `studio.*` | AS-34, AS-37, AS-40 | captions map transcript segments to shot-local cues; inspect enqueues one browser job; video project opens at revision 1, tenant-isolated; stale or locked timeline patch refused | [`AS-35`](services/AS-35-media-and-studio.md) |
| **AS-36** | Documents | C-12 | R-A01, R-A05 | `documents.*` | AS-34, AS-40 | publish records the deciding approval; bodyless publish refused; generated draft cannot compose to a card; HTML round-trips, binary body refused | [`AS-36`](services/AS-36-documents.md) |
| **AS-37** | Decks, sheets, music and speech | C-12 | R-A01, R-A05 | `decks.*`, `sheets.*`, `music.*`, `speech.*` | AS-34, AS-35, AS-36 | animated deck renders per-slide clips, failed clip degrades to still; workbook export/import round-trips; music needs attestation; voices read closed schema | [`AS-37`](services/AS-37-decks-sheets-music-speech.md) |
| **AS-38** | Analysis | C-13 | R-A01, R-A05 | `analyse.*` | AS-34, AS-36, AS-40 | page-reading runs on stored evidence, writes no row; two stored analyses compare, incomparable refused; critique exports PDF; unknown stage action refused | [`AS-38`](services/AS-38-analysis.md) |
| **AS-39** | Web design and scrape | C-14 | R-A01, R-A05 | `webdesign.*`, `webscraper.*` | AS-36, AS-40 | redesign stores a new HTML document, unusable answer refused; scraper paths and closed fields; unset destination is a typed refusal | [`AS-39`](services/AS-39-web-design-and-scrape.md) |
| **AS-40** | Publication seam | C-15 | R-A01, R-A05 | `publish.start`, `publish.status` | AS-32, AS-36, AS-39 | versioned, gated publish; harness external (R-E02) | [`AS-40`](services/AS-40-publication-seam.md) |
| **AS-41** | Knowledge query | C-16 | R-A01, R-A05 | `knowledge.query`, `retrieval.query` | AS-34, AS-38, AS-28 | a hit carries `pack` and `layer`; conveyor owns the binding, strata the bytes | [`AS-41`](services/AS-41-knowledge-query.md) |
| **AS-42** | Memory | C-16 | R-A01, R-A05 | `memory.*` | AS-10, AS-22, AS-41 | superseded memory keeps history, recall honours exclusion; expired hidden from recall; digest rebuild dry-run until confirmed; supersede same-card only | [`AS-42`](services/AS-42-memory.md) |
| **AS-43** | MCP task surface | C-17 | R-A01, R-A05 | `projects.execute` | external agent platform, AS-44 | task-level contract; approvals as task input requests; no fourth surface | [`AS-43`](services/AS-43-mcp-task-surface.md) |
| **AS-44** | Channels and agent capability | C-17 | R-A01, R-A05 | `channels.*`, `capability_agents.*` | AS-16, AS-18, AS-43 | channel binding refuses a missing secret; inbound reply is the mapped principal's decision; policy matrix never grants eval sign-off; capability agent within spec behind If-Match | [`AS-44`](services/AS-44-channels-and-agent-capability.md) |

### 3.2 Deferred application-service ids (0)

No application-service id is deferred. Every model row AS-01–AS-44 is delivered in §3.1; the four
BDD passes that closed this section are recorded in §7.3.

| ID | Service | Action family | Delivering project |
|---|---|---|---|
| — | — | — | — |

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
| AS-02 Programme, tranche and cadence | T1, T10 | T0 spine |
| AS-03 WBS, baseline, register and dependency | T1 | T0 spine; T1 programme rows |
| AS-04 Benefits | T1, T10 | T0 spine; T1 programme rows |
| AS-05 Capability register | T1, T16 | T1, T2 |
| AS-06 Architecture repository and ADM | T9 | T1, T3 |
| AS-07 Models, elements and views | T9 | T1, T2; TS-02 object storage |
| AS-08 Project lifecycle and PM | T3, T6 | T0, T1, T2 |
| AS-09 Delivery project record | T6 | T0, T1 |
| AS-10 Board and card | T0, T1 | the run/approval primitives |
| AS-11 Run | T0 | the run/approval primitives |
| AS-12 Approval | T0 | T0 spine |
| AS-13 Proof and evidence | T1 | T0, T1 |
| AS-14 Meeting | T19, T19F | T1, T2, T3 |
| AS-15 Architecture Board sitting | T9, T19F | T1, T3, T19 |
| AS-16 Position and authority | T20 | T0, T1, T2 |
| AS-17 RACI | T20 | AS-16 authority |
| AS-18 Collaboration and messaging | T20 | T0, T1; AS-16 |
| AS-19 Queues | T20 | T0, T1; AS-16 |
| AS-20 Metrics and metering | T11 | the run/approval ledger |
| AS-21 Eval and benchmark | S17–S20, T11 | T11 ledger |
| AS-22 Coach | T4 | T10; AS-20 |
| AS-23 Kata | T5 | T11; AS-20 |
| AS-24 Lessons | T8 | T1; AS-20 |
| AS-25 Tool estate and broker | T13, T14, T15 | T2 |
| AS-26 Tool authoring | T15 | T13, T14; AS-25 |
| AS-27 Credentials and endpoints | S09, M5T, T13, T15 | T2; AS-25 |
| AS-28 Procedures and asset authoring | T16, T17 | T2; AS-25 |
| AS-29 Development execution | T6, T13, T16 | T5, T13 |
| AS-30 Operations | T7 | T13; TS-08 |
| AS-31 Marketing campaign and lead intake | M1–M4 (definition M0) | families served; service BDD tests exist; M4 delivery project row `proposed` — see §7.2 |
| AS-32 Blog | BLOG-PROGRAMME | T17; AS-40 |
| AS-33 Sales lead-to-order | M3, M6 | family served (`sales.*` 2); C-11 `DEFERRED`; service BDD tests exist; M3 delivery project row `proposed` — see §7.2 |
| AS-34 Production | M5A, M5T | M1/M2; TS-04, TS-08 |
| AS-35 Media and studio | M5V, ASSET | T2; TS-02 |
| AS-36 Documents | S09, T17 | T17; TS-02 |
| AS-37 Decks, sheets, music and speech | M5T | M5A; TS-02 |
| AS-38 Analysis | M5B | TS-04, TS-06 |
| AS-39 Web design and scrape | M5C, W1 | TS-04, TS-08 |
| AS-40 Publication seam | W1 (unit #2457) | T17, M1/M2 definition increment; external harness R-E02 |
| AS-41 Knowledge query | T8, T16 | T2, T13; strata R-T06 |
| AS-42 Memory | T8, T16 | T8; TS-06 |
| AS-43 MCP task surface | A1 | T0, T19; Keycloak R-T07 |
| AS-44 Channels and agent capability | A1, T19 | T0, T19; TS-07 |

### 7.2 Marketing and sales services: families served, acceptance tests exist, delivery projects still proposed

- **AS-31 Marketing campaign and lead intake.** `campaign.*` (27, including `campaign.create`,
  `campaign.get`, `campaign.list`) and `lead.*` (7) exist in `actions.json` (1420 actions,
  version 1). The target is a pull-based campaign service whose leads are typed rows. The service
  BDD in `services/AS-31-marketing-campaign-and-lead-intake.md` now names real tests in
  `crates/actions/tests/campaign_lead.rs` (module `campaign_lead` of the `integration` target);
  no Verify line is `to create`. The delivery project row M4 in `programme.json` remains
  `proposed` (deferred, adm_phase A, issue #2454), so the M4 delivery has not delivered or
  measured a service. The interim contract is a typed card: `cards.create` plus
  `custom_fields.set_value`, with no outbound message.
- **AS-33 Sales lead-to-order.** `sales.*` (2: `sales.advance`, `sales.approve`) exists in
  `actions.json`. The target is a governed lead-to-order service that moves a qualified lead
  through a published sales procedure. C-11 is `DEFERRED`. The service BDD in
  `services/AS-33-sales-lead-to-order.md` now names real tests in
  `crates/actions/tests/sales_lead_order.rs` (module `sales_lead_order` of the `integration`
  target); no Verify line is `to create`. The delivery project row M3 in `programme.json` remains
  `proposed` (deferred, adm_phase A, issue #2453). The typed-card substitution (`cards.*` +
  `custom_fields.*` + a card type) is still to be decided (M3/M6).
- Both remain prerequisites for BS-10/BS-11 acceptance: the action families exist in the census
  and the service BDD tests exist, but the M3 and M4 delivery project rows remain `proposed` and
  have not delivered a measured service (`future-state.md` §3.4), so no delivery unit can claim a
  proven service until the M3/M4 measured triple is non-zero.

### 7.3 Deferred BDD split (closed)

The 0 deferred ids in §3.2 are closed: all 44 application-service ids now carry a BDD in §3.1.
The four passes that delivered the former 26 deferred ids, each one issue, are retained as the
record:

1. **Organisation and delivery spine** — AS-02, AS-03, AS-09, AS-11, AS-12, AS-13, AS-17, AS-18,
   AS-19.
2. **Improvement and tooling** — AS-21, AS-22, AS-23, AS-24, AS-26, AS-27, AS-28, AS-30, AS-42.
3. **Content and web** — AS-32, AS-34, AS-35, AS-36, AS-37, AS-38, AS-39 (BS-12–BS-14).
4. **Agent integration remainder** — AS-44.

## 8. What this catalogue does not claim

- **Not a new store or model.** It is a view over the capability model and `actions.json`; no
  table, endpoint or action is added (AP-11, AP-09).
- **Not delivery status.** Built state is `coverage.json`; a project key is a mapping.
- **Not a full BDD corpus.** Forty-four services carry a BDD here; the other 0 application-service
  ids remain deferred (§3.2, §7.3).
- **Not the product runtimes, the website harness or the agent platform.** The conveyor authors
  and publishes; it owns none of them (`docs/SPEC_V2.md` §0.4, §0.6, D81, D82).


## 9. Canonical owner map (A2, 2026-12-26)

The delivering sets in §7.1 name supporting and historical projects; the single canonical owner
project of every application service, business service, component, technology node, data object,
data context, interface and technology standard is recorded in
`a2-trace-matrix.json` `owners` (138 entries; checked by `scripts/check-architecture-trace.py`).
Where §7.1 names more than one delivering project, the first column below is the one canonical
owner; the rest are supporting.

Corrected 2026-12-30 (#4073): three subjects moved out of T13, because T13's approved contracts and
the code do not carry them. Two stay with T13, with a note. The reason for each is the `note` of its `owners` entry.

- **AS-27 is split in the code.** S09 delivered `secrets.*`; M5T delivered `service_endpoint.*`,
  which seals its token in the same secret store. S09 is the canonical owner; T13 adds only the
  binding-scoped credential aliases.
- **IF-inference → S16**: SPEC_V2 §10.2 names D23, S16's inference ledger, as the contract of this seam.
- **context:inference stays with T13, not settled.** It holds 29 tables of several projects. S16 owns
  the model-call record in it. No approved record names one owner for the whole context.
- **R-E03 stays with T13** for the connection through the broker, not for the external systems. T14
  imported the estate's toolkits onto it.
- **R-T04 → S16 is a recommendation.** No approved contract claims the router; the owner's
  confirmation is open.

| Application service | Canonical owner project | Supporting projects |
|---|---|---|
| AS-01 | T1 | T10 |
| AS-02 | T10 | T1 |
| AS-03 | T1 | — |
| AS-04 | T10 | T1 |
| AS-05 | T1 | — |
| AS-06 | T9 | — |
| AS-07 | T9 | — |
| AS-08 | T3 | T6 |
| AS-09 | T6 | — |
| AS-10 | T0 | T1 |
| AS-11 | T0 | — |
| AS-12 | T0 | — |
| AS-13 | T1 | — |
| AS-14 | T19 | T19F |
| AS-15 | T9 | T19F |
| AS-16 | T20 | — |
| AS-17 | T20 | — |
| AS-18 | T20 | — |
| AS-19 | T20 | — |
| AS-20 | T11 | — |
| AS-21 | S17 | S19, S20, T11 |
| AS-22 | T4 | — |
| AS-23 | T5 | — |
| AS-24 | T8 | — |
| AS-25 | T13 | — |
| AS-26 | T15 | — |
| AS-27 | S09 | M5T, T13, T15 |
| AS-28 | T17 | T16 |
| AS-29 | T6 | T13, T16 |
| AS-30 | T7 | — |
| AS-31 | M4 | M1, M0 |
| AS-32 | BLOG-PROGRAMME | — |
| AS-33 | M3 | M6 |
| AS-34 | M5A | M5T |
| AS-35 | M5V | ASSET |
| AS-36 | S09 | T17 |
| AS-37 | M5T | M5A |
| AS-38 | M5B | — |
| AS-39 | M5C | W1 |
| AS-40 | W1 | — |
| AS-41 | T8 | T16 |
| AS-42 | T8 | — |
| AS-43 | A1 | — |
| AS-44 | A1 | S06d, T19 |

| Business service | Canonical owner project | | |
|---|---|---|---|
| BS-01 | T10 | | |
| BS-02 | T9 | | |
| BS-03 | T3 | | |
| BS-04 | T0 | | |
| BS-05 | T19 | | |
| BS-06 | T20 | | |
| BS-07 | T5 | | |
| BS-08 | T13 | | |
| BS-09 | T6 | | |
| BS-10 | M4 | | |
| BS-11 | M3 | | |
| BS-12 | M5A | | |
| BS-13 | M5B | | |
| BS-14 | M5C | | |
| BS-15 | W1 | | |
| BS-16 | T8 | | |
| BS-17 | A1 | | |

| Resource | Kind | Canonical owner project |
|---|---|---|
| R-A01 | application-component | T0 |
| R-A02 | application-component | T18 |
| R-A03 | application-component | GEMBA-WALK |
| R-A04 | application-component | M5V |
| R-A05 | application-component | T0 |
| R-A06 | application-component | T0 |
| R-T01 | technology-node-service | PLATFORM |
| R-T02 | technology-node-service | T0 |
| R-T03 | technology-node-service | PLATFORM |
| R-T04 | technology-node-service | S16 |
| R-T05 | technology-node-service | T2 |
| R-T06 | technology-node-service | T8 |
| R-T07 | technology-node-service | PLATFORM |
| R-T08 | technology-node-service | PLATFORM |
| R-T09 | technology-node-service | T11 |
| R-D01 | data-object | T0 |
| R-D02 | data-object | T0 |
| R-D03 | data-object | T0 |
| R-D04 | data-object | T1 |
| R-D05 | data-object | T10 |
| R-D06 | data-object | T9 |
| R-D07 | data-object | T20 |
| R-D08 | data-object | T2 |
| R-D09 | data-object | T1 |
| R-D10 | data-object | S09 |
| R-D11 | data-object | T13 |
| R-D12 | data-object | T8 |
| R-E01 | external-system | A1 |
| R-E02 | external-system | W1 |
| R-E03 | external-system | T13 |
| R-E04 | external-system | none (reference only) |
| R-E05 | external-system | M0 |

| Subject | Kind | Canonical owner project |
|---|---|---|
| context:architecture | data-context | T9 |
| context:benchmark | data-context | S17 |
| context:benefits | data-context | T10 |
| context:delivery | data-context | T1 |
| context:eval | data-context | S19 |
| context:inference | data-context | T13 |
| context:kata | data-context | T5 |
| context:knowledge | data-context | T8 |
| context:licensing | data-context | T11 |
| context:operations | data-context | T7 |
| context:organisation | data-context | T0 |
| context:spine | data-context | T0 |
| context:work | data-context | T0 |
| TECH-STD-01 | technology-standard | T9 |
| TECH-STD-02 | technology-standard | T9 |
| TECH-STD-03 | technology-standard | T9 |
| TECH-STD-04 | technology-standard | T9 |
| TECH-STD-05 | technology-standard | T9 |
| TECH-STD-06 | technology-standard | T9 |
| TECH-STD-07 | technology-standard | T9 |
| TECH-STD-08 | technology-standard | T9 |
| TECH-STD-09 | technology-standard | T9 |
| TECH-STD-10 | technology-standard | T9 |
| TECH-STD-11 | technology-standard | T9 |
| TECH-STD-12 | technology-standard | T9 |
| TECH-STD-13 | technology-standard | T9 |
| TECH-STD-14 | technology-standard | T9 |
| TECH-STD-15 | technology-standard | T9 |
| TECH-STD-16 | technology-standard | T9 |
| TECH-STD-17 | technology-standard | T9 |
| TECH-STD-18 | technology-standard | T9 |
| TECH-STD-19 | technology-standard | T9 |
| TECH-STD-20 | technology-standard | PLATFORM |
| IF-web-ui | interface | T18 |
| IF-walk | interface | GEMBA-WALK |
| IF-mcp | interface | A1 |
| IF-publish | interface | W1 |
| IF-inference | interface | S16 |
| IF-laya | interface | T2 |
| IF-strata | interface | T8 |
| IF-identity | interface | PLATFORM |
| IF-licensing | interface | T11 |
| IF-storage | interface | T0 |
| IF-event-bus | interface | T0 |
| IF-k8s-ops | interface | PLATFORM |

## Surfaces

The catalogue is consumed through the three interaction surfaces only (SPEC_V2 §0.3, D83): the
Leptos web UI (`apps/web`), the Bevy Gemba Walk (`apps/walk`) and MCP (`/mcp`). A service is
reached through a surface; no service is a fourth surface.
