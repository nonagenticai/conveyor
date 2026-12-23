---
document: architecture/future-state
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, C1, C2
rationale: the target architecture for the same business, application, data and technology domains as the as-is baseline, and the tranche transition that closes each as-is gap through a named project, so TOGAF phases B–E have one stated target to assess delivery against.
---

# Future state — the target architecture and its transition

This is the target model for the four domains measured in
[`current-state.md`](current-state.md), and the transition that closes each as-is gap through a
named project. It is the domain-level target under the programme-level description in
[`programme-architecture.md`](programme-architecture.md); the capability→resource derivation is
[`capability-model.md`](capability-model.md), and the gap findings it applies are
[`resource-gap-analysis.md`](resource-gap-analysis.md).

It is a **target**, not a plan of record and not a delivery claim. A project key names the delivery
mapping; the built state is the coverage record (`docs/design/data/coverage.json`) and the register
(`seed/programme.json`), per `docs/SPEC_V2.md` §0.2 and §0.7.

## 1. Method and mapping to the as-is

**Evidence rule.** Every target element below is one of: a named spec section (`docs/SPEC_V2.md` §…),
a resolving repository path, a project row in `seed/programme.json`, an action family present in the
served census (`docs/design/data/actions.json`, 1412 actions, version 1), or a table named in
`docs/SPEC_V2.md` §10.3 or §11.8. A target element that is none of these is **`to measure`** or is
not in this document. No table or action name is invented.

**Mapping rule.** Every future element either **closes an as-is gap** (the gap ids `G-01…G-13` are
the five gap shapes of `current-state.md` §6) or **continues an as-is element** (the as-is element is
named). Anything neither is outside the target.

| Target element | Relation to the as-is | Source |
|---|---|---|
| Business services BS-01…BS-09, BS-12…BS-17 | continues the served services of `current-state.md` §2.3 | `capability-model.md` §5 |
| Business services BS-10 Marketing, BS-11 Sales | closes **G-01** (delivery unproven; `campaign.*`, `lead.*`, `sales.*` families exist) | `resource-gap-analysis.md` P1-01 |
| C-07 standing improvement loop | closes **G-02** (`planned`, instruments exist) | `docs/SPEC_V2.md` §0.5, D85–D86 |
| T12 one-organisation loop | closes **G-03** (`unproven`) | `docs/SPEC_V2.md` §12 T12 |
| Coverage-attribution target | closes **G-04**, **G-07**, **G-08** | `coverage.json`; `docs/SPEC_V2.md` §0.7 |
| One procedure engine on the T0 run path | closes **G-05** (two process vocabularies) | `docs/plans/02-DATA-ARCHITECTURE.md` §2.13; §12 T0 |
| Ownership boundary for service components | closes **G-06** (retention `to measure`) | `docs/SPEC_V2.md` §10.1 |
| `ops.host_*` mechanism | closes **G-09** (absent until T7) | `docs/SPEC_V2.md` §10.4.1 |
| Storage adapter and bucket boundary | closes **G-10** (lifecycle unowned) | `docs/SPEC_V2.md` §11.10 |
| Publication seam into the shared harness | closes **G-11** (harness external, W1 `planned`) | `docs/SPEC_V2.md` §0.4, D82; W1 |
| Broker seam to external backends | closes **G-12** (ownership outside the repo) | `docs/SPEC_V2.md` §10.1, §11.3; T13/T14 |
| Proof rule per delivery | closes **G-13** (proof-thin) | `current-state.md` §6.5; §5.2 deploy gate |
| Every data aggregate, technology service and surface | continues the as-is element named in `current-state.md` §4–§5 | §10.1, §10.3, §10.6 |

**ADM phases.** This document is the Phase B–E target: §2 business, §3 data + application, §4–§5 data
and technology, §6–§7 opportunities/solutions and the migration sequence. Phase F's migration
contract and Phase G's per-delivery compliance review are per delivery project
(`docs/SPEC_V2.md` §8.1, §12), not restated here.

**Status is not here.** A target element may be named while its project is `planned`, `unproven` or
`paused`; the coverage record is the measured state, never this page.

## 2. Business domain (target)

### 2.1 Target positions and jobs

The target does not grow the seeded catalogue; it **binds** it. The as-is catalogue is 3 industries,
14 departments and 61 jobs (21 `active`, 40 `draft`) under `seed/organisation.json`
(`current-state.md` §2.1). The target is that catalogue with:

- at least one published immutable `job_release` and a live `job_binding` per active job, pinned by
  `release_hash` (AP-11, §4.4, §10.3);
- the human seats R-H01–R-H12 of `capability-model.md` §3.4 recorded as `position`,
  `position_authority` and `raci_assignment` rows through T20 (§4.7, §10.3);
- one accountable seat (`raci_assignment` role `A`) per capability, with the specific role named in
  the project plan where it is not an R-H row (the **P2-04** remedy). A project key is never a seat.

Which seeded jobs are bound to a published release, and which of the 16 `active` jobs have live runs,
is **`to measure`** (`current-state.md` §2.1, §7).

### 2.2 Target business services

Seventeen services, one per capability; the census now carries families for all seventeen,
including BS-10 (`campaign.*`, `lead.*`) and BS-11 (`sales.*`).

| Business service | Capability | Target application service(s) | Accountable seat (target) |
|---|---|---|---|
| **BS-01** Portfolio and programme | C-01 | AS-01…AS-05 | SRO/BCM/programme manager (R-H01–R-H03) |
| **BS-02** Architecture management | C-02 | AS-06, AS-07 | programme architect (R-H04); Board chair seat named at the sitting |
| **BS-03** Project delivery | C-03 | AS-08, AS-09 | project manager / PM job (R-H06) |
| **BS-04** Work-package completion | C-04 | AS-10…AS-13 | implementer / bound job (R-H10) |
| **BS-05** Decision forums | C-05 | AS-14, AS-15 | accountable seat (R-H12); the `governance_body` row is the convener, not the seat |
| **BS-06** Accountability / RACI | C-06 | AS-16…AS-19 | RACI `A` (R-H12) |
| **BS-07** Measurement and improvement | C-07 | AS-20…AS-24 | quality manager / kata owner (R-H05, R-H08); outcome is the adoption decision |
| **BS-08** Tool governance | C-08 | AS-25…AS-28 | accountable seat (R-H12); M5T added as a delivering project |
| **BS-09** Software delivery | C-09 | AS-29, AS-30 | release-manager seat (R-H12), not the gate |
| **BS-10** Marketing | C-10 | AS-31 (target), AS-32 | accountable seat (R-H12); M4 |
| **BS-11** Sales | C-11 | AS-33 (target) | accountable seat (R-H12); M3 |
| **BS-12** Content production | C-12 | AS-34…AS-37 | accountable seat (R-H12); M5A, M5T, M5V |
| **BS-13** Content analysis | C-13 | AS-38 | accountable seat (R-H12); M5B |
| **BS-14** Website review and redesign | C-14 | AS-39 | accountable seat (R-H12); M5C |
| **BS-15** Web presence | C-15 | AS-40 | accountable seat (R-H12); W1 |
| **BS-16** Knowledge and memory | C-16 | AS-41, AS-42 | accountable seat (R-H12); S15, T8, T16 |
| **BS-17** Agent integration | C-17 | AS-43, AS-44 | accountable seat (R-H12); S06b/S06c/S06d, A1 |

This table applies the P2-04…P2-08 remedies as **target** accountability; the edit to
`capability-model.md` is the Board's, not this document's. AS-31, AS-33, AS-40, AS-41 and AS-43
now carry service-level BDDs in `docs/plans/architecture/services/` (`capability-model.md` §6), so
their acceptance is defined; what remains is the measured delivery (M3/M4 0/0/0; C-11 `DEFERRED`).

## 3. Application domain (target)

### 3.1 Target application services and action families

One binary (`apps/server`) serves the registry, the domain, the workflow, the executors, the broker
and the instruments; `apps/web` and `apps/walk` are the two co-equal UI surfaces; `apps/media` is the
media tool backend; `/mcp` exposes the task-level `projects.execute` action (§0.3, §10.6, D83).
Every application service below names the action family that exposes it in the served census
(`docs/design/data/actions.json`) or the family `docs/SPEC_V2.md` §10.4 registers. The census carries
the marketing and sales families (`campaign.*`, `lead.*`, `sales.*`); C-11 remains `DEFERRED`.

| BS | Target application services | Action families |
|---|---|---|
| BS-01 | AS-01 Portfolio; AS-02 Programme/tranche; AS-03 WBS/baseline/register; AS-04 Benefits; AS-05 Capability register | `portfolios.*`, `portfolio.in_flight`; `programmes.*`, `tranches.*`, `programme_config.*`, `cadences.*`; `wbs.*`, `baselines.*`, `registers.*`, `project_dependencies.*`; `benefits.*`; `capabilities.*`, `capability_domains.*` |
| BS-02 | AS-06 Architecture repository/ADM; AS-07 Models/elements/views | `architecture.*`; `models.*`, `model_elements.*`, `model_relationships.*`, `model_views.*`, `view_objects.*`, `view_connections.*` |
| BS-03 | AS-08 Project lifecycle/PM; AS-09 Delivery project record | `projects.*`, `pm.*`; `development_projects.*` |
| BS-04 | AS-10 Board/card; AS-11 Run; AS-12 Approval; AS-13 Proof/evidence | `cards.*`, `boards.*`; `runs.*`; `approvals.*`, `approval_policies.*`; `proofs.*` |
| BS-05 | AS-14 Meeting; AS-15 Architecture Board sitting | `meetings.*`; `architecture.board_*` |
| BS-06 | AS-16 Position/authority; AS-17 RACI; AS-18 Collaboration/messaging; AS-19 Queues | `positions.*`, `authority.*`; `raci.*`; `collaboration.*`, `messages.*`; `queues.*` |
| BS-07 | AS-20 Metrics/metering; AS-21 Eval/benchmark; AS-22 Coach; AS-23 Kata; AS-24 Lessons | `metrics.*`, `billing.*`; `evals.*`, `eval_*`, `benchmark_*`; `coach.*`; `kata.*`; `lessons.*`, `programme_lessons.*` |
| BS-08 | AS-25 Tool estate/broker; AS-26 Tool authoring; AS-27 Credentials/endpoints; AS-28 Procedures/asset authoring | `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*`; `tool_authoring.*`; `secrets.*`, `service_endpoint.*`; `procedures.*`, `authoring.*` |
| BS-09 | AS-29 Development execution; AS-30 Operations | `dev.*`; `ops.*` (incl. `ops.host_*` after T7) |
| BS-10 | AS-31 Marketing campaign/lead; AS-32 Blog | `campaign.*`, `lead.*`; `blog.*` |
| BS-11 | AS-33 Sales lead-to-order | `sales.*` |
| BS-12 | AS-34 Production; AS-35 Media/studio; AS-36 Documents; AS-37 Decks/sheets/music/speech | `produce.*`; `media.*`, `studio.*`; `documents.*`; `decks.*`, `sheets.*`, `music.*`, `speech.*` |
| BS-13 | AS-38 Analysis | `analyse.*` |
| BS-14 | AS-39 Web design/scrape | `webdesign.*`, `webscraper.*` |
| BS-15 | AS-40 Publication seam | `publish.start`, `publish.status` |
| BS-16 | AS-41 Knowledge query; AS-42 Memory | `knowledge.query`, `retrieval.query`; `memory.*` |
| BS-17 | AS-43 MCP task surface; AS-44 Channels/agent capability | `projects.execute`; `channels.*`, `capability_agents.*` |

### 3.2 The executor model

Two live executor kinds behind one internal contract: `procedure` (a deterministic step sequence) and
`internal_agent` (generation over a compiled prompt) (§4.5, D46/D61; `crates/domain/src/executor.rs`).
`executor_kind` is an open slug stored as `TEXT` on `job_binding`, not a closed enum; T0's gate is
that a test-only third kind registers without editing the run path, because the run path is shared
(§12 T0). The retained V1 workflow engine (`crates/workflow`, the `workflow` table,
`workflows.*`/`workflow_runs.*`) is the **tool-sequence executor**, not a second procedure engine:
a process `call` step resolves `child_process_key` process-first, workflow-second (owner ruling
2026-11-09, `docs/plans/02-DATA-ARCHITECTURE.md` §2.13). That classification, plus the one shared run
path, is how the target closes **G-05**.

### 3.3 The agent-platform boundary

The agent platform is an MCP consumer, not a surface and not a runtime (§0.3, §10.1, §10.2,
D81/D59). The target boundary is unchanged from the as-is:

- **agent → conveyor:** MCP `/mcp`, licence bearer, MCP tasks; a task start names the
  `job_binding_id`; approvals travel as task input requests (§10.2).
- **conveyor → agent:** **no call.** An agent outage does not pause a conveyor run; the conveyor
  records the decision and `decided_by_kind`/`via` (§10.2).
- The agent platform's conversations, cases, journeys and autonomy configuration are its own product
  and never enter the conveyor model (§10.1). A1 is the wiring record; it does not absorb the runtime.

### 3.4 The M3/M4 service contract (resource-gap P1-01)

`docs/design/data/actions.json` now carries `campaign.*` (3), `lead.*` (7) and `sales.*` (2)
families, while the M3 and M4 delivery rows still measure 0 actions / 0 modules / 0 tables (M3
`unproven`, M4 `planned`; C-11 `DEFERRED`), while the service-level BDDs exist (44 service
documents, 177 scenarios; the AS-31 and AS-33 Verify commands name
`crates/actions/tests/campaign_lead.rs` and `sales_lead_order.rs`, and no Verify line is `to create`).
Two
options were named in `resource-gap-analysis.md` P1-01:

1. **Typed-card substitution.** Declare AS-31 and AS-33 as typed-card services over the served
   `cards.*`, `card_types.*` and `custom_fields.*` families, with `procedures.*`, `approvals.*` and
   `documents.*` carrying the governed steps. No new aggregate; the lead is a typed card, as
   `current-state.md` §2.3 already records.
2. **A new action family** registered in `docs/SPEC_V2.md` §10.4, with its own aggregate and data
   owner, a service-level BDD and a §10.3 table row. This adds a second representation of the lead
   unless it composes the existing card actions.

**Recommendation (not the decision).** Adopt option 1 — the typed-card substitution — for AS-31 and
AS-33. It respects AP-11 (one record per fact) and AP-09 (no speculative aggregates), it builds on
families the census already serves, and M3's own deliverable D1 and M4's D1/D3 are written as typed
cards (`docs/plans/merqi/M0/briefs/M3-sales-capability.md`,
`docs/plans/merqi/M0/briefs/M4-marketing-capability.md`). If the M3/M4 design gate finds verbs the
generic card actions cannot express, the fallback is a **composition** family following the `dev.*`
precedent — it composes card, approval and procedure actions and owns no table — not a new store.

The decision is the Board's and the projects' at their design gate (§8.1, Phase C): the option must
be recorded in `docs/SPEC_V2.md` §10.4 and a service-level BDD written per scenario before #2453 or
#2454 builds.

## 4. Data domain (target)

The target adds **no table** beyond `docs/SPEC_V2.md` §10.3, §10.4 and §11.8. It continues the as-is
aggregates and closes G-07/G-08 by recording the served family per aggregate, not by adding a store.

| Target aggregate group | Tables (§10.3 unless noted) | Ownership |
|---|---|---|
| Organisation spine | `industry`, `department`, `job_catalogue`, `job_release`, `job_binding` | conveyor |
| Work hierarchy | `portfolio`, `programme`, `project`, `wbs_node`, `card`, `run`, `approval`, `approval_policy` | conveyor |
| Registers and baselines | `project_baseline`, `programme_baseline`, `project_register_item`, `project_dependency`, `programme_tranche`, `programme_cadence` | conveyor |
| Benefits | `benefit_profile`, `benefit_link`, `benefit_transition`, `stakeholder_profile` | conveyor |
| Architecture / ADM | `architecture_artifact` (+`_entry`, `_link`), `artifact_type`, `adm_profile`, `architecture_contract`, `architecture_compliance_review`, `architecture_waiver`, `architecture_maturity`, `architecture_skill_assessment`, `governance_body` | conveyor |
| Decision forums | `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance`, `meeting_position` | conveyor |
| Positions / authority | `position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread` | conveyor |
| Decision ledger | `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement`, `laya_inference_config` | conveyor |
| Procedure / capability | `procedure`, `procedure_step`, `capability` (the one capability definition, two usages; legacy `business_capability` dropped by DU4 #3165) | conveyor |
| Memory | `lesson` | conveyor |
| Tool estate (§11.8) | `tool`, `toolkit`, `tool_binding`, `tool_call` | conveyor |
| Documents and bytes | `document` + one MinIO object | conveyor |
| Reused rows | `programme`, `project`, `card`, `run`, `approval`, `governed_asset`, `trace_link`, `event`, `job`, `audit_event`, `inference_call`, `eval*`, `benchmark*` | conveyor (the agent platform's own conversations are its product) |

**Ownership boundaries** are the matrix in §10.1, unchanged: conveyor owns the organisation
catalogue, the tool estate, work and governance rows, the document catalogue and every decision it
evaluates; `strata_rag`/`strata_ingest` own domain-knowledge bytes and embeddings; `inference-router`
owns text generation and `laya` the System-1 choice/score; `licenses`/`billing_service` own charging,
entitlement and plans; the coding fleet and the cluster are executed through the broker; the agent
platform owns its conversations, cases, journeys and autonomy configuration. The join is a pinned
reference, never a copy (`job_binding` pins `release_hash`; §10.1, §4.4). The four views
`chain_of_command`, `position_queue`, `working_set` and `team_queue` are **computed, never stored**
(§10.3, §4.7). Document bytes are `document` plus one MinIO object under a mandatory
`tenant/<tenant_id>/` prefix with server-side encryption, a content hash and a size cap; bucket
administration is never a job action (§11.10, D57).

**G-07/G-08 target.** The census serves the families the proposed aggregates belong to —
`wbs.*`, `baselines.*`, `registers.*`, `benefits.*`, `tranches.*`, `cadences.*`, `architecture.*`,
`meetings.*`, `tools.*`, `tool_calls.*` — while the per-project coverage attribution for T1, T10 and
T13 reads zero actions (`current-state.md` §6.3). The target is the same aggregates **with the
served family recorded**; the evidence is a non-zero coverage row and a live probe, not a new table.

**Data management target (H0–H3).** The target keeps these aggregates and adds no second store: it
makes the record, the external service stores (`apps/*`), `strata`, MinIO, the served record and
the execution references governed and traceable. Four capabilities, ordered in
[`data-maturity-roadmap.md`](data-maturity-roadmap.md):

| Capability | Target | Horizon |
|---|---|---|
| Metadata management | `data-entities/v2` derives columns from the migrations and carries business definitions, glossary terms, owner, classification and retention class; the drift gate refuses an undescribed column and a lifecycle class that contradicts the columns | H0 |
| Data governance | owner and steward rows, a closed classification vocabulary with per-column assignment, a retention class with its enforcing path and evidence, data-quality rules with read-time measures and versioned thresholds, and a data-incident route | H1 |
| Data lineage and provenance | an end-to-end lineage read model and provenance query over the ledgers and reference tables of the review §2.7, pinned references, hashes, snapshots/pages, documents, MinIO objects and strata pins; gaps are named, never guessed | H1 |
| Master data | a master entity register, a source-of-truth matrix as rows, and a cross-system identity crosswalk (pinned references, deterministic merge only, no copies) | H2 |

The measured as-is landscape, the principles AP-27…AP-33 and the findings `DA-R01`–`DA-R10` are in
[`data-architecture-review.md`](data-architecture-review.md); the current-state counts are
corrected in [`current-state.md`](current-state.md) §4.

## 5. Technology domain (target)

### 5.1 Target runtime

- **One binary, same Postgres, same namespace, no new port (8930)** (§10.6); the same binary serves
  the API, the web UI and the public design site (§10.5).
- Durable jobs scale by worker replicas; each run is bounded by its budget; the queue uses
  `FOR UPDATE SKIP LOCKED` (§10.6).
- The tool broker is in-process — no sidecar, no new port; outbound calls use registered destination
  aliases, the MinIO storage adapter and the cluster egress policy (§10.6, §11.3).
- **PostgreSQL 19** is the only system of record for conveyor rows; **Redis** is the event bus (a
  nudge, never the record); **MinIO** holds document and artefact bytes under tenant prefixes
  (`current-state.md` §5.1; §10.1, §10.6, §11.10).

### 5.2 Cross-cutting technology services

The target states the record, event, identity and workload services as **cross-cutting**, serving
every capability (resource-gap **P2-10**), not only the capability a matrix row happened to name:

| Technology service | Node | Serves |
|---|---|---|
| TS-01 Application database | PostgreSQL 19 | every application service that reads or writes a conveyor row |
| TS-03 Event bus | Redis | every card, run and approval transition |
| TS-07 Identity | Keycloak | every tenant-authenticated call and the `/mcp` bearer |
| TS-08 Workload / operations | Kubernetes | the binary, `apps/media`, and `ops.*` through the toolkit |
| TS-02 Object storage | MinIO | document and artefact bytes |
| TS-04 Text generation | inference-router | L2 generation |
| TS-06 Domain knowledge | strata | pinned-leaf knowledge reads |
| TS-05 System-1 choice/score | laya | the L1 rung of every selection/score decision |
| TS-09 Entitlement / metering | licenses / billing_service | paid calls, licences and metering reconciliation |

### 5.3 Licences and metering (resource-gap P1-02)

Licences and metering are **cross-cutting technology services**, not a late integration:

- M5T registers a tenant's licence app key and meters one paid call as a recorded prerequisite
  (`docs/plans/merqi/M5T/tool-estate-spec.md`); C-08's delivering set includes M5T.
- M3 and M5A acquire the licence gate before spend: M3.3 allows or refuses before the spend, and
  M5A.5 enforces the per-programme budget (`docs/plans/merqi/M0/briefs/M3-sales-capability.md`,
  `docs/plans/merqi/M0/briefs/M5A-content-creation.md`).
- The metering read models are computed from the conveyor's own ledgers (`inference_call`,
  `tool_call`, `run`) and reconciled with `billing_service`; charging stays `licenses`/
  `billing_service`'s (§10.1, §11.9).

### 5.4 `laya` as a cross-cutting service (resource-gap P1-03)

`laya` is catalogued (R-T05/TS-05) but no §4 realization-matrix row cites it
(`resource-gap-analysis.md` P1-03). The target states its place explicitly: **laya serves the
executor's L1 rung**, not a business capability. The decision ladder L0–L3 makes System-1 the rung
for every selection/score decision (§7.1–§7.2; `programme-architecture.md` §5); the target records
the serving edge from R-T05 to the executor, and every per-service BDD's fail-closed scenario names
the laya dependency. It is neither an orphan nor wrongly attached to one capability.

### 5.5 External systems at the envelope edge

The coding fleet and tool backends (Kubernetes/git APIs, media and AHTAPol services), the shared
website harness, the agent platform and the product applications remain external and are reached
only on the stated seams (§0.4, §10.1, §10.2, D80–D82). Their runtime ownership is per service or by
the cluster; it is not a conveyor row (`current-state.md` §6.4). The conveyor-side mechanism is the
broker seam (T13/T14) and the publication seam (W1).

## 6. Gap closure matrix

One row per as-is gap from `current-state.md` §6. "None named" means no project in the register is
chartered to close that gap; it is stated, not hidden.

| Gap | As-is (§6) | Target element | Delivering project | Tranche | Evidence that will prove closure |
|---|---|---|---|---|---|
| **G-01** | C-10/C-11 action families exist (`campaign.*`, `lead.*`, `sales.*`) but M3/M4 measure 0 actions / 0 modules / 0 tables (M3 `unproven`, M4 `planned`) | AS-31/AS-33 as delivered services | M4 (#2454), M3 (#2453) | 15 | the chosen contract recorded in §10.4; a service-level BDD with a `@verify` per scenario; the M3.1/M4.3 acceptance |
| **G-02** | C-07 standing loop `planned` | the CMMI-5 loop as a standing capability | C1 (#2458) | 15 | a change without an instrument is refused; a deviation opens a causal analysis; adoption has a before/after pair (C1-D1…D4) |
| **G-03** | T12 loop `unproven` | the one-organisation loop acceptance | T12 | 13 | the audited request→delivery→ops→lesson loop within budget, plus one baselined and measured benefit; a fresh live probe |
| **G-04** | 36/81 rows zero-measured; 47 zero actions | the coverage record regenerated per tranche | P0 (instrument; B6) | 0 and every review | `coverage.json` and `seed/programme.json` regenerated and checked in CI; zero-action rows only where the row is definition-only |
| **G-05** | two process vocabularies | one procedure engine on the T0 run path; retained workflow engine is the tool-sequence executor | T0 | 0 | T0 gate: a test-only third executor kind registers without editing the run path; one run path; §2.13 retention row |
| **G-06** | component persistence/retention `to measure` | the §10.1 ownership boundary; conveyor owns no aggregate for them | T13 for the conveyor-side seam; **retention: none named** | 3 | the seam is a broker call and a ledger row; the components' own retention is their owners' — `to measure` |
| **G-07** | tables without a served family (T1 11/0, T10 1/0, T13 4/0) | the same aggregates with the served family recorded | P0 (re-attribution); rows T1/T10/T13 | 0/1/3/4 | a non-zero coverage row for the named family and a live probe; no new table |
| **G-08** | proposed §10.3 aggregates unmeasured | the `benefit_*`, `architecture_*`, `meeting_*` aggregates | T1, T9, T19/T19F | 1, 4, 4/6 | a coverage table/action count and a live read through the registry |
| **G-09** | `ops.host_*` absent until T7 | the host registry, per-host agent and forced-command verb set | T7 | 5 | one host operation through the registry with destructive effect, dry run and dual control (§10.4.1) |
| **G-10** | MinIO bucket lifecycle unowned | the storage adapter and tenant-prefix boundary | T13 (adapter); **lifecycle owner: none named** | 3 | a tenant-prefixed object written and read with no S3 key in the prompt; the lifecycle owner remains `to measure` |
| **G-11** | shared harness external; W1 `planned` | the publication seam into the harness | W1 (#2457) | 14 | W1.7: the harness serves the versioned content; W1.8: republishing needs no harness change |
| **G-12** | backends owned outside the repo | the broker seam to the external backends | T13, T14 | 3, 4 | each published toolkit has a probe and one live call; a backend outage unbinds new runs |
| **G-13** | proof-thin: 55/81 `unproven` | the proof rule per delivery | **none named** (programme-wide) | every review | a release receipt naming the deployed revision and a live probe per delivered unit; coverage regenerated at each tranche review |

**Gaps with no delivering project:** G-06 (the external components' persistence and retention), G-10
(the bucket-lifecycle owner), G-13 (the programme-wide proof obligation). They are `to measure` or
owner-per-service items, not unbuilt features; the matrix names them rather than inventing a project.

## 7. Transition plan

### 7.1 ArchiMate Implementation & Migration mapping

| ArchiMate element | In this programme |
|---|---|
| `work_package` | a project key in `seed/programme.json` (the identifier the register and coverage share) |
| `gap` | an as-is gap G-01…G-13; AS-31/AS-33 are the marketing and sales service instances |
| `plateau` / `transition` | a tranche, 0–16; its entry/exit criteria are `seed/programme-definition.json` |
| `deliverable` | the project's D-row in `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md` |
| `implementation_event` | the tranche review and its typed outcome (continue, pause, stop) |

A project key is a delivery mapping, never a modelled capability (`capability-model.md` §1). The
seed's `meta.depends_on` edges are the migration dependencies; `seed/programme-definition.json`
records the tranche state (T0 `closed`, T1 `authorised`, T2–T16 `planned` as of authoring).

### 7.2 The architecture after each tranche

The tranche state is the review state; a project row may be closed before its tranche is reviewed.

| Tranche | Projects | The architecture after it |
|---|---|---|
| **0** | DESIGN-PUBLISH, P0, PLATFORM, S00, S01, SPEC-V2, T0, GEMBA-WALK | the envelope, the ownership matrix, the plan spine and the one executor contract exist; the coverage instrument and the register agree |
| **1** | S02, T1, T11 | the plan spine (WBS, baseline, register, benefits) and the first metrics are rows; the portfolio view reads them |
| **2** | S03, T2 | the decision ladder is live: rule, laya and human decisions share one audit shape |
| **3** | S04, T13, T3 | the tool platform (broker, effect classes, credential profiles, MinIO adapter) and the PM job exist |
| **4** | S05, S07, S09, T10, T14, T16, T18, T19, T4, T9 | the ADM capability and typed artefacts, the SAFe/MSP cadence, the forums, the estate toolkits and the real UI exist; `ops.host_*` is still absent |
| **5** | S06, S08, S17, T17, T7 | operations is complete, including the host mechanism; tenant asset authoring exists |
| **6** | S06a, S06b, S10, S11, T19F | the agent direct interface exists; forum governance is versioned |
| **7** | S06c, S15, S16 | the MCP task surface and knowledge/memory are live |
| **8** | S06d, S13, S19 | the interaction connector, the retained tool-sequence engine and the output-grade instrument exist |
| **9** | S18, S20, S21 | the eval, benchmark and hillclimb instruments exist |
| **10** | S12, T5, T20 | the second UI wave, kata and the org charts/RACI exist; the accountable seat resolves through the chain of command |
| **11** | S14, T6, T8 | the development project (self-development with rollback) and organisational memory exist |
| **12** | T15 | tool authoring and BYO are governed |
| **13** | T12 | the one-organisation loop is accepted: strategy → delivery → operations → lesson, audited and within budget |
| **14** | M0, M1, M2, W1 | the as-is audit, the target design and the publication seam's boundary are defined |
| **15** | M3, M4, M5A, M5B, M5C, M5T, M5V, C1, C2, W1, BLOG-PROGRAMME, ASSET, M6 | Marketing and Sales run as typed-card service contracts; content is produced and analysed; licences and metering gate paid calls; the CMMI-5 loop is standing; the record's data is catalogued, governed, traceable and identity-resolved; web content publishes into the harness |
| **16** | M7 | the remaining w2v services retire with measured parity; the old applications are untouched |

### 7.3 Risks of the sequence

1. **A paused definition gates a tranche.** M2 is seed `status=paused` while measured `unproven`, yet M3,
   M4, M5A–M5C and W1 depend on it. The pause must be resolved (or the dependency re-based) before
   tranche 15 builds against it.
2. **P1-01 undecided at the build gate.** #2453/#2454 must not build against an unregistered service;
   the typed-card recommendation must become a recorded decision and a BDD first.
3. **Licences and metering arrive in the same tranche as spend.** M5T (tranche 15) registers the
   licence app key; M3/M5A also spend in tranche 15. The prerequisite must precede the first paid
   call, not follow it.
4. **`laya` stays optional if the BDD does not name it.** The target's serving edge is only real
   when each per-service fail-closed scenario names the laya dependency.
5. **A second engine can re-enter.** The retained workflow engine is classified as the tool-sequence
   executor; a future project that adds a second procedure engine violates AP-09. T0's gate is the
   control, not a prose promise.
6. **Proof lags build.** Tranches 14–15 add a broad surface while the proof rule (G-13) is closed
   only at each review; a tranche that accepts a project without a live probe keeps the baseline
   proof-thin.
7. **Retirement waits on parity.** M7 depends on M3, M4 and M5A–M5C; the w2v estate persists until
   tranche 16, and a missing parity check blocks the retirement.
8. **M6 is conditional.** It is `paused` and may retire without a build (P2-07); it is not a
   delivering project for C-10/C-11.

## 8. Layer consistency check

No application element without a business service above it or a technology service below it — or the
exception is named.

| Layer pair | Check | Exception |
|---|---|---|
| Business → application | every AS-01…AS-44 sits under a BS-01…BS-17 | AS-31/AS-33 sit under BS-10/BS-11 but are `ABSENT` target services until M3/M4; no other orphan |
| Application → data | every application service reads or writes an aggregate group of §10.3, or is a computed read model (`queues.*`, `metrics.*`, `billing.*`) | none; the four views are computed, never stored |
| Application → technology | every application service names at least one TS; TS-01/TS-03/TS-07/TS-08 serve every capability (P2-10) | `apps/media` (R-A04) is an application component, not a technology service (P2-09); the target restates it as AS-35's component with TS-08 beneath it |
| Data → technology | every aggregate group is stored on TS-01; `document` + one object on TS-02 | no second store |
| Business → data | every capability's accountability resolves to a seat and to the rows it decides on | C-10/C-11 resolve only once BS-10/BS-11 have the target service |

The AS-36/AS-37/AS-40/AS-41 rows that omit TS-01 in the as-is matrix (P2-10) are covered by the
cross-cutting statement in §5.2: they read or write conveyor rows and therefore use TS-01.

## 9. What the target does not claim

- **Not a full TOGAF metamodel or a certification claim.** This is the tailored ADM profile of
  `docs/SPEC_V2.md` §8.1; the full standard's catalogue is the reference.
- **No `models.*` row until the ADM unit.** This is the derivation the model will be checked against;
  the model, its validation, its published revision, its render and its typed `architecture_artifact`
  row are authored under a delivery project's ADM unit (§8.1, T9).
- **Not delivery status.** Status is the coverage record and the programme seed, never this page
  (§0.2, §0.7).
- **Not a live measurement.** No probe, run or service call was made for this document; the live
  state is `to measure`.
- **Not the product runtimes, the shared website harness or the agent platform.** They are external
  at the envelope edge (§0.4, §0.6, D80–D82).
- **Not the owner's private fleet.** It is reference input only
  (`docs/plans/reuse/fleet-reference-inputs.md`).
- **No second store and no second procedure engine.** One record per fact, one procedure engine; the
  retained workflow engine is the tool-sequence executor (§2.13; AP-11, AP-09).
- **No invented names.** Every table, action family and project key cited is named in
  `docs/SPEC_V2.md` §10.3/§10.4/§11.8, `docs/design/data/actions.json` or `seed/programme.json`.
- **Not a maturity score.** The capability-model maturity column is a 0–5 target, not a measured
  score; measured maturity is `to measure`.

The two diagrams are
[`future-state-domains.mmd`](../../design/architecture/diagrams/future-state-domains.mmd) and
[`future-state-transition.mmd`](../../design/architecture/diagrams/future-state-transition.mmd).
