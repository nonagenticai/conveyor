---
document: architecture/programme-architecture
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
---

# Programme target architecture

This is the programme-level architecture description of the conveyor capability envelope: one
multi-agent framework that carries a real outcome from strategy to a completed work package, through
three surfaces, for the tenant product applications it serves (`docs/SPEC_V2.md` §0, D80–D86). It is
the target the delivery projects in `docs/plans/P0-programme-definition.md` §3 item 3 (the blueprint)
and `docs/design/Program_Architecture_and_Benefits_Realization.md` §2, §2.1 are held to.

## 1. Purpose and scope

The document answers, at programme level, the four architecture questions — business, application,
data and technology — for the framework and the applications it carries. It exists so that every
delivery project can be assessed against one stated target and one set of ownership boundaries,
instead of each project deriving its own local architecture.

- **In scope:** the framework's capability map, its application structure, its data ownership, its
  technology layer, its surfaces and its improvement loop at the envelope registered in
  `docs/SPEC_V2.md` §0 and `docs/design/Program_Architecture_and_Benefits_Realization.md` §2.1.
- **The authority for status is not this page.** Live status is the coverage record
  (`docs/design/data/coverage.json`) and the programme seed (`seed/programme.json`), per
  `docs/SPEC_V2.md` §0.2 and §0.7. Where this page names a project, that project's state is read
  from the record, not inferred here.
- **Audience:** the Board, the programme architect, and the solution architects of the delivery
  projects whose designs this target governs.

## 2. Architecture principles

The architecture is governed by the one PF-1 v5 principles catalogue: **33 entries AP-01…AP-33** —
20 core principles (`AP-01…AP-10` system invariants; `AP-11…AP-20` architecture principles) and 13 data
principles (`AP-21…AP-33`). The committed snapshot is `docs/architecture/principles/catalogue.v5.json`
and `docs/SPEC_V2.md` §3 is its checked projection; this document invents none and re-words none. The
retired old id series resolve through the crosswalk in `docs/SPEC_V2.md` §15.1 (D100).

| # | Short name | Statement |
|---|---|---|
| AP-01 | Decision ladder | Rule → laya → generation → human: an LLM never selects, routes, classifies or approves. |
| AP-02 | Card, action and evidence | No work without a card; no transition without an action; no completion without evidence. |
| AP-03 | Independent approval (dual control) | The executor never approves its own work; dual control applies to every gate, with D77's sole-holder exception recorded on the decision. |
| AP-04 | Measurement before adoption | A change to a procedure, prompt, job or code path needs a frozen instrument, a version pin and a noise band before adoption. |
| AP-05 | Meta-jobs are ordinary jobs | PM, coach, kata, development and operations use the same catalogue, card, run and approval primitives; no role is hard-coded. |
| AP-06 | Builds itself under its own gates | Development projects change conveyor and dependency repos through the same lane, PR, CI, review, merge and deploy gates. |
| AP-07 | Fail closed on missing configuration | An unresolved binding, pack, prompt source or tool refuses before the first model call or action, naming what is missing. |
| AP-08 | Model calls ledgered and budgeted | Every inference call writes an `inference_call` row and is bounded by a per-run and per-tenant budget. |
| AP-09 | No speculative aggregates | A table or aggregate exists only when a named procedure uses it and a metric reads it; zero-use is retired. |
| AP-10 | Tenant configuration over code | Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values. |
| AP-11 | One record per fact; one model, store, registry | No concept is stored in two systems; the programme is rows in one Postgres database through one action registry, one table and one set of actions per concept. |
| AP-12 | Every mutation is an action | Every write goes through an action with scope, tenant, precondition and event; no handler, UI or script writes SQL. |
| AP-13 | Structural tenant isolation | Every tenant-owned table enables and forces row-level security; every query runs under the tenant scope, and a cross-tenant id resolves to 404. |
| AP-14 | Publication is a decision | A row is public only when an admin's publish decision makes it public; author writes never publish and author markup is never executable. |
| AP-15 | Versioned, attributable, reversible outputs | Every text output carries author, content hash and revision history; every edit is versioned and restore copies a version forward. |
| AP-16 | Programme truth is computed | Project status, units, dependencies and expected outputs come from measured sources and are regenerated by scripts, never hand-written. |
| AP-17 | Gates refuse | A quality gate is a refusal with an actionable reason, exercised by a test that proves the refusal; a gate that never refused in a full cycle is broken. |
| AP-18 | Typed dependencies, explicit gates | A project dependency is typed and the programme gate enforces its blocking kind; a tranche review is a programme decision on evidence. |
| AP-19 | Secrets never leave their boundary | A secret is write-only: no action returns its value, and no secret, token or private host enters the public repository or a published output. |
| AP-20 | One deployable service per concept | A service the organisation depends on is this workspace's own code or an absorbed, contract-tested module behind an action; a second deployment of the same concept is retired. |
| AP-21 | One record database, born-locked | Every service owns exactly one database and one user; exchange is by typed action, not by join. |
| AP-22 | Tenant isolation is a database policy | Every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy keyed on `app_current_tenant()`; a table without a tenant column is a deliberate global named in the catalogue's `tenancy_allowlist` with its reason. |
| AP-23 | Identity and concurrency are explicit | Rows carry `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`; an append-only fact carries `created_at` and no `version`. |
| AP-24 | The outbox is the only fan-out source | `event` is the transactional outbox: a state change and its event commit together, and every consumer reads the outbox rather than another domain's tables. |
| AP-25 | Append-only facts vs mutable aggregates | Every table declares its `lifecycle_class` (`append-only`, `mutable`, `soft-delete`, `configuration`), and the catalogue check verifies the declaration against the derived columns: append-only carries no `updated_at` or `deleted_at` without an authored exception and reason, soft-delete carries `deleted_at`, and mutable or configuration carries no `deleted_at`. |
| AP-26 | Generated artefacts are never hand-edited | Generated artefacts — the physical catalogue, the canonical ERD and the published design snapshot — are written only by their generator; a hand edit fails the check. |
| AP-27 | Metadata is data, generated and annotated | The catalogue derives the physical facts from the migrations and authors only what SQL cannot say; a field is described before it can be used: a column with no definition, owner and classification is a gate failure, not an omission. |
| AP-28 | Lineage is a derived read model | Lineage edges are computed from recorded ledgers, stored references, hashes and declared schema or model links; the record does not add a write path only to please a lineage graph. |
| AP-29 | Governance is rows | Owner, steward, classification, retention class, quality rule and threshold are rows or catalogue fields with an evidence gate; measures are computed at read time from rows (D37), never stored as opinions. |
| AP-30 | Master data once | Every master fact has one canonical key and one system of record; a cross-system identity is a pinned crosswalk entry, and the record never copies another system's row to resolve identity. |
| AP-31 | Lifecycle is declared and verified | Append-only facts, mutable aggregates, soft-delete rows and retention classes are declared; the catalogue check verifies the declaration against the columns; retention is a policy with an enforcing test, not a constant in a prune function. |
| AP-32 | Dissemination is evidenced | Every served page or published output carries a recorded reference (id, hash, version) to the document rows and record rows it was produced from. |
| AP-33 | External stores are in the inventory | Every persistent store is named with its owner, boundary, retention class and access path; a persistent store that appears in no inventory is drift. |

Each structural choice below names the principle it serves. A deviation from a principle is an
`architecture_contract` decision or a waiver, never a silent fork (`docs/SPEC_V2.md` §8.1).

## 3. Context

The actors, the product applications and the external systems are drawn together in
`docs/design/architecture/diagrams/context.mmd`; this section states the same boundary in words.

- **Actors.** Human seats decide at gates; job bindings execute work; both act inside the
  conveyor's own model (`docs/SPEC_V2.md` §2, §4). `app_user` and `job_binding` are the two seat
  kinds (`docs/SPEC_V2.md` §6.8, §10.3).
- **Conversation clients are consumers, not the architecture.** The separate agent platform is an
  MCP client of the conveyor, not a fourth surface and not a shared runtime (`docs/SPEC_V2.md`
  §0.3, §10.1, D81/D59).
- **Product applications.** The framework serves the product applications the tenant owns:
  merqi.nl (marketing), raisemytickets.com (ticketing sales, whose conversation runtime is the
  separate agent platform) and the w2v media estate. For each, the conveyor authors and publishes
  marketing, sales and website **content**; it does not absorb the product application's runtime
  (`docs/SPEC_V2.md` §0.4, D80/D82). Website scaffolding and hosting belong to a separate shared
  harness the conveyor publishes into and does not own (`docs/SPEC_V2.md` §0.4, W1).
- **External systems.** Reached only on stated seams (`docs/SPEC_V2.md` §10.1, §10.2): laya
  (System-1), the inference router (generation), strata for domain-knowledge bytes and embeddings,
  the coding/ops/media tool backends through the tool broker, MinIO for object storage,
  `licenses`/`billing_service` for entitlement and metering, and Keycloak for identity.

## 4. Business layer — capability map

The authoritative capability catalogue is the `capability` aggregate: **24 defined**
(`C-01…C-24`), of which **24 are the active catalogue** (`C-01…C-24`) once C-U1
(#3147) lands — `C-11` Sales opened with M3 on 2026-12-27, and `C-23` Research and `C-24` HR
staffing are the owner's 2026-12-27 additions (OD-34, OD-36)
(`docs/plans/architecture/owner-decisions-2026-12-27.md` §2; the dated 2026-12-19 decision record
`docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md`
§3 carries the original 22; the migrations seed no C-01…C-24 rows at this head). It is grouped
into seven **L1 capability domains**, seeded as per-tenant platform defaults that tenants may
relabel and extend:

| L1 default capability domain | Capabilities (L2) |
|---|---|
| `strategy_architecture` | C-18, C-02, C-19, C-20 |
| `programme_benefits` | C-01, C-21 |
| `organisation_governance` | C-05, C-06, C-24 |
| `delivery_operations` | C-03, C-04, C-09 |
| `market_content` | C-10…C-15 |
| `measurement_data` | C-07, C-16, C-22, C-23 |
| `platform_tools` | C-08, C-17 |

The five `docs/SPEC_V2.md` §0.2 items below are **programme delivery areas** (project groupings),
not capability domains. Every delivery area is a registered project group; the live status is the
coverage record, never this table.

| Delivery area | What the tenant gets | Projects |
|---|---|---|
| **Organisational management** | the model itself: positions, releases, bindings, decision ladder, forums, RACI | T0–T4, T7–T12, T19, T19F, T20 |
| **Software delivery** | development projects, the coding estate, tool authoring and BYO | T6, T13–T17 |
| **Marketing and sales** | pull-based campaigns, leads as typed cards, sales procedures | M1–M4 (definition: M0) |
| **Content, web and media** | text, documents, stills and audio content; website content authoring and publishing; analysis and redesign | M5A–M5C, W1, the blog and asset-authoring registers |
| **Measurement and improvement** | evals, benchmarks, metering, the CMMI-5 loop; data governance, lineage, master data and metadata | T11, S17–S21, C1, C2 |

T11 is listed by `docs/SPEC_V2.md` §0.2 under both organisational management (inside T7–T12) and
measurement and improvement; the duplication is the spec's and is reproduced, not resolved here.
The blog and asset-authoring registers are project rows (`BLOG-PROGRAMME`, `ASSET`) in
`docs/design/Program_Architecture_and_Benefits_Realization.md` §2.1.

### 4.1 The outcome chain

One record and one gate set carry four layers; a layer never invents a second store for the layer
above (`docs/SPEC_V2.md` §0.1).

| Layer | The work | The rows that carry it | The jobs that staff it |
|---|---|---|---|
| **Strategy** | mandate, portfolio, programme, benefits, tranches | `programme`, `portfolio`, `benefit_profile`, `programme_tranche` (§8.3) | SRO, BCM, programme manager |
| **Tactical programme and architecture management** | blueprint, ADM phases and plateaus, contracts, compliance, change | `architecture_artifact`, `architecture_contract`, `governance_body` (§8.1) | programme architect, PMO lead, quality manager |
| **Operational project execution** | charter, WBS, baseline, gates, closure | `project`, `wbs_node`, `project_baseline`, meetings and approvals (§5, §8.2) | project manager, PM, coach |
| **Operational work-package completion** | story, scenarios, DoR/DoD, card, run, evidence | `card`, `run`, `approval`, `action_invocation`, `event` (§5.8, §7) | the bound job, kata, operations |

Top-down management sets the objectives, baselines and gates; bottom-up improvement (kanban-coach
and kata, `docs/SPEC_V2.md` §6.4–§6.5) changes the configuration that produced them. Both write the
same decision ledger (`docs/SPEC_V2.md` §0.1). The programme's benefits logic — a capability gives a
team a new option, an operational outcome is what the programme is judged on — is set out in
`docs/plans/P0-programme-definition.md` §6.

The capability map and the outcome chain are drawn in
`docs/design/architecture/diagrams/programme-capability-map.mmd` and
`docs/design/architecture/diagrams/outcome-chain.mmd`.

## 5. Application layer

The application is **one binary** (`docs/SPEC_V2.md` §1.4, §2, §10.6). Its parts are:

- **One action registry.** Every state transition is a typed action; the registry is the served
  spec, and no mutation bypasses it (AP-02; `docs/SPEC_V2.md` §10.4). Action families are grouped in
  `docs/SPEC_V2.md` §10.4 rather than listed here.
- **Executors.** A job's executor is `procedure | internal_agent` (`docs/SPEC_V2.md` §4.2, D22 as
  amended by D46). The two live kinds are an extensible `executor_kind` (`docs/SPEC_V2.md` §12, T0).
  The run path is shared, so a new executor kind does not fork it.
- **The decision ladder L0–L3.** L0 rule, L1 System-1 (laya), L2 generation, L3 human
  (`docs/SPEC_V2.md` §7.1; drawn as `LAD` in `docs/design/architecture/diagrams/context.mmd`).
  L2 has no path to a state transition — the Rust type system refuses it (AP-01).
- **The tool broker.** `tools.call` is the only way a run reaches a job backend
  (`docs/SPEC_V2.md` §11.3): resolve the binding and pinned version, check effect and budget,
  validate the closed input schema, resolve the credential by alias, call the registered
  destination alias, normalise and redact, then record one `tool_call` row and one event. The
  broker is in-process — no sidecar, no new port (`docs/SPEC_V2.md` §10.6).
- **Instruments.** Evals, benchmarks, hillclimb, the inference ledger and metering measure the
  configuration (`docs/SPEC_V2.md` §0.5; `INS`/`MET` in `context.mmd`). They are what a change is
  adopted against (AP-04).
- **The four work units.** Job, card, approval and run are the only units; everything else is a
  view or an instrument (`docs/SPEC_V2.md` §2, AP-05).

## 6. Data layer

**The four units are durable rows.** A job is a configured position and an immutable release; a
card is a work package with an owner, a state and evidence; an approval is the one human-escalation
primitive; a run is one attempt, recorded (`docs/SPEC_V2.md` §2). The work hierarchy is
portfolio → programme → project → WBS → work package (card) → run (`docs/SPEC_V2.md` §5.1), and the
work-package row-level contract is the §5.8 story, scenarios, DoR and DoD.

**Ownership — one record per fact (AP-11).** The ownership matrix in `docs/SPEC_V2.md` §10.1 is the
authority. In summary: the conveyor owns the organisation catalogue, tool estate, work and
governance rows, and the document catalogue; domain-knowledge bytes and embeddings belong to
strata; models and inference belong to the inference router and laya; charging and entitlement
belong to `licenses`/`billing_service`; git/CI and Kubernetes are executed by the coding fleet and
the cluster through the broker; the agent platform's conversations and autonomy configuration are
its own product. The join between systems is a pinned reference, never a copy.

**Proposed aggregates are not restated here.** The data-model additions are proposed and refined in
the slice plans, so this description cites `docs/SPEC_V2.md` §10.3 (data model additions) and §10.4
(action families) rather than asserting table or action names of its own. Document bytes are
`document` + MinIO under tenant-separated prefixes (`docs/SPEC_V2.md` §10.1, §11.10).

**Full-scope data and the data-management target.** The record DB is the spine; the external
service stores under `apps/*`, the `strata` knowledge store, MinIO object storage, the served
record/design pack and the execution references complete the scope — measured in
[`data-architecture-review.md`](data-architecture-review.md) §2 (370 record tables in 13 contexts;
24 migration files and 88 tables across four service stores; strata and MinIO pins; the served
record snapshot/pages). One system of record per fact holds across the scope and the join is a
typed action or a pinned reference, never a copy. The target adds no second store: metadata
(column dictionary, glossary, annotations), data governance (owner and steward, classification,
retention class, quality rules and thresholds), data lineage (a read model over the ledgers and
pinned references) and master data (the master entity register and the cross-system identity
crosswalk) are rows and read models with gates, ordered in
[`data-maturity-roadmap.md`](data-maturity-roadmap.md) (H0–H3) with principles AP-27…AP-33 and findings
`DA-R01`–`DA-R10`. The existing `architecture_maturity` (TOGAF nine dimensions) and
`metrics.maturity` (C0–C5 process evidence) remain distinct instruments; data maturity is computed
in the roadmap's read model.

## 7. Technology layer

- **PostgreSQL 19** is the estate's standard application database; the conveyor uses one schema
  (`docs/SPEC_V2.md` §1.4) on the same Postgres it already runs (`docs/SPEC_V2.md` §10.6). It is the
  only system of record for
  conveyor rows; the event bus is a nudge, never the record (`docs/SPEC_V2.md` §10.6).
- **MinIO** provides object storage for documents and bytes, written by the conveyor's own storage
  adapter with a content hash, a size cap and tenant-prefixed keys (`docs/SPEC_V2.md` §10.1,
  §11.10).
- **The inference router** serves text generation; **laya** is the System-1 choice/score service;
  media inference is served by the media path (`docs/SPEC_V2.md` §10.1, §7.2). The conveyor holds
  no model (`docs/SPEC_V2.md` §10.6).
- **Cross-cutting services.** **Identity** (Keycloak) authenticates every tenant-scoped call;
  **laya** serves System-1 choice and scoring across capabilities; **`licenses`/`billing_service`**
  carries entitlement, charging and metering reconciliation for paid calls (`docs/SPEC_V2.md`
  §10.1, §11.9). Like PostgreSQL, Redis and the cluster they serve every capability, not one
  service (`docs/SPEC_V2.md` §10.1, §10.6).
- **The Kubernetes cluster** runs the workload; operations reach it only through the ops toolkit
  and the broker, with namespace-scoped authority and declared effect classes (`docs/SPEC_V2.md`
  §10.1, §11.3, §11.4).
- **Deployment shape.** Same binary, same Postgres, same namespace, no new port (`docs/SPEC_V2.md`
  §10.6, `:8930`). Durable jobs scale by worker replicas; each run is bounded by its budget; the
  queue is `FOR UPDATE SKIP LOCKED` (`docs/SPEC_V2.md` §10.6).

## 8. Surfaces

There are exactly three ways a user reaches the conveyor; every other client consumes one of them
(`docs/SPEC_V2.md` §0.3, D83). Telegram stays beside them for approving work (`TELEGRAM-APPROVALS`,
owner, 2026-12-30).

| Surface | What it is | Contract |
|---|---|---|
| **Leptos web UI** | `apps/web` — the operator's destinations | the tenant session and the action registry |
| **Bevy game UI** | `apps/walk` — the Gemba Walk client (ADR 0021) | the same registry and the parity gate |
| **MCP** | the conveyor's own `/mcp` | task-level `projects.execute`; approvals as task input requests |

The agent platform is an MCP client, not a fourth surface (`docs/SPEC_V2.md` §0.3). The web and
game surfaces are co-equal contracts, which is why the parity gate is part of the surface rule.

## 9. Measurement and improvement — the CMMI-5 loop

The configuration — roles, jobs, processes, procedures, prompts, tools — is measured like any other
subject (`docs/SPEC_V2.md` §0.5, D85): a change needs an instrument, a frozen version, a held-out
case and a noise band before adoption (AP-04). The improvement loop is the CMMI-5 shape by design
(D86): process-performance baselines, causal analysis on the deviation, a configuration change, and
an adoption decision recorded against the measurement. The instruments exist; the C1 project makes
the loop standing rather than occasional (`docs/SPEC_V2.md` §0.5, §12).

The loop is the feedback edge that closes the outcome chain (drawn in
`docs/design/architecture/diagrams/outcome-chain.mmd`): bottom-up improvement changes the
configuration that produced the work, and both the top-down and bottom-up paths write the same
decision ledger (`docs/SPEC_V2.md` §0.1).

## 10. Deployment and operation

- **Delivery is a project type, not a release habit.** A `delivery` project moves
  charter → plan → build → verify → release → close, gated at design (conditional), merge, deploy
  and close (`docs/SPEC_V2.md` §5.2). An `operations` project moves detect → triage → mitigate →
  resolve → postmortem and carries the destructive-action gate (`docs/SPEC_V2.md` §5.2, §9.2).
- **The cluster is downstream of code.** Deployment consumes the build; it does not absorb a broken
  workflow into infrastructure (programme direction; the delivery and operations gates are the
  control, `docs/SPEC_V2.md` §5.2, §11.4).
- **Irreversible actions are gated.** Effect classes and gates in `docs/SPEC_V2.md` §11.4 govern
  destructive writes; an approval with no evidence is refused (AP-02, §5.4).
- **Deployed identity is verified, not assumed.** A merge or a green CI is not proof of a live
  release; the release is verified against the deployed revision and a live probe (the
  release-manager role in the repository's role table; `docs/SPEC_V2.md` §5.2 deploy gate).

## 11. Conformance

- **Artefact standard.** This description is produced to the T9 artefact standard
  (`docs/plans/T9-architecture-capability.md` §4.1, `docs/SPEC_V2.md` §8.1): an
  `architecture_artifact` is a typed row (catalog, matrix or diagram) with the common metadata —
  title, status, version, author and date, reviewer and review date, related project, purpose/
  stakeholders/scope, published document or contract — plus its `phase_code` and `plateau`
  (`psa` | `hld` | `sd`). This document is the published **document** behind the row for the two
  diagrams it references, which register as `type='diagram'` with their own viewpoint.
- **ADM phase and plateau.** Phase and plateau are assigned by the tenant's `adm_profile`, not
  asserted here (`docs/SPEC_V2.md` §8.1, `docs/plans/T9-architecture-capability.md` §4.1). This
  description is programme-level: it states the target the ADM phases and plateaus refine, and each
  delivery project's own design sits under the live `architecture_contract` that governs it.
- **Compliance.** A delivery project cannot pass its design gate without that live contract; the
  Phase-G compliance review is per delivery project, records one typed level, and a waiver names
  its accepting owner and reassessment date (`docs/SPEC_V2.md` §8.1).

## 12. Reference inputs

The owner's private development fleet is a reference source, never a dependency: its delivery
machinery informs the unit protocol and gate evidence, and its blog-authoring pipeline informs the
content and web-presence projects. The mapping is
[`../reuse/fleet-reference-inputs.md`](../reuse/fleet-reference-inputs.md); no fleet script,
credential or private prompt is copied into this repository.

## 13. Not claimed

- **Not TOGAF certification or full conformance.** This is the tailored ADM profile for software
  delivery described in `docs/SPEC_V2.md` §8.1, not a claim against the full standard.
- **Not delivery status.** Status is the coverage record and the programme seed, never this page
  (`docs/SPEC_V2.md` §0.2, §0.7).
- **Not the product application runtimes or the shared website harness.** The conveyor authors and
  publishes content; it owns neither (`docs/SPEC_V2.md` §0.4, D80–D82).
- **Not the agent platform.** It is a separate product and an MCP consumer with no shared runtime
  and no shared decision store (`docs/SPEC_V2.md` §0.6, D81/D59).
- **Not tenant provisioning** (`docs/SPEC_V2.md` §0.6) and **not video/render production**, which
  stays deferred under D7 (`docs/SPEC_V2.md` §0.6, D84), except in M5V (`M5V-VIDEO`, owner,
  2026-12-30).
- **No second store and no second workflow engine.** There is one record per fact and one engine
  (`docs/SPEC_V2.md` §5.8 non-goals, AP-11, AP-09).
