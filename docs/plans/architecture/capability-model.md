---
document: architecture/capability-model
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, T20, C1, C2
rationale: an ArchiMate 3.2 capability model that relates each business capability to the resources that enable it, so a layered service map can feed a service-oriented architecture and a per-service BDD.
---

# Capability model — ArchiMate 3.2

This page is a **projection of the live capability catalogue** — the `capability` aggregate rows in
the database — not the source of truth. The catalogue is **24 defined** capabilities `C-01…C-24`,
of which **24 are the active catalogue** (`C-01…C-24`) once C-U1 (#3147) lands; `C-11` opened
with M3 on 2026-12-27 and `C-23`/`C-24` are the two capabilities the owner added on 2026-12-27. The seven L1 capability domains
(`strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`,
`market_content`, `measurement_data`, `platform_tools`) are seeded per-tenant platform defaults
that tenants may relabel and extend; the authoritative decision is
`docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md`
§3. The five `docs/SPEC_V2.md` §0.2 items are programme delivery areas (project groupings), not
capability domains.

This page also projects the resources that realise the capabilities and the layered service map
between them. It is a **model document**, not a `models.*` row: the ArchiMate artefact is authored
and published under a delivery project's ADM unit (`archimate-modeller` skill; §8.1), and this page
is the derivation it will be checked against. The two diagrams are
[`capability-resource-map.mmd`](../../design/architecture/diagrams/capability-resource-map.mmd) and
[`layered-services.mmd`](../../design/architecture/diagrams/layered-services.mmd).

## 1. Scope, method and layers

**Envelope.** The conveyor is one multi-agent framework that carries strategy → tactical programme
and architecture management → operational project execution → work-package completion, for its own
estate and the product applications its tenants own (`docs/SPEC_V2.md` §0.1, §0.2, D80). The model
stops at that envelope: it projects the live capability catalogue (`C-01…C-24`; 24 defined, 24
active once C-U1 (#3147) lands), not capabilities the organisation might one day want.

**Layers used.**

| ArchiMate layer | How it is used here | Source |
|---|---|---|
| **Strategy** | the four-layer outcome chain and the capability aggregate | `docs/SPEC_V2.md` §0.1, §0.2 |
| **Business** | business capabilities, business services and the human seats that own them | §0.1, §4.1, §4.7, §6 |
| **Application** | the one binary's components, application services and data objects | §2, §10.3, §10.4 |
| **Technology** | nodes and technology services the application runs on | §10.1, §10.6, §11 |
| **Implementation & Migration** | **delivery mapping only** — a project key is a `work_package`, an absent service is a `gap`. Never a modelled capability. | §12, §8.1 |

**Method.** Each capability is named only where the spec or a plan names it; each resource is named
only where a spec section or a resolving repository path supports it. Relationship direction is
semantic: `source → target` points realizer → realized for `realization`, and holder → held for
`access`/`assignment` (`archimate-modeller` skill). The kinds used are the profile's 11, never a
free-text kind.

**What the relationship kinds mean in this model.**

| Kind | Reading |
|---|---|
| `realization` | an application component or business service makes the capability behave |
| `serving` | a technology node or external system provides a service the capability consumes |
| `assignment` | a human seat or job is accountable for performing the capability |
| `access` | a component or capability reads or writes a data object |

**Status is not here.** Live status is the coverage record (`docs/design/data/coverage.json`) and the
programme seed (`seed/programme.json`), per §0.2/§0.7. A project key in this model is a delivery
mapping, not a claim that the project is built.

## 2. Capability catalogue (projection)

The projection of the live catalogue: **24 defined** (`C-01…C-24`), **24 active**
(`C-01…C-24`) once C-U1 (#3147) lands (`C-11` opened with M3 on 2026-12-27; `C-23` and `C-24` are
the owner's 2026-12-27 additions; the migrations seed no C-01…C-24 rows at this head). The catalogue is authoritative in the `capability` rows; this table is its checked
projection. Maturity is the §8.1 0–5 scale (none, initial, under development, defined, managed,
measured).

| ID | Capability | Definition (one sentence) | Owner seat / job | Delivered by | Maturity target |
|---|---|---|---|---|---|
| **C-01** | Portfolio and programme management | Holds the portfolio, programme, tranche, WBS and baseline rows that set what is in flight and how it is reviewed. | SRO, BCM, programme manager (§0.1) | T1, T10, T11 | 4 — managed |
| **C-02** | Enterprise architecture design (ADM) | Runs the tailored TOGAF ADM (Preliminary, A–H) over the profile-legal `models.*` graph and `architecture_artifact` repository, producing model-backed artefacts, plateaus and architecture contracts. | programme architect; Architecture Board (§0.1, §8.1) | T9, T19F, T20 | 4 — managed |
| **C-03** | Project delivery | Charters, plans, baselines, gates and closes a project of any project type. | project manager; PM job (§0.1, §6.1) | T3, T6, T10 | 4 — managed |
| **C-04** | Work-package completion | Carries a work package as a §5.8 story, Gherkin acceptance, INVEST readiness and acceptance DoD through card, run, approval and evidence. | the bound job; implementer seat (§0.1, §5.8) | T0, T1, T18, PROMPT-PARTS, OPENPLANNER-V2-DEMO-PACKAGE-ASSE, PROCESS-FLOW-PROBE-2026-12-24 | 5 — measured |
| **C-05** | Decision forums | Convenes a typed meeting that resolves agenda items into approvals, with quorum, decision rule and minutes. | meeting chair — accountable seat (R-H12); `governance_body` convener (§6.8) | T19, T19F | 4 — managed |
| **C-06** | Accountability assignment (RACI) | Names one accountable and at least one responsible seat per subject, with the solver and delegation that resolve who may decide. | accountable seat (RACI `A`); position holder (§4.7, D70–D77) | T20 | 4 — managed |
| **C-07** | Measurement and improvement | Baselines process performance, analyses measured deviation, versions a configuration change and records the adoption decision (the CMMI-5 loop). | quality manager; kata owner (§0.1, §6.3, §9) | T5, T11, S17–S21, C1, C2 | 5 — measured |
| **C-08** | Tool governance | Owns the tool estate — toolkit versions, bindings, credential profiles, effect classes and the `tool_call` ledger — through one broker. | toolkit owner per service — accountable seat (R-H12) (§11.2, §11.3) | T13, T14, T15, M5T | 4 — managed |
| **C-09** | Software delivery | Runs a development project through lane → PR → CI → review → merge → deploy → live verify, with rollback; operates incidents, runbooks and postmortems. | development job; release manager seat (R-H12); release gate (§6.4, §5.2) | T6, T13, T16 | 4 — managed |
| **C-10** | Marketing | Turns a tenant brief into pull-based campaign and content work whose leads are typed cards. | accountable seat (R-H12); marketing role (§0.2) | M4, BLOG-PROGRAMME, BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING | 3 — defined |
| **C-11** | Sales | Turns a qualified lead into a governed typed sales card and runs the sales procedure. | accountable seat (R-H12); sales role (§0.2) | M3 | 3 — defined |
| **C-12** | Content production | Produces text, documents, stills and audio, and the asset and editing studio around them (website content belongs to C-15). | accountable seat (R-H12); content production role (§0.2) | M5A, M5V, BLOG-PROGRAMME | 4 — managed |
| **C-13** | Content analysis | Analyses the content it was asked to look at — QC, performance and research — as evidence for a gate. | accountable seat (R-H12); content analysis role (§0.2; §10.4.1) | M5B | 4 — managed |
| **C-14** | Website review and redesign | Reviews an existing site or application and produces a redesign, without owning the runtime. | accountable seat (R-H12); website review role (§0.2, D82) | M5C | 3 — defined |
| **C-15** | Web presence | Authors a page spec, reviews it and publishes versioned content into the shared website harness. | accountable seat (R-H12); web presence role (§0.4, D82) | W1 | 3 — defined |
| **C-16** | Knowledge and memory | Pins knowledge packs, queries domain knowledge and promotes lessons into reviewed organisational memory. | knowledge owner — accountable seat (R-H12); knowledge job (§7.6, §9.1) | T8, T16, S15 | 4 — managed |
| **C-17** | Agent integration | Serves the agent platform as an MCP consumer and binds agent capabilities through channels, without absorbing its runtime. | accountable seat (R-H12); channel owner (§0.3, §10.2, D81) | A1, S06b, S06c, S06d | 4 — managed |
| **C-18** | Strategy and motivation modelling *(NEW)* | Authors, validates and publishes the Motivation and Strategy layers in one profile-legal `models.*` graph, and traces each element to the operational record it governs. | programme architect; `strategy-architect` | T9, M8; C-U1, C-U4, C-U6, C-U7, C-U9 | 4 — managed |
| **C-19** | Architecture governance and compliance *(NEW)* | Decides and enforces architecture: Board sittings, phase gates, Phase-G compliance reviews, waivers and principle conformance. | Architecture Board; programme architect; independent approver | T9, T19F, T20 | 4 — managed |
| **C-20** | Capability-based planning *(NEW)* | Holds the capability catalogue, value streams and courses of action as the planning unit and traces COA → architecture contract → work package → delivery unit → evidence → benefit. | programme manager; programme architect; SRO/BCM; Board | T1, T9, T10; C-U1, C-U6, C-U9 | 4 — managed |
| **C-21** | Benefits realisation management *(NEW)* | Defines benefit profiles and the benefits map, measures baselines and targets, plans transitions and records whether operational improvement was realised. | BCM; SRO accepts realisation | T10, T11, M1; C-U5 | 4 — managed |
| **C-22** | Data architecture and ownership *(NEW)* | Holds the canonical data entity catalogue, ownership, classification, retention, lineage, master-data identity and quality rules as one governed Phase-C model. | data owner/steward (R-H12); programme architect (R-H04) | C2, T9, T11 | 4 — managed |
| **C-23** | Research *(NEW)* | Runs a field-neutral research capability — protocol, corpus, evidence, appraisal, synthesis, publication — as conveyor rows, actions and profiles. | accountable seat (R-H12); research lead | RESEARCH | 4 — managed |
| **C-24** | HR staffing *(NEW)* | Runs a staffing case from role research through candidate review to an approved hire and seat binding under the HR desk authority boundary. | accountable seat (R-H12); HR desk owner | GEMBA-WALK | 3 — defined |

**L1 default capability domains (seeded per-tenant platform defaults, tenant-editable).**
`strategy_architecture` (C-18, C-02, C-19, C-20); `programme_benefits` (C-01, C-21);
`organisation_governance` (C-05, C-06, C-24); `delivery_operations` (C-03, C-04, C-09); `market_content`
(C-10…C-15); `measurement_data` (C-07, C-16, C-22, C-23); `platform_tools` (C-08, C-17).

## 3. Resource catalogue

### 3.1 Application components

| ID | Resource | Kind | Source |
|---|---|---|---|
| **R-A01** | `apps/server` — the one binary: action registry, domain, workflow, executors, broker, instruments | application component | §0.3, §10.6; path resolves |
| **R-A02** | `apps/web` — the Leptos operator UI | application component | §0.3, §10.5; path resolves |
| **R-A03** | `apps/walk` — the Bevy Gemba Walk client | application component | §0.3, §10.5.11; ADR 0021; path resolves |
| **R-A04** | `apps/media` — the media tool backend | application component | §10.1 (media path); path resolves |
| **R-A05** | `crates/actions` — the `ActionSpec` registry and action families | application component | §8.1, §10.4; path resolves |
| **R-A06** | `crates/bus` — the Redis event bus / outbox relay | application component | §10.6; path resolves |

### 3.2 Technology nodes and services

| ID | Resource | Kind | Source |
|---|---|---|---|
| **R-T01** | PostgreSQL 19 — the only system of record for conveyor rows | node / technology service | §1.4, §10.1, §10.6 |
| **R-T02** | MinIO — object storage for document bytes under tenant prefixes | node / technology service | §10.1, §11.10 |
| **R-T03** | Redis — the event bus (a nudge, never the record) | node | §10.6 |
| **R-T04** | inference-router — L2 text generation | technology service | §10.1, §10.2, §7.1 |
| **R-T05** | laya — System-1 choice and score service | technology service | §7.2, §10.2 |
| **R-T06** | strata (`strata_ingest` / `strata_rag`) — domain-knowledge bytes and embeddings | technology service | §10.1, §10.2, §7.6 |
| **R-T07** | Keycloak — identity | technology service | §10.2 |
| **R-T08** | Kubernetes cluster — the workload, reached only through the ops toolkit | node | §10.1, §10.6, §11.2 |
| **R-T09** | `licenses` / `billing_service` — entitlement, charging and metering reconciliation | technology service | §10.1, §11.9 |

### 3.3 Data objects

| ID | Resource | Kind | Source |
|---|---|---|---|
| **R-D01** | Organisation spine: `industry`, `department`, `job_catalogue`, `job_release` | data object | §4.1, §10.3 |
| **R-D02** | `job_binding` — position to pinned release/capability/procedure/executor | data object | §4.4, §10.3 |
| **R-D03** | Work rows: `card`, `run`, `approval` | data object | §2, §5, §10.3 |
| **R-D04** | Project/programme rows: `project`, `wbs_node`, `project_baseline`, `programme_tranche`, `programme_cadence` | data object | §5.1, §8.2–§8.3, §10.3 |
| **R-D05** | Benefit rows: `benefit_profile`, `benefit_link`, `benefit_transition` | data object | §8.3, §10.3 |
| **R-D06** | Governance rows: `architecture_artifact`, `architecture_contract`, `governance_body` (T9, `migrations/0054_architecture.sql`); meeting rows: `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance`, `meeting_position` (T19, `migrations/0065_meetings.sql`) | data object | §8.1, §6.8, §10.3 |
| **R-D07** | Position rows: `position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread` | data object | §4.7, §10.3 |
| **R-D08** | Decision rows: `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement` | data object | §7, §10.3 |
| **R-D09** | Procedure and capability rows: `procedure`, `procedure_step`, `capability` | data object | §5.6, §10.3 |
| **R-D10** | Document and bytes: `document` + one MinIO object | data object | §10.1, §11.10 |
| **R-D11** | Tool estate rows: `tool`, `toolkit`, `tool_binding`, `tool_call` | data object | §11.8 |
| **R-D12** | `lesson` — organisational memory proposal and promotion state | data object | §9.1, §10.3 |

### 3.4 Human seats and jobs

| ID | Resource | Kind | Source |
|---|---|---|---|
| **R-H01** | SRO — sponsoring group seat | business actor | §0.1, §8.3 |
| **R-H02** | BCM — benefits realization seat | business actor | §0.1, §8.3 |
| **R-H03** | programme manager | business actor | §0.1, §8.3 |
| **R-H04** | programme architect | business actor | §0.1, §8.1 |
| **R-H05** | PMO lead and quality manager | business actor | §0.1, §8.1 |
| **R-H06** | project manager and PM job | business actor | §0.1, §6.1 |
| **R-H07** | kanban coach | business actor | §6.2 |
| **R-H08** | kata owner | business actor | §6.3 |
| **R-H09** | operations / SRE seat | business actor | §6.5 |
| **R-H10** | implementer seat / bound job | business actor | §0.1, §4.2 |
| **R-H11** | tenant seat holder | business actor | §4.7; T20 |
| **R-H12** | accountable seat (RACI `A`) | business actor | §4.7 |

### 3.5 External systems

| ID | Resource | Kind | Source |
|---|---|---|---|
| **R-E01** | the agent platform — a separate product and MCP consumer; no shared runtime | external system | §0.3, §0.6, §10.1; D81 |
| **R-E02** | the shared website harness — scaffolding and hosting the conveyor publishes into | external system | §0.4; D82 |
| **R-E03** | the coding fleet and the tool backends (w2v, AHTAPol, k8s/git APIs) | external system | §10.1, §11.2 |
| **R-E04** | the owner's private development fleet — reference input only, never a dependency | external system | `docs/plans/reuse/fleet-reference-inputs.md`; programme-architecture §12 |
| **R-E05** | the product applications — merqi.nl, raisemytickets.com, the w2v media estate | external system | §0.4; D82 |

## 4. Capability → resource realization matrix

One row per base envelope capability (C-01…C-17); the added capabilities (C-18…C-24) are projected
in §2 and their resource realisation stays with the model binding units.
The relationship kind is tagged on each resource. Where a capability has no application component
of its own, its realisation is the shared `apps/server` registry plus a business service — the
absence of a dedicated component is stated, not hidden.

| Capability | Realizing resources (kind) |
|---|---|
| **C-01** | R-A01 (realization), R-A05 (realization), R-D04 (access), R-D05 (access), R-H01/R-H02/R-H03 (assignment), R-T01 (serving), R-T09 (serving) |
| **C-02** | R-A01 (realization), R-A05 (realization), R-D06 (access), R-H04/R-H05 (assignment), R-T01 (serving), R-T02 (serving) |
| **C-03** | R-A01 (realization), R-D03 (access), R-D04 (access), R-H06 (assignment), R-T01 (serving) |
| **C-04** | R-A01 (realization), R-A02/R-A03 (serving), R-D03 (access), R-D09 (access), R-H10 (assignment), R-T01 (serving), R-T03 (serving) |
| **C-05** | R-A01 (realization), R-A02 (serving), R-D03 (access), R-D06 (access), R-H11 (assignment), R-T01 (serving) |
| **C-06** | R-A01 (realization), R-A02 (serving), R-D07 (access), R-H12 (assignment), R-T01 (serving) |
| **C-07** | R-A01 (realization), R-D08 (access), R-D11 (access), R-H05/R-H07/R-H08 (assignment), R-T01 (serving), R-T09 (serving) |
| **C-08** | R-A01 (realization), R-D11 (access), R-E03 (serving), R-T01 (serving), R-T02 (serving) |
| **C-09** | R-A01 (realization), R-D03 (access), R-E03 (serving), R-T01 (serving), R-T08 (serving) |
| **C-10** | R-A01 (realization), R-A04 (serving), R-D03 (access), R-D10 (access), R-E02 (serving), R-E05 (serving), R-T04 (serving), R-T08 (serving) |
| **C-11** | R-A01 (realization), R-D03 (access), R-E01 (serving), R-E05 (serving), R-T01 (serving) |
| **C-12** | R-A01 (realization), R-A04 (serving), R-D10 (access), R-E05 (serving), R-T02 (serving), R-T04 (serving), R-T08 (serving) |
| **C-13** | R-A01 (realization), R-A04 (serving), R-D10 (access), R-T01 (serving), R-T04 (serving), R-T06 (serving), R-T08 (serving) |
| **C-14** | R-A01 (realization), R-A02 (serving), R-A04 (serving), R-D10 (access), R-E02 (serving), R-T01 (serving), R-T04 (serving), R-T08 (serving) |
| **C-15** | R-A01 (realization), R-D10 (access), R-E02 (serving), R-E05 (serving), R-T01 (serving), R-T02 (serving) |
| **C-16** | R-A01 (realization), R-D12 (access), R-H08 (assignment), R-T01 (serving), R-T06 (serving) |
| **C-17** | R-A01 (realization), R-D01 (access), R-D03 (access), R-E01 (serving), R-H11 (assignment), R-T01 (serving), R-T07 (serving) |

**Cross-cutting technology services.** R-T01 (PostgreSQL, TS-01), R-T03 (Redis event bus, TS-03),
R-T07 (Keycloak identity, TS-07) and R-T08 (Kubernetes workload, TS-08) serve **every**
capability: every capability is tenant-authenticated by Keycloak, reads or writes conveyor rows in
PostgreSQL and runs on the cluster, with durable effects carried by the outbox/Redis nudge. They
are not repeated in every row of the matrix; the edges above are the capability-specific ones.

Two further services are capability-specific rather than cross-cutting and are recorded here as
serving statements (not matrix rows, because the draft model pins its assignment edges to the
table): **R-T05 laya** (TS-05) serves the decision-ladder capabilities **C-02, C-04, C-06 and
C-17**; **R-T09 licenses / billing_service** (TS-09) serves **C-08, C-11 and C-12** for
entitlement and metering (`resource-gap-analysis.md` P1-02, P1-03). **R-A04 `apps/media`** is an
application component (not a technology service) hosted on TS-08; the service rows below name it
as the provider beside their technology services.

## 5. Layered service map

Business service → application service → technology service. **Every application service names the
action family that exposes it**, taken from `docs/design/data/actions.json` (1420 actions, version 1)
or, where the spec names an action the registry does not yet serve, from §10.4/§12. A service with
no action family would be marked **`ABSENT — gap`**; at HEAD every listed service has a family.

### 5.1 Organisational management

| Business service | Application service | Action family | Technology services |
|---|---|---|---|
| **BS-01** Portfolio and programme (C-01) | AS-01 Portfolio and in-flight read | `portfolios.*`, `portfolio.in_flight` | TS-01 |
| | AS-02 Programme, tranche and cadence | `programmes.*`, `tranches.*`, `programme_config.*`, `cadences.*` | TS-01 |
| | AS-03 WBS, baseline, register and dependency | `wbs.*`, `baselines.*`, `registers.*`, `project_dependencies.*` | TS-01 |
| | AS-04 Benefits | `benefits.*` | TS-01 |
| | AS-05 Capability register | `capabilities.*`, `capability_domains.*` | TS-01 |
| **BS-02** Architecture management (C-02) | AS-06 Architecture repository and ADM | `architecture.*` | TS-01, TS-02 |
| | AS-07 Models, elements and views | `models.*`, `model_elements.*`, `model_relationships.*`, `model_views.*`, `view_objects.*`, `view_connections.*` | TS-01, TS-02 |
| **BS-03** Project delivery (C-03) | AS-08 Project lifecycle and PM | `projects.*`, `pm.*` | TS-01 |
| | AS-09 Delivery project record | `development_projects.*` | TS-01 |
| **BS-04** Work-package completion (C-04) | AS-10 Board and card | `cards.*`, `boards.*` | TS-01, TS-03 |
| | AS-11 Run | `runs.*` | TS-01, TS-03 |
| | AS-12 Approval | `approvals.*`, `approval_policies.*` | TS-01 |
| | AS-13 Proof and evidence | `proofs.*` | TS-01, TS-02 |
| **BS-05** Decision forums (C-05) | AS-14 Meeting | `meetings.*` | TS-01 |
| | AS-15 Architecture Board sitting | `architecture.board_*` | TS-01 |
| **BS-06** Accountability / RACI (C-06) | AS-16 Position and authority | `positions.*`, `authority.*` | TS-01 |
| | AS-17 RACI | `raci.*` | TS-01 |
| | AS-18 Collaboration and messaging | `collaboration.*`, `messages.*` | TS-01 |
| | AS-19 Queues | `queues.*` | TS-01 |

### 5.2 Improvement, tooling and delivery

| Business service | Application service | Action family | Technology services |
|---|---|---|---|
| **BS-07** Measurement and improvement (C-07) | AS-20 Metrics and metering | `metrics.*`, `billing.*` | TS-01, TS-09 |
| | AS-21 Eval and benchmark | `evals.*`, `eval_*`, `benchmark_*` | TS-01, TS-04, TS-05 |
| | AS-22 Coach | `coach.*` | TS-01 |
| | AS-23 Kata | `kata.*` | TS-01 |
| | AS-24 Lessons | `lessons.*`, `programme_lessons.*` | TS-01 |
| **BS-08** Tool governance (C-08) | AS-25 Tool estate and broker | `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*` | TS-01, TS-08 |
| | AS-26 Tool authoring | `tool_authoring.*` | TS-01 |
| | AS-27 Credentials and endpoints | `secrets.*`, `service_endpoint.*` | TS-01, TS-07 |
| | AS-28 Procedures and asset authoring | `procedures.*`, `authoring.*` | TS-01, TS-02 |
| **BS-09** Software delivery (C-09) | AS-29 Development execution | `dev.*` | TS-01, TS-08 |
| | AS-30 Operations | `ops.*` | TS-01, TS-08 |

### 5.3 Marketing, sales, content and web

| Business service | Application service | Action family | Technology services |
|---|---|---|---|
| **BS-10** Marketing (C-10) | AS-31 Marketing campaign and lead intake | `campaign.*` (27), `lead.*` (7) | TS-01 |
| | AS-32 Blog | `blog.*` | TS-01, TS-02, TS-04 |
| **BS-11** Sales (C-11) | AS-33 Sales lead-to-order | `sales.*` (2: `sales.advance`, `sales.approve`) | TS-01 |
| **BS-12** Content production (C-12) | AS-34 Production — provider R-A04 (`apps/media`) | `produce.*` | TS-04, TS-08 |
| | AS-35 Media and studio — provider R-A04 (`apps/media`) | `media.*`, `studio.*` | TS-02, TS-08 |
| | AS-36 Documents | `documents.*` | TS-01, TS-02 |
| | AS-37 Decks, sheets, music and speech | `decks.*`, `sheets.*`, `music.*`, `speech.*` | TS-01, TS-02 |
| **BS-13** Content analysis (C-13) | AS-38 Analysis — provider R-A04 (`apps/media`) | `analyse.*` | TS-04, TS-06, TS-08 |
| **BS-14** Website review and redesign (C-14) | AS-39 Web design and scrape — provider R-A04 (`apps/media`) | `webdesign.*`, `webscraper.*` | TS-04, TS-08 |
| **BS-15** Web presence (C-15) | AS-40 Publication seam | `publish.start`, `publish.status` | TS-01, TS-02, R-E02 |

### 5.4 Knowledge, memory and agent integration

| Business service | Application service | Action family | Technology services |
|---|---|---|---|
| **BS-16** Knowledge and memory (C-16) | AS-41 Knowledge query | `knowledge.query`, `retrieval.query` | TS-01, TS-04, TS-06 |
| | AS-42 Memory | `memory.*` | TS-01, TS-06 |
| **BS-17** Agent integration (C-17) | AS-43 MCP task surface | `projects.execute` | TS-01, TS-07 |
| | AS-44 Channels and agent capability | `channels.*`, `capability_agents.*` | TS-01, TS-07 |

**Technology services.**

| ID | Technology service | Node | Source |
|---|---|---|---|
| TS-01 | Application database | R-T01 PostgreSQL 19 | §10.1, §10.6 |
| TS-02 | Object storage | R-T02 MinIO | §10.1, §11.10 |
| TS-03 | Event bus | R-T03 Redis | §10.6 |
| TS-04 | Text generation | R-T04 inference-router | §10.2, §7.1 |
| TS-05 | System-1 choice/score | R-T05 laya | §7.2 |
| TS-06 | Domain knowledge | R-T06 strata | §7.6, §10.2 |
| TS-07 | Identity | R-T07 Keycloak | §10.2 |
| TS-08 | Workload / operations | R-T08 Kubernetes | §10.1, §11.2 |
| TS-09 | Entitlement and metering | R-T09 licenses / billing_service | §10.1, §11.9 |

## 6. BDD handoff

Each application service in §5 is the unit a service-oriented architecture and its BDD are built
against. The template below is the per-service contract; a service may not be called delivered until
each scenario has a `@verify` id that a command or probe can resolve.

**User story.**

```
As a <seat or job from the catalogue>
I want <the application service and its action family>
So that <the capability outcome it realizes>
```

**Gherkin template.**

```gherkin
Feature: <application service name>
  # source: docs/plans/architecture/capability-model.md §5 (<AS-id>); action family <family>

  @verify=svc-<as-id>-1
  Scenario: happy path
    Given a tenant-scoped <row> exists under the <capability> contract
    When <action family call> is invoked by an authorised seat
    Then exactly one <typed row> is written and one event is recorded

  @verify=svc-<as-id>-2
  Scenario: refusal
    Given a caller without the required authority or a schema-invalid input
    When <action family call> is invoked
    Then the call is refused with a typed error and no row is written

  @verify=svc-<as-id>-3
  Scenario: fail-closed
    Given the service's required configuration is missing
    When <action family call> is invoked
    Then the call fails before any backend or model call, naming the missing configuration
```

**INV-Service criteria** — every service scenario set asserts these invariants, or cites the service
scenario that carries the exception.

| ID | Invariant | Source |
|---|---|---|
| INV-SVC-1 | One record per fact; joined by pinned reference, never copied | AP-11, §3 |
| INV-SVC-2 | No state transition without a typed action; no mutation bypasses the registry | AP-02, §10.4 |
| INV-SVC-3 | Every read and write is tenant-scoped (RLS) | §10.3 |
| INV-SVC-4 | Fail closed on missing configuration, before the first model call or action | AP-07, §3 |
| INV-SVC-5 | No second store and no second workflow engine | AP-11, AP-09, §5.8 |
| INV-SVC-6 | No completion without evidence | AP-02, §5.4 |
| INV-SVC-7 | The executor never approves its own work (the D77 sole-holder exception only) | AP-03, §5.4 |
| INV-SVC-8 | Every model call is ledgered and budgeted | AP-08, §7.5 |

**Service-level BDDs (delivered).** Every application service has a service-level BDD: 44
documents with 177 `@verify` scenarios in `docs/plans/architecture/services/` (`AS-01`–`AS-44`),
recorded in `service-catalogue.md` §3.1 (44 served) with §3.2 empty (0 deferred) and asserted by
`scripts/ci/tests/arch_service_bdd.sh` (`SVCBDD.2`). No service BDD `Verify:` line is `to create`.
The five services formerly listed as needing a BDD first all carry their BDD:

1. **AS-31 Marketing campaign and lead intake** — `services/AS-31-marketing-campaign-and-lead-intake.md`; action families `campaign.*` and `lead.*` are served and the scenarios are verified by `crates/actions/tests/campaign_lead.rs`; the M4 delivery project row remains `proposed` (not a measured delivery).
2. **AS-33 Sales lead-to-order** — `services/AS-33-sales-lead-to-order.md`; action family `sales.*` is served and the scenarios are verified by `crates/actions/tests/sales_lead_order.rs`; C-11 opened with M3 on 2026-12-27 and the M3 delivery project row remains `proposed`.
3. **AS-40 Publication seam** (W1, unit #2457) — `services/AS-40-publication-seam.md`.
4. **AS-43 MCP task surface** (A1) — `services/AS-43-mcp-task-surface.md`.
5. **AS-41 Knowledge query** (T8/T16) — `services/AS-41-knowledge-query.md`.

## 7. What the model does not claim

- **Not a full ArchiMate metamodel.** The `conveyor-archimate-3.2-v1` profile carries 61 element
  kinds / 11 relationship kinds and all 61 registered concepts are admitted (none deferred; owner
  decision 2026-12-22) (`archimate-modeller` skill; §8.6). This page models only the Motivation
  and Strategy kinds it cites; the profile is wider than this model.
- **No `models.*` row until the project's ADM unit.** This is the derivation document. The model,
  its validation, its published revision, its render and its typed `architecture_artifact` row are
  authored under a delivery project's ADM unit (§8.1, T9).
- **Not delivery status.** A capability's presence and a project key are the envelope; the built
  state is the coverage record, never this page (§0.2, §0.7).
- **Not a second store.** The catalogue, matrix and service map are views over the cited rows; no
  table is added by this document (AP-11, AP-09).
- **Not the product runtimes, the harness or the agent platform.** The conveyor authors and
  publishes content and serves MCP; it owns none of those runtimes (§0.4, §0.6, D81, D82).
- **Not a maturity claim.** The column is a 0–5 target on the §8.1 scale, not a measured score; the
  measurement is `architecture.maturity_assess` and the coverage record.

## 8. A2 truth pass (2026-12-26)

The A2 architecture truth pass verified this model against the measured record and applied the
stale corrections recorded in `a2-findings-register.md` and `a2-truth-pass-2026-12-26.md`:
C-10/C-11 no longer list the paused M6, C-12 no longer claims website content or lists M5T and
ASSET, C-14 no longer lists W1, C-08 lists M5T, and the owner-seat cells name a human seat
(R-H12 where the specific seat is named in the project plan). Every application service, business
service, component, node, data object, data context, interface and technology standard has ONE
canonical owner project in `a2-trace-matrix.json` (`owners`). The section's R-T05 laya and R-T09
entitlement serving statements above close resource-gap findings P1-02 and P1-03. The trace
matrix links every capability C-01…C-24 to its requirements, projects, real outputs and
benefit/objectives with zero orphan requirement, output, benefit or project. On 2026-12-27 the owner
added C-23 (Research) and C-24 (HR staffing), opened C-11 with M3 and reversed the MinIO retirement
(`docs/plans/architecture/owner-decisions-2026-12-27.md`).
