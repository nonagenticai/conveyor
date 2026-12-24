---
document: architecture/current-state
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-analysis
related_project: T9, C1, C2
rationale: the measured as-is architecture baseline across the business, application, data and technology domains, so TOGAF phases B–D and the future-state target model are written against facts rather than intent.
---

# Current state — the measured as-is architecture

This is the as-is baseline the TOGAF ADM phases B–D need before the target (future-state) model is
written. It is a record of what is measurably present in this repository and its published data,
not a plan and not a target. The target is
[`programme-architecture.md`](programme-architecture.md); the capability envelope and its
realization model are [`capability-model.md`](capability-model.md).

## 1. Method and evidence rule

Every current-state claim below is one of:

1. **a resolving repository path** (verified with `test -e` at authoring time);
2. **a named spec section** (`docs/SPEC_V2.md` §…);
3. **a measured count** read from `docs/design/data/coverage.json` (72 project rows; vocabulary
   `built | partial | planned | absent | proposed | standing | archived | unproven`),
   `docs/design/data/actions.json` (the served-action census, build output, version 1) or
   `seed/organisation.json` (the seeded organisation spine).

Anything that is not measured in one of those sources is labelled **`to measure`**. Status is
never narrated: the coverage record is the measured status source (`docs/SPEC_V2.md` §0.2, §0.7),
and this document repeats its words rather than upgrading them.

Two measurement rules matter for reading the counts:

- **Code-present is not proof-live.** `coverage.json` marks a project `unproven` (`HONEST-EMPTY` or
  `UNPROVEN`) until a live probe lands inside the window. A project can measure actions, modules and
  tables and still be `unproven`. The `measured` triple is the code census; the `status` is the
  proof state.
- **The action census is a served-spec census.** `actions.json` lists the actions the registry
  declares, not a record that each ran. It is the application-surface floor.

## 2. Business domain (as-is)

### 2.1 Positions, industries and departments

Measured from `seed/organisation.json` (version 1):

| Element | Measured | Composition |
|---|---|---|
| Industries | **3** | `software` (tenant `nonagentic`), `health-technology-assessment` (tenant `AHTAPol`), `media` (tenant `w2v`) |
| Departments | **14** | software 5, health-technology-assessment 4, media 5; ordered, primary first (`docs/SPEC_V2.md` §4.1) |
| Jobs | **50** | software 31, health-technology-assessment 9, media 10; `active` 5, `draft` 45 |

The job rows are seeded positions with a `definition`, `department`, `industry`, `family`, `status`
and `title`. Which job bindings are published to an immutable release, and which of the 5 `active`
jobs are actually bound to a live run, is **`to measure`**.

The catalogue and binding machinery exists in the measured application layer: coverage project
**T0** measures **15 actions / 3 modules / 9 tables**, with evidence
`crates/domain/src/organisation.rs`, `crates/store/src/organisation.rs` and
`migrations/0040_organisation.sql` (`docs/design/data/coverage.json`). The action census serves the
organisation families: `industries.*` (3), `departments.*` (2), `jobs.*` (7), `job_catalogue.*` (5),
`job_releases.*` (3), `job_bindings.*` (4) — **24 actions** (`docs/design/data/actions.json`).

### 2.2 Programmes and projects in the seed

`seed/programme.json` holds **72 project rows** (`projects` array). The measured status breakdown
from `docs/design/data/coverage.json` `summary.projects` is:

| Measured status | Count |
|---|---|
| `built` | 2 (S08, S10) |
| `standing` | 1 (PLATFORM) |
| `planned` | 19 |
| `unproven` | 49 |
| `archived` | 1 (S06a) |
| `partial` / `absent` / `proposed` | 0 |
| **Total** | **72** |

Open-unit position: **34** rows with open units, **38** without. By track: `v1` 26, `v2` 22,
`merqi` 12, `programme` 7, `agent` 1, `maturity` 3, `web` 1.

The seed's own lifecycle `status` field measures a different axis and is reported separately so the
two are not conflated: `closed` 51, `active` 15, `draft` 2, `paused` 2, `archived` 1.

### 2.3 Business services that run today

The capability model names 17 business services across 17 capabilities
(`docs/plans/architecture/capability-model.md` §5). A service is counted here as **served** only
when its action family is present in the 1392-action census (`docs/design/data/actions.json`); the
proof that it runs live is the coverage record's, and only S08 and S10 are `built`/`PROVEN`.

| Business service | Capability | Served action family (census) |
|---|---|---|
| BS-01 Portfolio and programme | C-01 | `portfolios.*`, `programmes.*`, `tranches.*`, `wbs.*`, `baselines.*`, `benefits.*` |
| BS-02 Architecture management | C-02 | `architecture.*` (44) |
| BS-03 Project delivery | C-03 | `projects.*`, `pm.*`, `development_projects.*` |
| BS-04 Work-package completion | C-04 | `cards.*` (20), `boards.*`, `runs.*`, `approvals.*`, `proofs.*` |
| BS-05 Decision forums | C-05 | `meetings.*` (14), `architecture.board_*` |
| BS-06 Accountability / RACI | C-06 | `positions.*` (10), `authority.*`, `raci.*`, `collaboration.*`, `messages.*`, `queues.*` |
| BS-07 Measurement and improvement | C-07 | `metrics.*` (10), `evals.*`, `eval_*`, `benchmark_*`, `coach.*`, `kata.*` (14), `lessons.*` |
| BS-08 Tool governance | C-08 | `tools.*` (15), `toolkits.*`, `tool_bindings.*`, `tool_calls.*`, `tool_authoring.*`, `procedures.*`, `authoring.*` |
| BS-09 Software delivery | C-09 | `dev.*`, `ops.*` (22) |
| BS-12 Content production | C-12 | `produce.*` (22), `media.*` (29), `studio.*` (24), `documents.*` (17), `decks.*`, `sheets.*`, `music.*`, `speech.*` |
| BS-13 Content analysis | C-13 | `analyse.*` (9) |
| BS-14 Website review and redesign | C-14 | `webdesign.*`, `webscraper.*` |
| BS-15 Web presence | C-15 | `publish.start`, `publish.status` |
| BS-16 Knowledge and memory | C-16 | `knowledge.query`, `retrieval.query`, `memory.*` |
| BS-17 Agent integration | C-17 | `projects.execute`, `channels.*`, `capability_agents.*` |

**Absent business services.** BS-10 Marketing campaign and lead intake and BS-11 Sales
lead-to-order have **no served action family**: the census contains no `campaign.*`, `lead.*` or
`sales.*` action (`docs/design/data/actions.json`; `docs/plans/architecture/capability-model.md`
§5.3 marks both `ABSENT — gap`). A lead exists today only as a typed card through `cards.*`.

### 2.4 Business capabilities that are absent

- **C-10 Marketing** and **C-11 Sales** — no application service, no action family, no measured
  project module (coverage rows M3/M4 are `planned`; M0–M2 are `unproven`).
- **C-07's standing CMMI-5 loop** — the instruments (evals, benchmarks, inference ledger, metering)
  exist, but the standing loop is project **C1**, measured `planned`; the loop is not a running
  capability today (`docs/SPEC_V2.md` §0.5, D85–D86).
- The **one-organisation loop (T12)** is measured `unproven`, so no end-to-end
  request → delivery → operations → lesson cycle is proven.

## 3. Application domain (as-is)

### 3.1 Applications and components in the tree

Measured by directory listing: **10 app directories** under `apps/` and **25 crate directories**
under `crates/`; the workspace glob is `crates/*` plus `apps/*` (`Cargo.toml`).

| Path | What it is (measured from the path) | Source |
|---|---|---|
| `apps/server` | the composition root: `serve \| migrate \| worker \| admin` | `apps/server/Cargo.toml` |
| `apps/web` | the Leptos operator UI (`conveyor-web`) | `docs/SPEC_V2.md` §0.3, §10.5 |
| `apps/walk` | the Bevy/Gemba Walk client; a plain-ESM static sub-site, excluded from the Cargo glob | `docs/SPEC_V2.md` §0.3; `Cargo.toml` |
| `apps/media` | the captured media-group contract: browser rendering, ffmpeg composition, thin fan-out | `apps/media/Cargo.toml` |
| `apps/billing-shim` | read-only billing rollup shim onto `billing_service` | `apps/billing-shim/Cargo.toml` |
| `apps/host-agent` | fixed-verb host agent (status/logs/restart) over a forced-command key | `apps/host-agent/Cargo.toml`; §10.4.1 |
| `apps/inference-router` | OpenAI-compatible inference router with provider routing and the ledger | `apps/inference-router/Cargo.toml` |
| `apps/licenses` | the licensing service: tenants, licences, apps, tokens | `apps/licenses/Cargo.toml` |
| `apps/research` | the captured webscraper contract: static scrape, link scoring, CSS extraction | `apps/research/Cargo.toml` |
| `apps/scientific` | the evidence tools: scientific-processor contract, statistics, cache | `apps/scientific/Cargo.toml` |
| `crates/actions` | the `ActionSpec` registry and action families | `docs/plans/architecture/capability-model.md` §3.1 |
| `crates/bus` | the Redis event bus / outbox relay | `docs/SPEC_V2.md` §10.6 |
| `crates/domain`, `crates/store` | the domain and store seams (executor contract, organisation) | coverage T0 evidence |
| `crates/workflow` | retained V1 DAG engine; the workspace keeps it until the last DAG flow retires | `Cargo.toml` lines 8–9 |

`apps/walk` is a static sub-site with no `Cargo.toml` (`Cargo.toml` `exclude = ["apps/walk"]`);
its Rust side is `crates/walk-world` through the `crates/*` glob.

### 3.2 Action families served

`docs/design/data/actions.json` (version 1, a build output) contains **1392 actions** across **207
distinct family prefixes**. The largest measured families include: `research.*` 119,
`architecture.*` 44, `blog.*` 38, `erp.*` 38, `github.*` 37, `media.*` 30, `compliance.*` 29,
`projects.*` 24, `storyboards.*` 24, `studio.*` 24, `benefits.*` 22, `ops.*` 22, `produce.*` 22,
`book.*` 21, `cards.*` 20, `coding_workspaces.*` 20, `content.*` 19, `data.*` 19, `analyse.*` 18,
`documents.*` 17.

This is broader than the spec's §10.4 table because V1 process, research, media, blog and
studio surfaces are retained alongside the V2 families. §10.4 is the normative family table; the
census is the served floor.

### 3.3 Executors

Two live executor kinds behind one internal contract: `procedure` and `internal_agent`
(`docs/SPEC_V2.md` §4.5, D46/D61). The contract is implemented in
`crates/domain/src/executor.rs`: `INTERNAL_AGENT` is a built-in kind and `executor_kind` is an open
slug stored as `TEXT` on `job_binding`, not a closed enum. T0 ships the contract only; the
coverage row measures **15 actions / 3 modules / 9 tables** and is `unproven`.

The internal agent loop is the V1 `agent.run` path configured by `capability_agent`
(`docs/SPEC_V2.md` §10.6). There is **no external executor**; `procedure` is a deterministic step
sequence and `internal_agent` is generation over a compiled prompt (§4.5).

### 3.4 The agent platform boundary

The agent platform is an **MCP consumer**, not a fourth surface and not a runtime
(`docs/SPEC_V2.md` §0.3, §10.1, §10.2, D81/D59). The conveyor's own `/mcp` exposes the task-level
`projects.execute` action; approvals travel as task input requests. The boundary is one-way:
conveyor → agent is **no call**, and an agent outage does not pause a conveyor run (§10.2). The
conversation and autonomy state belong to the agent platform, not to this repo.

## 4. Data domain (as-is)

### 4.1 Aggregates and tables the spec names

Only names the spec registers are used; no table is invented here.

| Group | Tables (`docs/SPEC_V2.md`) | Source |
|---|---|---|
| Organisation spine | `industry`, `department`, `job_catalogue`, `job_release`, `job_binding` | §10.3, §4.1, §4.4 |
| Work hierarchy | `portfolio`, `programme`, `project`, `wbs_node`, `card`, `run`, `approval`, `approval_policy` | §5.1, §5.4, §10.3 |
| Registers and baselines | `project_baseline`, `programme_baseline`, `project_register_item`, `project_dependency`, `programme_tranche`, `programme_cadence` | §5.5, §8.2–§8.3, §10.3 |
| Benefits | `benefit_profile`, `benefit_link`, `benefit_transition`, `stakeholder_profile` | §8.3, §10.3 |
| Architecture / ADM | `architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`, `artifact_type`, `adm_profile`, `architecture_contract`, `architecture_compliance_review`, `architecture_waiver`, `architecture_maturity`, `architecture_skill_assessment`, `governance_body` | §8.1, §10.3 |
| Decision forums | `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance`, `meeting_position` | §6.8, §10.3 |
| Positions / authority | `position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread` | §4.7, §10.3 |
| Decision ledger | `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement`, `laya_inference_config` | §7, §10.3 |
| Procedure / capability | `procedure`, `procedure_step`, `capability`, `business_capability` | §5.6, §10.3–§10.4; `docs/plans/architecture/capability-model.md` §3.3 |
| Memory | `lesson` | §9.1, §10.3 |
| Tool estate | `tool`, `toolkit`, `tool_binding`, `tool_call` | §11.8 |
| Documents and bytes | `document` + one MinIO object | §10.1, §11.10 |

The spec also names reused-not-created rows: `programme`, `project`, `card`, `run`, `approval`,
`governed_asset`, `trace_link`, `event`, `job`, `audit_event`, `inference_call`, `eval*`,
`benchmark*` (§10.3). The `tool`/`toolkit`/`tool_binding`/`tool_call` set is specified separately in
§11.8. The four computed views `chain_of_command`, `position_queue`, `working_set` and `team_queue`
are **computed, never stored** (§10.3, §4.7).

Measured footprint (2026-12-15, `python3 -I scripts/check-data-architecture.py --check` and
`ls migrations/*.sql | wc -l`): **183 migration files** under `migrations/`; the catalogue
`docs/design/architecture/data-entities.json` derives **239 tables in 13 bounded contexts**, 28 core entities, **231 force-RLS tables and 8 globally allowlisted tables** (`app_user`,
`commercial_price`, `dependency_registry`, `gate_kind`, `host_registry`, `platform_admin`,
`tenant`, `worker_heartbeat`), 490 foreign-key relationships across 205 entities, and a lifecycle
split of 171 mutable-in-place / 60 append-only / 8 mutable-no-history with zero soft-delete tables.
`coverage.json` attributes **145 table sightings across 30 projects**, **400 action declarations
across 31 projects** and **56 module sightings across 33 projects**; a table sighting is a
per-project attribution, not a deduplicated schema count. The full-scope review is
[`data-architecture-review.md`](data-architecture-review.md) and the data-management roadmap is
[`data-maturity-roadmap.md`](data-maturity-roadmap.md); the live database row count remains
`to measure`.

### 4.2 Data ownership boundaries

The authority is the ownership matrix (`docs/SPEC_V2.md` §10.1). In summary:

- **The conveyor owns** the organisation catalogue, tool estate, work and governance rows, the
  document catalogue and every decision it evaluates.
- **`strata_rag` / `strata_ingest` own** domain-knowledge bytes and embeddings; never the system of
  record (§10.1, §10.2).
- **`inference-router` owns** text generation; **`laya`** owns the System-1 choice/score service;
  media inference is served by the media path (§10.1).
- **`licenses` / `billing_service` own** charging, entitlement and plans; conveyor metering read
  models are computed from its own ledgers (§10.1, §11.9).
- **Git/CI and Kubernetes are executed** by the coding fleet and the cluster through the broker
  (§10.1, §11.3).
- **The agent platform owns** its own conversations, cases, journeys and autonomy configuration;
  they never enter the conveyor model (§10.1).

The join is a pinned reference, never a copy (`job_binding` pins `release_hash`; §10.1, §4.4).

### 4.3 MinIO use

One storage adapter writes tenant-separated objects to the shared MinIO instance — not a private
store: mandatory `tenant/<tenant_id>/` prefix, project/run prefixes beneath it, server-side
encryption, a content hash per object, a size cap, and no bucket administration from a job
(`docs/SPEC_V2.md` §11.10, D57). Credentials are sealed broker credential profiles; a job never
sees an S3 key. `artifact_service` and `storage-api` are deliberately not dependencies.

### 4.4 Ledger and instrument stores

- `inference_call` — the model-call ledger, with prompt identity and cache classes (§10.1, §10.2).
- `tool_call` — the tool-call ledger: run/step, tool version, input hash, status, latency, bytes,
  cost (§11.8).
- `action_invocation` and `event` — the action and event records behind every transition (§0.1).
- `audit_event` — the audit trail (§10.3).
- `eval*` and `benchmark*` — the evaluation and benchmark instruments (§10.3).
- `decision` — the L1 decision ledger with probabilities, confidence, policy and input hash (§10.3).

### 4.5 Full-scope inventory outside the record catalogue

The record catalogue is only part of the data scope (reviewed in
[`data-architecture-review.md`](data-architecture-review.md) §2):

- **External service databases**: four `apps/*` services keep their own stores — research
  (2 migration files, 10 tables), licensing (3, 22), inference-router (18, 9) and scientific
  (1, 47): 24 migration files and 88 `CREATE TABLE` statements, reached by typed actions or HTTP,
  never by a cross-database join. Other apps hold no store, and `apps/server` uses the record DB.
- **`strata`**: domain-knowledge bytes and embeddings; the record keeps only the pins and ledgers
  (`capability_knowledge`, `procedure`/`process.knowledge_pack_ref`, `document.external_ref`,
  `knowledge_retrieval`, `work_package_memory`).
- **MinIO**: objects under `tenant/<tenant_id>/…` with SSE, content hash and size caps; referenced
  by `document.object_key`/`content_hash` and `runner_artefact.object_key`/`sha256`.
- **Served record and design pack**: `record_snapshot`/`record_state`/`record_refresh`,
  `record_page` (`content bytea`, `sha256`), published output pages and the generated
  `docs/design` pack.
- **Execution surfaces**: GitHub repositories, PRs and CI runs, Kubernetes jobs and namespaces, and
  the coding fleet/tool backends, held as pinned references (`repository`, `development_step`,
  `runner_run`, `tool_call`, `tool_binding`).

Governance, lineage, master data and metadata management for this scope are targeted in
[`data-maturity-roadmap.md`](data-maturity-roadmap.md).

## 5. Technology domain (as-is)

### 5.1 Runtime shape

- **One binary, same Postgres, same namespace, no new port (8930)** (§10.6). The same binary serves
  the API, the web UI and the public design site (§10.5).
- **Durable jobs scale by worker replicas**; each run is bounded by its budget; the queue uses
  `FOR UPDATE SKIP LOCKED` (§10.6).
- **The tool broker is in-process** — no sidecar, no new port; outbound calls use registered
  destination aliases, the MinIO storage adapter and the cluster egress policy (§10.6, §11.3).
- **PostgreSQL 19** is the only system of record for conveyor rows
  (`docs/plans/architecture/capability-model.md` §3.2 R-T01; §10.1, §10.6).
- **Redis** (`crates/bus`) is the event bus: a nudge, never the record; no additional datastore
  (§10.6).
- **MinIO** is object storage for document and artefact bytes under tenant prefixes (§10.1,
  §11.10).

### 5.2 Services and external systems

| Technology service | Role | Source |
|---|---|---|
| `inference-router` | L2 text generation, provider routing, inference ledger | §7.1, §10.1–§10.2 |
| `laya` | System-1 choice/score; `POST /v1/systemone`, 1500 ms default / 3 s hard budget | §7.2, §10.2 |
| `strata_rag` / `strata_ingest` | domain-knowledge bytes, embeddings, pinned-leaf retrieval | §7.6, §10.2 |
| Keycloak | identity | §10.2 |
| Kubernetes cluster | workload; operations reach it only through the ops toolkit and broker | §10.1, §11.3 |
| `licenses` / `billing_service` | entitlement, charging, metering reconciliation | §10.1, §11.9 |
| Coding fleet and tool backends | repository provisioning, tests, security audit, media/AHTAPol tools | §11.2, §11.3 |

External systems at the envelope edge: the agent platform (MCP consumer), the shared website
harness (scaffolding/hosting the conveyor publishes into), the coding fleet and tool backends, the
owner's private fleet (reference input only), and the product applications the tenant owns
(`docs/SPEC_V2.md` §0.4; `docs/plans/architecture/capability-model.md` §3.5).

### 5.3 Deployment measurement

The latest written deployment measurement is `docs/SPEC_V2.md` §1.1 (2026-11-10): the app is live
on main `85487a04`, 3 pods, `/health` and `/health/ready` 200 on `:8930`. That is a historical
record, not a live probe; the **current deployed revision, pod count and health are `to measure`**.

## 6. As-is gaps and issues

The four gap shapes TOGAF phase E consumes. No remedy is stated here; remedy belongs to the future
state.

### 6.1 Capability with no application service

- **C-10 Marketing** and **C-11 Sales** have no action family (`docs/plans/architecture/capability-model.md`
  §5.3); the census has no `campaign.*`, `lead.*` or `sales.*` action.
- **C-07's standing improvement loop** is project **C1**, measured `planned`; instruments exist,
  the standing loop does not.
- The **T12 one-organisation loop** is `unproven`; no cross-capability cycle is proven.

### 6.2 Application with no data owner

- **29 of 72 project rows measure zero actions, zero modules and zero tables**; **40 of 71 measure
  zero actions** (`docs/design/data/coverage.json`). Where no action family exists, no served
  application service owns a data aggregate.
- **Two executable-process vocabularies coexist.** `crates/workflow` (the V1 DAG engine, kept until
  the last flow retires — `Cargo.toml` lines 8–9) and the served `processes.*`, `workflows.*`,
  `workflow_runs.*`, `process_maps.*`, `process_runs.*` families sit beside the V2
  `procedure`/`procedure_step` PDDL model (§5.6, §10.3). P1/P10 require one record per fact and one
  engine; today the tree measures both.
- `apps/billing-shim`, `apps/inference-router` and `apps/licenses` are service-side components
  whose records belong to `billing_service`/`licenses`/the router (§10.1), not to a conveyor
  aggregate. Their internal persistence and retention are **`to measure`**.

### 6.3 Data with no technology service

- **Tables exist without a served action family.** T1 measures **11 tables / 0 actions**, T10
  **1 table / 0 actions**, T13 **4 tables / 0 actions** (`docs/design/data/coverage.json`); the
  migrations exist, but no `actions.json` family reads or writes those aggregates through the
  registry.
- **The §10.3-to-migration mapping is not enumerated.** The coverage record counts tables per
  project (T9 measures 11, T19 measures 5, T10 measures 1) but does not say which named table each
  count covers. Mapping every `benefit_*`, `architecture_*` and `meeting_*` name to a migration is
  **`to measure`**; the aggregates are specification until that mapping exists.

### 6.4 Technology with no owner / no mechanism

- **`ops.host_*` is declared but does not exist until T7.** §10.4.1 states that until T7 lands the
  mechanism, host operations have no served action; a procedure must not claim them.
- **MinIO bucket administration is not a job action** (§11.10) and no owner for bucket lifecycle is
  named in this repository: **`to measure`**.
- The **shared website harness** is an external system the conveyor publishes into and does not
  own; W1 is measured `planned` (§0.4, D82).
- The **coding fleet, media/AHTAPol tool backends and the cluster** are owned per service or by the
  cluster, outside this repository (§10.1, §11.2); their runtime ownership is not a conveyor row.

### 6.5 Proof gap (the headline)

**49 of 72 rows are `unproven`** by the coverage record's live-probe rule and **19 are `planned`**;
only **2 are `built`** (S08, S10) and **1 is `standing`** (PLATFORM). The served surface is broad
`docs/design/data/actions.json` (version 1, a build output) contains **1392 actions** across **207
distinct family prefixes**. The largest measured families include: `research.*` 119,
`architecture.*` 44, `blog.*` 38, `erp.*` 38, `github.*` 37, `media.*` 30, `compliance.*` 29,
`projects.*` 24, `storyboards.*` 24, `studio.*` 24, `benefits.*` 22, `ops.*` 22, `produce.*` 22,
`book.*` 21, `cards.*` 20, `coding_workspaces.*` 20, `content.*` 19, `data.*` 19, `analyse.*` 18,
`documents.*` 17.
**code-present, proof-thin**, and every statement of "live" beyond §1.1's 2026-11-10 record is
`to measure`.

## 7. What this baseline does not claim

- **Not the future state.** This is the as-is; the target is
  [`programme-architecture.md`](programme-architecture.md).
- **Not a live probe.** None was run for this document. The last written deployment measurement is
  §1.1 (2026-11-10); the current live state is `to measure`.
- **Not delivery status.** Status is `docs/design/data/coverage.json` and `seed/programme.json`
  (§0.2, §0.7); this document repeats them and does not upgrade them.
- **Not a full TOGAF metamodel or a certification claim.** The tailored ADM profile of §8.1 is the
  frame, not full conformance.
- **No invented names.** Every table and action family cited is named in `docs/SPEC_V2.md` §10.3,
  §10.4 or §11.8, or is a family prefix present in `docs/design/data/actions.json`.
- **Not the product runtimes, the shared website harness or the agent platform.** They are external
  at the envelope edge (§0.4, §0.6).
- **Not the owner's private fleet.** It is reference input only.
- **Not a maturity score.** The capability model's maturity column is a target on the §8.1 0–5
  scale; measured maturity is `to measure`.

### `to measure` register

1. Current deployed revision, pod count and `/health` (last written: §1.1, 2026-11-10).
2. Which seeded jobs are bound to a published immutable release, and which of the 5 `active` jobs
   have live runs.
3. The live table count (coverage sums are per-project sightings, not a deduplicated schema); the schema catalogue derives 239 tables from the migrations (`data-entities.json`, 2026-12-15).
`docs/design/data/actions.json` (version 1, a build output) contains **1392 actions** across **207
distinct family prefixes**. The largest measured families include: `research.*` 119,
`architecture.*` 44, `blog.*` 38, `erp.*` 38, `github.*` 37, `media.*` 30, `compliance.*` 29,
`projects.*` 24, `storyboards.*` 24, `studio.*` 24, `benefits.*` 22, `ops.*` 22, `produce.*` 22,
`book.*` 21, `cards.*` 20, `coding_workspaces.*` 20, `content.*` 19, `data.*` 19, `analyse.*` 18,
`documents.*` 17.
5. MinIO bucket and tenant-prefix inventory, and the bucket-lifecycle owner.
6. `ops.host_*` mechanism and its owner (absent until T7, §10.4.1).
7. `apps/billing-shim`, `apps/inference-router` and `apps/licenses` internal persistence and
   retention.
8. ~~The §10.3 table-name-to-migration mapping~~ — enumerated at the baseline: every catalogued
   table carries its `created_in` migration in `docs/design/architecture/data-entities.json`
   (239 tables; 183 migrations).
9. The measured architecture maturity score (the capability model's column is a target, not a
   measured value).
10. V2 route coverage in `apps/web` (the 31 design-pack screens are design evidence, not app
    routes: measured `live` 11, `legacy` 7, `proposed` 5, `unproven` 8).

The two diagrams are
[`current-state-domains.mmd`](../../design/architecture/diagrams/current-state-domains.mmd) and
[`current-state-data.mmd`](../../design/architecture/diagrams/current-state-data.mmd).
