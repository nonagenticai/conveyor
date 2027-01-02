# SPEC V2 — conveyor: the organisational operating model

 "when in doubt take the least efficient route
  and actually do the entire fully and durable work, the extra mile, the full confirmation of correctly used procedures and the full confirmation of quality"

 gradually i have increased the program scope of the conveyor buildout to also include Movies/nogenticai/agent/ and to conceptually include my merqi.nl and raisemytickets.com and w2v application capabilities.
  with w2v and merqi capabilities I mean that the conveyor becomes a multi-agent framework that is capable of everything necessary to create strategy, tactical program/architecture management, operational
  project execution, operational work package completion.
  the result is that when the conveyor is fully implemented, the framework will be capable of doing marketing and sales work for all my applications (and those of other tenants in the future), including
  management and authoring of the websites for the different apps, as well as all software related work to create and manage and evolve the applications (including the conveyor application itself) and be capable
  of creating all multi-media content necessary to do the (pull-based) marketing and sales activities.
  the conveyor has 3 ways a user can interact with it: 1. leptos ui, 2. bevy game ui, 3. mcp (used by agent platform).
  the conveyor is capable of full top-down management with bottom-up continuous improvement (through kanban-coach and kata), and has the ability to evaluate/benchmark its configuration (roles/process/procedures
  in database) using eval and benchmark tools. the conveyor is capable of end to end achievement of real outcomes with strong error correction. the conveyor is applies architecture, program and project
  management processes and principles the way a human organization would. the conveyor has strong telemetry that is used to improve the configuration (prompts, agents, tools, processes, procedures) and is CMMI
  level 5 (continuously improve based on measurements) by design from day 1.

**Repo:** `nonagenticai/conveyor` · **Host:** `conveyor.nonagentic.ai` · **Port:** 8930 (existing; no new port)
**Date:** 2026-11-11 · **Status:** adopted 2026-11-26 · the V2 model is implemented and operating
**Relationship to `SPEC.md`:** V1 (2026-11-07) remains the build record and stays binding for the slices it defines.
V2 extends it — it adds **the organisation that works the conveyor** and **the work hierarchy that organisation
needs**. V1 decisions D1–D27 stand unless a V2 decision explicitly extends or amends them (Appendix B). No V1 slice
is re-opened by this document.

**Adoption record (2026-11-26).** This document is the adopted V2 operating model. It was reviewed in three
sessions (the v1 review record lives in the archived v1 PRs: a deep adversarial audit returned NO with four
findings, all fixed, and a fresh validator returned PASS); the decisions run to D100 as §15.1 records, and §15.2's
open questions were resolved or renumbered by those decisions, so the current text is authoritative. The model is
live: `apps/web` carries the §10.5 destinations as real routes with Playwright specs, the programme's
TOGAF/SAFe/PMP/MSP artefacts are rows with gates and evidence, and the programme record is published at
`conveyor.nonagentic.ai/design/`. Where this document and the live record disagree, the record is the measurement
and the divergence is a finding to reconcile, not a licence to edit the text.

> **In one paragraph.** V2 turns the conveyor from a work system into an organisation. Jobs are configured positions
> (industry → department → job) that receive cards, decide with rules and laya in typed decision forums, generate with
> LLMs behind gates, and prove their work with runs and instruments. PM, kanban coach, kata, development and operations are jobs, not code.
> TOGAF/SAFe/PMP artefacts are rows, gates and evidence. Every cluster service a job may call is a versioned, bound,
> audited tool. The conveyor develops and operates itself under the same gates it imposes on any work. **The conveyor
> owns its whole model and is as self-contained as possible**: it reuses ideas — and where useful, code — from the
> agent, w2v, fr and care-bus applications, but holds no runtime dependency on any of them and treats the agent
> platform only as a user-interaction front end over MCP.

---

## 0. Scope and capability envelope

The owner's scope statement is a decision, not a preface. The conveyor is one **multi-agent framework**
that carries a real outcome from strategy to completed work package, for the conveyor's own estate and
for the tenant product applications it serves. Sections 4–12 define the model; this section fixes what
the model is *for* and where its edge is (D80–D86).

### 0.1 The outcome chain

One record and one gate set carry four layers; a layer never invents a second store of the layer above.

| Layer | The work | The rows that carry it | The jobs that staff it |
|---|---|---|---|
| **Strategy** | mandate, portfolio, programme, benefits, tranches | `programme`, `portfolio`, `benefit_profile`, `programme_tranche` (§8.3) | SRO, BCM, programme manager |
| **Tactical programme and architecture management** | blueprint, ADM phases and plateaus, contracts, compliance, change | `architecture_artifact`, `architecture_contract`, `governance_body` (§8.1) | programme architect, PMO lead, quality manager |
| **Operational project execution** | charter, WBS, baseline, gates, closure | `project`, `wbs_node`, `project_baseline`, meetings and approvals (§5, §8.2) | project manager, PM, coach |
| **Operational work-package completion** | story, scenarios, DoR/DoD, card, run, evidence | `card`, `run`, `approval`, `action_invocation`, `event` (§5.8, §7) | the bound job, kata, operations |

Top-down management sets the objectives, the baselines and the gates; bottom-up improvement
(kanban-coach and kata, §6.4–§6.5) changes the configuration that produced them. Both write the same
decision ledger; neither is a side channel.

### 0.2 Capability domains and the projects that deliver them

The authoritative capability catalogue is the `capability` aggregate: **24 capabilities
`C-01…C-24` defined**, of which **24 are the active catalogue** (`C-01…C-24`) once
C-U1 (#3147) lands — `C-11` Sales opened with M3 on 2026-12-27, and `C-23` Research and `C-24`
HR staffing are the owner's 2026-12-27 additions (OD-34, OD-36; C-U0;
`docs/plans/architecture/owner-decisions-2026-12-27.md` §2; the dated 2026-12-19 decision record
`docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md`
§3 carries the original 22; the migrations seed no C-01…C-24 rows at this head). They are
grouped into seven **L1 capability domains**, seeded as per-tenant platform defaults that tenants
may relabel and extend:

| L1 default capability domain | Capabilities (L2) |
|---|---|
| `strategy_architecture` | C-18, C-02, C-19, C-20 |
| `programme_benefits` | C-01, C-21 |
| `organisation_governance` | C-05, C-06, C-24 |
| `delivery_operations` | C-03, C-04, C-09 |
| `market_content` | C-10…C-15 |
| `measurement_data` | C-07, C-16, C-22, C-23 |
| `platform_tools` | C-08, C-17 |

The five items below are **programme delivery areas** (project groupings), not capability domains.
Every delivery area is a registered project grouping in `seed/programme.json`; its live status is
the coverage record (`docs/design/data/coverage.json`, a gitignored build output regenerated and
verified by `python3 scripts/build-coverage.py --check`), never this table.

| Delivery area | What the tenant gets | Projects |
|---|---|---|
| **Organisational management** | the model itself: positions, releases, bindings, decision ladder, forums, RACI | T0–T4, T7–T12, T19, T19F, T20 |
| **Software delivery** | development projects, the coding estate, tool authoring and BYO | T6, T13–T17 |
| **Marketing and sales** | pull-based campaigns, leads as typed cards, sales procedures, the growth/CRM disposition and the retirement of the old applications | M1–M4, M6–M7 (definition: M0) |
| **Content, web and media** | text, documents, stills and audio content; the w2v content toolset and its editing studio; website content authoring and publishing; analysis and redesign | M5A–M5C, M5T, M5V, W1, the blog and asset-authoring registers |
| **Measurement and improvement** | evals, benchmarks, metering, the CMMI-5 loop; data governance, lineage, master data and metadata | T11, S17–S21, C1, C2 |

### 0.3 Interaction surfaces

There are exactly three ways a user reaches the conveyor, and every other client consumes one of them
(D83):

| Surface | What it is | Contract |
|---|---|---|
| **Leptos web UI** | `apps/web` — the operator's destinations (§10.5) | the tenant session and the action registry |
| **Bevy game UI** | `apps/walk` — the Gemba Walk client (ADR 0021) | the same registry and the parity gate |
| **MCP** | the conveyor's own `/mcp` (§11.7) | task-level `projects.execute`, approvals as task input requests |

A conversation product (the agent platform) is an MCP client, not a fourth surface.

### 0.4 Product applications and tenants

The framework serves product applications the tenant owns. The current set is the conveyor itself,
merqi.nl (marketing), raisemytickets.com (ticketing sales, whose conversation runtime is the separate
agent platform) and the w2v media estate; future tenants add their own. For each, the conveyor authors
and publishes the marketing, sales and website **content**; it does not absorb the product application's
runtime (D80, D82).

Website **scaffolding and hosting** are a separate harness repository that the product sites share; the
conveyor authors and publishes content into it and does not own the harness. The web-presence project
W1 is the boundary.

### 0.5 Measurement, evaluation and CMMI-5

The configuration — roles, jobs, processes, procedures, prompts, tools — is measured like any other
subject (D85): a change needs an instrument, a frozen version, a held-out case and a noise band before
adoption (AP-04). The improvement loop is the CMMI-5 shape by design (D86): process-performance baselines,
causal analysis on the deviation, a configuration change, and an adoption decision recorded against
the measurement. The instruments exist (evals, benchmarks, hillclimb, the inference ledger, metering);
C1 makes the loop standing rather than occasional.

### 0.6 Non-goals

- **Video and render production** stay deferred under D7; the multimedia scope is text/documents,
  stills, audio and website content (D84).
- **The agent platform is not absorbed.** It is a separate product and an MCP consumer; there is no
  shared runtime and no shared decision store (D81, D59).
- **Customer care** remains the agent platform's product (D48).
- **Tenant provisioning** stays with the estate's provisioning automation (§11.2).

### 0.7 What this section does not claim

It claims the *envelope*, not the delivery. M1 and M2 are delivered, the M5A–M5C units are in flight,
and W1/C1/C2 are registered with their first units; the status of each is the coverage record and the
queue (`gh issue list --label unit --state open`), measured, not narrated.

---

## 1. Context

### 1.1 What V1 built

V1 built **one Rust application to replace fr, RM, Planka and procedure_management** — the app is live; the old
applications remain until the S14 cutover. It built the machine that can carry work: projects, boards, lists, cards,
runs, approvals, procedures, capabilities, capability agents, knowledge and memory bindings, an inference ledger, a
native SWE-bench harness, evals, evals' hillclimb and the compiled-prompt pipeline.

The V1 build record's last whole-tree checkpoint (2026-11-09, `docs/plans/00-INDEX.md`) measured **83 tables and
243 actions**; S19–S21 lanes moved the registry past 290 served-spec ops that same day, so those numbers are a floor,
not a live figure. The app is **live** at `conveyor.nonagentic.ai`; the recorded deployment measurement of
2026-11-10 is historical — main `85487a04`, 3 pods, `/health` and `/health/ready` 200 on `:8930` — and
superseded: read the current revision, pods and readiness from the deployment and `/health`.

V1 answers *how work is carried*. It does not answer *who the organisation is*: there is no industry, no department,
no job, no programme cadence, no PM/coach/kata role, no self-development project and no operations perspective. A
project is created by a person; a card is typed by a person; the improvement loop exists but nothing staffs it.

### 1.2 The three convergences

V2 exists because three independently built things have arrived at the same shape:

1. **`agent` is a user of the conveyor over MCP.** D19/D21 made the conveyor's own `/mcp` the interface: the agent
   creates a project, starts one durable task (`projects.execute`), answers its approvals as task input requests and
   receives the terminal result (the agent-side plan of 2026-11-08). It is a front end — a conversation surface like
   Telegram — with its own autonomy configuration; it is not a catalogue, an executor or a system of record for
   conveyor work. The **live end-to-end proof is the S06b/S14 gate**, not a claim about today's deployment.
2. **The organisational hierarchy is proven.** The agent platform's KH (D106–D115; its §4 rollout record of
   2026-10-23 reports agent#72 `e47c92e` deployed, migrations `0132`–`0139`, seed v3 applied) demonstrates the model
   the conveyor now implements itself: every job one industry, one or more ordered departments and an optional
   region; a job compiles base → industry → department archetype → job (with region after its parent) into an
   immutable release, with knowledge kinds, packs, instructions, settings, toolsets and System-1 gates. **The
   conveyor reuses the ideas, not the implementation** — it is self-contained (D33).
3. **The conveyor has the work and the proof.** Capability → procedure → step → action|gate is the procedural
   knowledge; `run`/`approval`/`action_invocation`/`event` is the procedural memory; `capability_agent` is the
   executor configuration; `inference_call` is the ledger; benchmark, evals and prompt audit are the instruments.

The missing piece is the **organisation**: the conveyor already carries work and proof, and V2 gives it its own
catalogue, immutable release, binding and inference configuration. The join is internal — no manifest is imported
from another system.

`care-bus-agents` remains the standalone customer-interaction demo; it is **not** part of the organisational runtime.
Customer care is not conveyor work (D48): the conveyor is built for project, continuous-line and line-management
work, starting with a real IT department's development and operations, and later any capability in any industry.

### 1.3 What the field does, and what it does not

As of the sources fetched 2026-11-11:

- **CrewAI** is a strong ergonomic layer for a *crew*: agents with roles/goals, tasks with expected outputs, and a
  `Process` that is either `sequential` or `hierarchical` (a manager agent delegates and validates). Memory is one
  unified `Memory` class over embeddings and a vector index. Typed control lives in **Flows**, not in the Crew
  abstraction; no runtime human-approval gate is documented on the Crews page. It is excellent at *starting* a small
  collaborative process and says nothing about portfolios, phase gates, evidence, budgets or an org chart.
- **ChatDev** has moved to **ChatDev 2.0 (DevAll, released 2026-01-07)**, a zero-code multi-agent platform; its 1.x
  "virtual software company" (CEO/CTO/programmer/reviewer/designer, design→coding→testing→documenting) remains the
  mental model. It demonstrates role specialisation and visible handoffs; it does not attempt an operating model.
- **n8n** is the best deterministic workflow engine we have used: a node graph with per-execution state and error
  branches. Its weakness is the one we measured in our own estate — **348 workflows, 280 of them the generated
  card-type × list matrix**, each carrying its own error exits. A flow engine gives you execution, not a process
  model.

The gap is consistent: the field builds **agent conversations**; real organisations run on **positions, work
products, gates, baselines and evidence**. That is the gap V2 fills, with the rigour the owner asked for — TOGAF for
architecture, SAFe for project/programme management, PMP artefacts — implemented as **executable rows and gates**, not
as documents.

### 1.4 What the previous conveyor taught us

The v4 kanban design (the last serious attempt, in `n8n-designs/design/choices/v4`) had the right roles and the
wrong substrate. We carry its concepts and delete its mechanism. Measured from those documents:

| Finding | Consequence for V2 |
|---|---|
| PM = `project_management`, "the only RM writer after the request", owns phases, artifact sign-offs and TODO/READY prioritisation | Keep the authority split; implement it as a **job** with a charter and gates, not a service account |
| Coach = "protector of flow"; every interruption becomes a coach card; triage transient/defect/decision; remedies `rerun\|move\|repull\|block\|ask\|note` | Keep one-card-per-interruption and the **closed remedy set**; add a recursion depth cap and an evidence requirement |
| Kata = `workflow_engineering`, six Gets, `wf_change`, replay 2/3 | Keep the six Gets and the measured candidate; replace flow-patching with versioned procedure/prompt/code changes |
| 280 generated card-type × list flows; four `wf_*` types "serve nothing"; the generator was deleted ("live flow is the truth") | **No generated flows.** Procedures are data; one engine |
| E32 duplicate card birth; 35 uncovered error exits; the kata record showed no kata closed (a moving count the source warns against quoting); an open-ended coach LLM rung fixed "0 of 22 blocks" | Idempotency is structural; the coach has a closed decision set; a kata that cannot measure is not opened |

The Python substrate is why these fixes never compounded. V2 keeps the Rust substrate V1 built: typed actions, one
schema, one binary, compiler-enforced crate boundaries, no flow generator.

---

## 2. The thesis

**An organisation is a set of positions making decisions and doing work under governance.**

Four units, and only four:

| Unit | What it is | Where it lives |
|---|---|---|
| **Job** | a position: a capability + a procedure + an inference configuration + an authority | `conveyor` (catalogue, release, binding) |
| **Card** | a work package: one unit of assigned work with an owner, a state and evidence | `conveyor` |
| **Approval** | a decision: the one human-escalation primitive (a question is an approval) | `conveyor` |
| **Run** | one attempt at a card through an executor, recorded | `conveyor` |

Everything else is a view or an instrument. Departments, programmes and portfolios organise jobs and cards; knowledge,
memory and tools configure a job; evals, benchmarks and the inference ledger measure it; **a meeting is a decision
forum over those four units — a card, a set of approvals and typed positions — never a fifth record that decides by
itself**; TOGAF/SAFe/PMP supply the process grammar. **The differentiator is not multi-agent conversation — it is that
every handoff, decision and claim is a durable row with an owner, a state and a proof.**

First principles the spec is built on:

1. **An organisation is a decision system, not a chat system.** Agents do not need to talk to each other; they need to
   exchange typed work products through a governed process.
2. **Most decisions are not language problems.** They are choices among configured options. A small calibrated model
   (laya) is cheaper, faster and more auditable than an LLM for that.
3. **Generation is the LLM's only job.** Text, code, plans and reports are generated; they become drafts; applying a
   draft is an action behind a gate.
4. **Trust comes from instruments, not from confidence.** A change is adopted because a held-out eval or benchmark
   moved, not because an agent says it improved.
5. **The system must be able to build and run itself** under the same gates it imposes on any work — otherwise the
   process is theatre.

---

## 3. Principles — PF-1 v5 (AP-01…AP-33)

PF-1 v5 is the one architecture-principles catalogue: **33 entries AP-01…AP-33** — 20 core principles
(AP-01…AP-10 system invariants; AP-11…AP-20 architecture principles) and 13 data principles (AP-21…AP-33)
— adopted 2026-12-19 (D100). The committed hash-bound snapshot
`docs/architecture/principles/catalogue.v5.json` mirrors the governed
`architecture_artifact(type='principles_catalog')` (artefact `01a29265-dc42-7a32-9421-fda93f18518e`, artifact_version 1, live row
version 2, catalogue v5, approved 2026-12-20, superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`). This section is a checked projection of that snapshot and
`scripts/ci/check-principles.py` refuses any divergence. The legacy principle id series are retired; the
old-to-new crosswalk is in §15.1 (D100).

| # | Short name | Principle | Enforcement |
|---|---|---|---|
| AP-01 | Decision ladder | Rule → laya → generation → human: an LLM never selects, routes, classifies or approves. | Decision ladder §7; no path from a generation result to a state transition; D30. Existing. Catalogue citation check NEW. |
| AP-02 | Card, action and evidence | No work without a card; no transition without an action; no completion without evidence. | Domain layer; `card_type.definition` acceptance; `run`/`approval` rows. Existing. |
| AP-03 | Independent approval (dual control) | The executor never approves its own work; dual control applies to every gate, with D77's sole-holder exception recorded on the decision. | Dual control; `decided_by_kind`; `crates/actions/tests/approval_policies.rs` (`allowed_self_approval_cannot_be_stored`); D77; `architecture_phase_review.rs`. Existing. |
| AP-04 | Measurement before adoption | A change to a procedure, prompt, job or code path needs a frozen instrument, a version pin and a noise band before adoption. | Eval/benchmark version pin; sign-offs; noise band; C1/GO-06. Instruments existing; standing measurement instrument gap (parallel track). |
| AP-05 | Meta-jobs are ordinary jobs | PM, coach, kata, development and operations use the same catalogue, card, run and approval primitives; no role is hard-coded. | No hard-coded role logic; every role a `job_key`; seed job catalogue; T3–T7. Existing. |
| AP-06 | Builds itself under its own gates | Development projects change conveyor and dependency repos through the same lane, PR, CI, review, merge and deploy gates. | D34 guardrails; merge/deploy gates; T6 closed; conveyor hooks/CI. Existing. |
| AP-07 | Fail closed on missing configuration | An unresolved binding, pack, prompt source or tool refuses before the first model call or action, naming what is missing. | `409 *_not_ready` with `blocking[]`. Existing. |
| AP-08 | Model calls ledgered and budgeted | Every inference call writes an `inference_call` row and is bounded by a per-run and per-tenant budget. | `inference_call`; per-run/per-tenant budgets; §7.5. Existing; verify budget refusal at HEAD. |
| AP-09 | No speculative aggregates | A table or aggregate exists only when a named procedure uses it and a metric reads it; zero-use is retired. | Design review; D40; `crates/actions/src/toolkits/usage.rs` zero-use report. Existing. |
| AP-10 | Tenant configuration over code | Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values. | `*_policy`/`*_config` rows; policy-change gate; `approval_policies.rs`; review finding. Existing. |
| AP-11 | One record per fact; one model, store, registry | No concept is stored in two systems; the programme is rows in one Postgres database through one action registry, one table and one set of actions per concept. | Ownership matrix §10.1; contract test per seam; `crates/actions/src/lib.rs`; `migrations/*.sql`; registry tests. Existing. |
| AP-12 | Every mutation is an action | Every write goes through an action with scope, tenant, precondition and event; no handler, UI or script writes SQL. | `crates/actions/src/invoke.rs`; `committed_action_dump_matches_the_registry`. Existing. |
| AP-13 | Structural tenant isolation | Every tenant-owned table enables and forces row-level security; every query runs under the tenant scope, and a cross-tenant id resolves to 404. | `crates/store/src/scope.rs`; RLS in every migration; `a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write`; `scripts/check-data-architecture.py --check`. Existing. |
| AP-14 | Publication is a decision | A row is public only when an admin's publish decision makes it public; author writes never publish and author markup is never executable. | `crates/actions/src/documents/revisions.rs`; `crates/render/src/markdown.rs`. Existing. |
| AP-15 | Versioned, attributable, reversible outputs | Every text output carries author, content hash and revision history; every edit is versioned and restore copies a version forward. | `migrations/0042_document_workflow.sql`; `crates/store/src/document.rs`. Existing. |
| AP-16 | Programme truth is computed | Project status, units, dependencies and expected outputs come from measured sources and are regenerated by scripts, never hand-written. | `scripts/build-coverage.py --check`; `crates/store/src/seed_programme.rs`; `scripts/audit-programme-conformance.py`; `scripts/check-output-standard.py`. Existing; `scripts/build-programme-seed.py` retired by design (not restored). |
| AP-17 | Gates refuse | A quality gate is a refusal with an actionable reason, exercised by a test that proves the refusal; a gate that never refused in a full cycle is broken. | `crates/actions/tests/authoring_standard.rs`; `crates/actions/src/programme.rs` (`409 blocked_by`). Existing; refusal-rate instrument NEW. |
| AP-18 | Typed dependencies, explicit gates | A project dependency is typed and the programme gate enforces its blocking kind; a tranche review is a programme decision on evidence. | `migrations/0044_plan_spine.sql`; `crates/actions/tests/plan_spine.rs`. Existing. |
| AP-19 | Secrets never leave their boundary | A secret is write-only: no action returns its value, and no secret, token or private host enters the public repository or a published output. | `crates/actions/src/documents/secrets.rs`; `scripts/ci/no-private-refs.sh`. Existing. |
| AP-20 | One deployable service per concept | A service the organisation depends on is this workspace's own code or an absorbed, contract-tested module behind an action; a second deployment of the same concept is retired. | `docs/decisions/0005-absorption-sequence-and-repo-scope.md`; `crates/actions/src/ops/`. Existing. |
| AP-21 | One record database, born-locked | Every service owns exactly one database and one user; exchange is by typed action, not by join. | Born-locked database provision (CONNECT revoked from PUBLIC); ownership matrix §10.1; contract test per seam. Existing. |
| AP-22 | Tenant isolation is a database policy | Every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy keyed on `app_current_tenant()`; a table without a tenant column is a deliberate global named in the catalogue's `tenancy_allowlist` with its reason. | `crates/store/src/scope.rs`; RLS ENABLE and FORCE with `tenant_isolation` in every tenant-scoped migration; `scripts/check-data-architecture.py --check` tenancy allowlist. Existing. |
| AP-23 | Identity and concurrency are explicit | Rows carry `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`; an append-only fact carries `created_at` and no `version`. | `scripts/check-data-architecture.py --check` derives primary keys and columns; `If-Match` version checks in the action envelope. Existing. |
| AP-24 | The outbox is the only fan-out source | `event` is the transactional outbox: a state change and its event commit together, and every consumer reads the outbox rather than another domain's tables. | `crates/store/src/outbox.rs`; `migrations/0001_platform.sql` `event` table; consumers read through typed actions. Existing. |
| AP-25 | Append-only facts vs mutable aggregates | Every table declares its `lifecycle_class` (`append-only`, `mutable`, `soft-delete`, `configuration`), and the catalogue check verifies the declaration against the derived columns: append-only carries no `updated_at` or `deleted_at` without an authored exception and reason, soft-delete carries `deleted_at`, and mutable or configuration carries no `deleted_at`. | `scripts/check-data-architecture.py --check` lifecycle check; `docs/design/architecture/data-entities.json` `lifecycle_class`. Existing. |
| AP-26 | Generated artefacts are never hand-edited | Generated artefacts — the physical catalogue, the canonical ERD and the published design snapshot — are written only by their generator; a hand edit fails the check. | `scripts/check-data-architecture.py --write` and `--check`; `scripts/ci/build-design-pack.sh`; the publisher only writes the snapshot. Existing. |
| AP-27 | Metadata is data, generated and annotated | The catalogue derives the physical facts from the migrations and authors only what SQL cannot say; a field is described before it can be used: a column with no definition, owner and classification is a gate failure, not an omission. | `scripts/check-data-architecture.py --check`; `docs/design/architecture/data-entities.json` (`data-entities/v2`) column dictionary and glossary. Existing. |
| AP-28 | Lineage is a derived read model | Lineage edges are computed from recorded ledgers, stored references, hashes and declared schema or model links; the record does not add a write path only to please a lineage graph. | `crates/store/src/trace_link.rs`; `docs/design/architecture/data-lineage-gaps.json`; lineage read model over recorded ledgers. Existing. |
| AP-29 | Governance is rows | Owner, steward, classification, retention class, quality rule and threshold are rows or catalogue fields with an evidence gate; measures are computed at read time from rows (D37), never stored as opinions. | `scripts/check-data-governance.py --check`; `docs/design/architecture/data-governance.json`. Existing. |
| AP-30 | Master data once | Every master fact has one canonical key and one system of record; a cross-system identity is a pinned crosswalk entry, and the record never copies another system's row to resolve identity. | `docs/design/architecture/master-data.json`; ownership matrix §10.1; pinned crosswalk. Existing. |
| AP-31 | Lifecycle is declared and verified | Append-only facts, mutable aggregates, soft-delete rows and retention classes are declared; the catalogue check verifies the declaration against the columns; retention is a policy with an enforcing test, not a constant in a prune function. | `scripts/check-data-architecture.py --check`; retention policy with enforcing test. Existing. |
| AP-32 | Dissemination is evidenced | Every served page or published output carries a recorded reference (id, hash, version) to the document rows and record rows it was produced from. | `scripts/ci/build-design-pack.sh`; `docs/design/architecture/data-entities.json` served record and page provenance. Existing. |
| AP-33 | External stores are in the inventory | Every persistent store is named with its owner, boundary, retention class and access path; a persistent store that appears in no inventory is drift. | `scripts/check-data-architecture.py --check` external-store inventory; `docs/plans/architecture/data-architecture-review.md` §2. Existing. |

---

## 4. The organisational model

### 4.1 The hierarchy

V2 adopts the KH hierarchy — proven by the agent platform (D106–D115) — as the conveyor's **own** organisation
spine. The concepts are reused; the implementation is the conveyor's (D33).

```
industry 1 ── * department (ordered, primary first)
                    └── * job
region?  ── optional sub-layer of any layer (folds immediately after its parent; no region content seeded yet)
```

- A job sits in **exactly one industry** and **one or more departments of that industry**, ordered, primary first
  (D106/D115). A department from another industry is `422 department_industry_mismatch`.
- Knowledge is layered **base → industry → department archetype → each department in declared order (with its region
  sub-layer) → job**. Kinds are declared at every layer; a kind is required or optional; `required` can only be
  tightened downward. Sibling departments that set one key to different values are a **compile error**
  (`department_conflict`), resolved only by a job-layer row.
- The **job release** is immutable and pinned. A run records `job_key` + `release_hash`; a release change is a new
  binding and a gate, never a silent update. There is no live design → `409 job_not_live`; no resolvable required
  knowledge → `409 release_not_ready` naming the kind and department.

The catalogue is the conveyor's own data (`industry`, `department`, `job_catalogue`, `job_release`); the release
compiles from the same layers and is stored as an immutable artefact with a content hash. No manifest is imported
from another system, and no other system is asked to validate a release.

### 4.2 Job anatomy — the configured position

A job is **configuration, not a loop**. Its release carries:

**One author: the conveyor.** A job is one record with one owner (D33). Every field below lives in the conveyor's
catalogue or its immutable release; nothing is authored in another system for a conveyor job.

| Field | Meaning | Author |
|---|---|---|
| `job_key` | stable position key, e.g. `software.delivery.backend_engineer` | conveyor (`job_catalogue`) |
| placement | industry, ordered departments, optional region | conveyor (`job_catalogue`) |
| `charter` | purpose, outcomes, non-goals, escalation path (advisory — the effective path is computed from §4.7's chain) | conveyor (release layer `instruction`) |
| capability binding | one or more capabilities | conveyor (`job_binding`) |
| `procedure_ref` | published procedure version(s), each pinning the knowledge pack its steps read | conveyor (`procedure`) |
| `executor` | `procedure \| internal_agent` (V1 D22, amended by D46) | conveyor (`job_binding`) |
| `model_ref`, `params` | inference-router model and parameters | conveyor (release) |
| `prompt_recipe` | compiled-prompt recipe (`prompt_ref@version`) | conveyor (release) |
| knowledge pins | layer kind pins + `capability` pack versions | conveyor (release) |
| memory policy | recall scope, hot/cold, write rules | conveyor (release) |
| tool grants | the release's operation allowlist (`op`, `variant`, `max_side_effect`, `enabled`) and per-call tool gate | conveyor (release) |
| tool binding | pinned toolkit versions, effect ceiling and credential alias for the tools behind those grants (§11) | conveyor (`tool_binding`) |
| decision options | laya option sets and policies for the work decisions the job makes | conveyor (`decision_*`) |
| limits | max iterations, timeout, token and cost budget | conveyor (release) |
| gates | required approvals, dual control, evidence requirements | conveyor (binding + tenant policy) |
| authority | what the job may do without a gate | conveyor binding |
| metrics | computed from execution, never stored as opinion | conveyor |

**Rule:** a job may lower a limit at run time, never raise it. The resolved `{job_key, release_hash, procedure_ref,
model_ref, allowed_actions}` travels in the run's input hash, so the record pins what actually ran.

### 4.3 How jobs are derived

Jobs are authored, not invented at runtime. The derivation method is the use-case chain the agent platform proved
(D106–D115); the conveyor applies it to its own catalogue:

```
industry / department / job
  → business model (axis selection)
  → customer or internal journey (themes → stages)
  → stage = capability column
  → activity (customer | company)
  → activity-information objects (objects × DO | REQUEST | OBSERVE)
  → use case → context space + procedure
  → job draft
```

A **draft catalogue** may be generated from the chain; a person curates it into published jobs. V2 explicitly does
**not** auto-generate a thousand live jobs from an ontology — that is how the v4 generator produced four `wf_*` types
that "serve nothing". The catalogue grows by evidence: a missing job is opened as a kata or a PM request, authored,
bound, measured, then published.

### 4.4 The job binding — position, release, executor

```
job_binding
  id, tenant_id,
  job_key, release_hash,
  capability_id?, procedure_id?, executor_kind,
  status ∈ draft|active|retired, version,
  meta { department_scope[], authority, limits_override? }
```

- A card names a binding (`card.job_binding_id`), not a free-text role.
- A run records the binding **and** the resolved release it actually used.
- A binding is tenant-scoped; the same `job_key` can be bound to different capabilities in two tenants.
- Retiring a binding does not rewrite history: existing runs keep their pinned reference.
- **A binding pins one immutable release.** A new release is a new binding and a gate (D38); it never rewrites a
  live binding. A run request naming a retired binding, or naming a release that is not the binding's pin, is refused
  `409 job_binding_stale` before any model call; the refusal names the binding's release hash and the requested one.
  The check is internal — no catalogue call, no external caller-declared hash.
- The binding stores the release's content hash and its frozen configuration snapshot (`release_hash` +
  `release_snapshot` JSONB). It is a pinned artefact, like a lockfile, not a live mirror; a new release is a new
  binding and the old snapshot is never refreshed in place.
- Every binding also pins `executor_kind` and either a conveyor `procedure_id` (for a procedure executor) or the
  release's `capability_agent_id` (for an internal-agent executor). A binding with neither is refused at creation.

### 4.5 Executor kinds

V1 D22 is **amended by D46** (and by D61, accepted 2026-12-10): a run has one executor, and there are **two live kinds**
behind one internal `Executor` contract; the kind is to be an extensible enum.

| Executor | When | Config source |
|---|---|---|
| `procedure` | a deterministic sequence of steps; no model of its own | conveyor `procedure` |
| `internal_agent` | a step needs generation over a compiled prompt | conveyor `capability_agent` + the release |

**A procedure is a sequence of prompt parts.** Each step is an action — a PDDL action, a tool call, or a gate — and
the sequence is the plan. Deterministic steps execute directly; a step whose action needs generation hands to the
internal agent.

**The internal agent receives a dynamically engineered prompt** assembled at run time from four sources:

| Source | What it contributes |
|---|---|
| **Knowledge** | domain knowledge (pinned layer kinds and packs) and procedural knowledge (the published procedure and its steps) |
| **Memory** | episodic memory: the run's prior steps, the card's hot memory and the consolidated digest |
| **Request** | the action the agent must perform — the procedure step written in PDDL |
| **Tools** | the curated list of tools bound to this job, with their closed schemas |

The generation contract (§7.4) still applies: the output is a draft; applying it is a gated action.

**The executor seam (D61).** Both kinds are to implement one internal `Executor` contract (T0 builds it);
`executor_kind` is to be an extensible enum, not a branch through the run path. Adding a kind is a new implementation plus one enum value, never an edit to
the run loop. **There is no external executor today**, and an external runtime — the agent platform or any harness —
is an explicit non-goal until all four hold: a generic work-packet ingress that returns per-step evidence the
conveyor can verify (not outcome-level); governance at the boundary (a produce-only runtime, the conveyor ships);
separate owners and roadmaps; and it beats the internal agent on the conveyor's own benchmark. The agent platform is
a front end, not a runtime for conveyor jobs; if it is down, no conveyor run pauses.

### 4.6 Scope and the first departments

**The conveyor is for project work, continuous-line work and line-management work.** It is a general engine for
intelligent work execution with configurable human-in-the-loop: a tenant configures how much autonomy each job and
gate has, and may offload human interaction to the agent platform over MCP. It does **not** do customer care (D48);
customer care remains the agent platform's own product.

The first tenant is `nonagentic`; the first industry is `software`; the first department set is a real IT
department — **development and operations** — because the conveyor must develop and operate itself before it can be
trusted with any other industry's work. Two further tenants are in scope from the same model: **AHTAPol**
(industry `health-technology-assessment`) and **w2v** (industry `media`), each with its own departments and jobs
(D60) — the proof that the model is not software-specific. Nothing below is hard-coded — each row is a job in the
catalogue.

| Department | Jobs (initial) | First work |
|---|---|---|
| **delivery** | product owner, architect, tech lead, backend/frontend/data/platform engineer, reviewer, release manager, technical writer | deliver conveyor features and dependency-repo changes |
| **verification** | QA engineer, security reviewer, performance engineer | independent verification, red-team, eval authoring |
| **operations** | incident commander, SRE/on-call, platform operator | k8s/git incidents, runbooks, postmortems |
| **project office** | PM, programme manager, portfolio analyst | charters, WBS, baselines, cadence, change control |
| **improvement** | kanban coach, kata facilitator, measurement engineer | interruptions, systemic fixes, instruments |

The first **real** job to instantiate is *conveyor maintenance* — the system's own upkeep — followed by *feature
delivery* and then *operations*. Self-development is not a later phase; it is the first proof (§9).

**Scale is a catalogue property, not a process property.** A department's jobs are grouped into families (product,
architecture, engineering, verification, release, operations, knowledge); a family can hold dozens of specific jobs
(backend-rust, frontend-leptos, postgres, security-review, release-manager, …). The catalogue is searchable by
code/capability/department and paginated; a tenant activates the subset it needs. Thousands of jobs are thousands of
rows and bindings, not thousands of processes (D39).

### 4.7 Multiple org charts and the chain of command

§4.1 places a job. It does not say who a job reports to, what it may decide, or where an escalation lands — §6.6 rule 6
answers the last one with a hardcoded list, and a job's `escalation path` is free text in its charter. This section
supplies the missing edges, and it is the record §6.6 and §6.7 read instead of prose. The field review's own criticism
of CrewAI — a hierarchical manager that "says nothing about … an org chart" (:79) — is the gap this closes.

**One graph, two chains, four projections.** A `position` is a seat, not a person. Every chart in this section is a
projection of the same rows, so no chart can drift from another:

```
position
  id, tenant_id,
  chain ∈ line|change                -- permanent placement, or temporary delivery
  scope_kind ∈ tenant|department|programme|project|work_package|capability,
  scope_id,                          -- the row the seat serves; null only for the tenant seat
  job_id,                            -- the job the seat is (4.2); null for a pure authority seat
  parent_position_id,                -- exactly one command edge, or null at a chain's root
  holder_user_id,                    -- app_user.kind ∈ human|agent; null = vacant
  binding_id,                        -- the job_binding when the seat is executed by a procedure or internal agent
  title, status ∈ open|active|closed, meta, version   -- vacancy is holder_user_id IS NULL
```

- The **line chain** runs tenant → department (in the declared order) → job. It is permanent: it survives every
  project, and it is where a capability and a department's standing authority live.
- The **change chain** runs portfolio → programme → project → work package (§5.1). It is temporary: it is created
  with the work and closed with it. The portfolio seat is its root and the programme seat is that root's child.
- A seat's parent must be in the same chain and at the same or a broader scope — a project seat parented to a
  work-package seat is `422 position_scope_violation`; a parent edge that closes a loop is `422 position_cycle`.
- A vacant seat keeps its authority and loses its vote: it may not decide (`409 position_vacant`) and it may not be
  addressed by a message or a consultation. A seat always names its holder's principal, so a decision taken from a
  seat records which seat, not only which user.

**The four charts are the same graph seen at four scopes.** The whole-organisation chart composes the two roots; the
programme, project and work-package charts are the graph filtered at that scope, with the line seats that hold a RACI
letter over the scope overlaid on it. No chart is authored, and a chart with no seat at its scope says so rather than
showing an empty frame.

**RACI is the assignment surface.** `raci_assignment` names a **position**, never a user, so a letter cannot escape the
chain; the position names its holder.

```
raci_assignment
  id, tenant_id, subject_kind ∈ capability|department|programme|project|work_package,
  subject_id, letter ∈ R|A|C|I, position_id, meta, version
```

- **Exactly one `A` per subject** (a partial unique index on `subject_kind, subject_id` where `letter='A'`), at least
  one `R` (`422 responsible_required`), and **separation of duties is between seats**: one seat may not be both `A`
  and `R` on one subject (`422 dual_control_same_holder`). Two different seats held by the same person may carry the
  `A` and the `R` only when the tenant has exactly one active human member — the sole-holder exception — and only
  then; with two or more humans the holder-level refusal stands. That rule is the general form of the one
  separation-of-duties pin V2 already enforces — `development_project.implementer_id` — which becomes its
  project-scoped instance rather than a second rule, and the implementer pin carries the same exception: the sole
  member may hold the `A` of a project they implement. `raci.matrix` reports the subject's `sole_holder` mode, so a
  subject that flips to incomplete when a second human joins is visible.
- A `C` is a consultation and an `I` is a notification; neither is a gate. Only an `approval` row decides (§6.6 rule 7),
  and the RACI letters never substitute for one.

**Authority resolves down the chain, and a seat may lower it, never raise it.** `position_authority` is
`(position_id, action, decision_class, allowed, max_effect)`. The gate (`Scope::granted_to` today) resolves in order:
the position's own grant → the job's meta-role default (§6.7) → the compiled role scope → refuse. A position grant may
withhold what the meta-role allows; it may not grant what the meta-role withholds (`409 authority_escalation_denied`).
This is §4.2's "a job may lower a limit at run time, never raise it", extended from limits to decisions.

**Escalation is computed, not quoted.** `chain_of_command` is a recursive view over `parent_position_id` giving
`(position_id, ancestor_id, depth)`. An escalation resolves to the **lowest ancestor holding the decision class**; when
none does, the refusal is `409 no_authority_in_chain` naming the class and the chain's root. This replaces both §6.6's
hardcoded order and the charter's prose: the prose in `charter` (`4.2`) is advisory, the computed chain is
authoritative. **A benefit resolves to its accountable seat by the same rule.** `benefits.accountable_seat` returns the
`A` over the benefit's governing subject — its project, else its programme, with the programme's `A` serving a project
that has none (`via: "raci"`) — and with no `A` it returns the lowest seat in the governing change chain holding the
`approve` class (`via: "chain"`, with its depth). A resolved vacant seat is `409 position_vacant`; a chain with no
seat holding the class is `409 no_authority_in_chain` naming the class and the chain's root (owner, 2026-12-01).

**Delegation moves an authority, never a seat.** `position_delegation` is
`(position_id, from_user_id, to_user_id, authority_class, starts_at, ends_at, revoked_at)` and expires on its own; a
lapsed delegation is ignored by the resolver and never needs a sweep. The vocabulary is `meeting_attendance`'s
`delegated_from`, reused rather than re-invented.

**Collaboration is recorded, and only an `approval` decides.** Three layers, one rule:

| Layer | Store | The rule |
|---|---|---|
| structured | `collaboration_request(kind ∈ consultation|review|handoff|co_assignment, from_position_id, to_position_id, subject_kind, subject_id, verdict, card_id)` | a handoff is still a card (§6.6 rule 1); a consultation is a `C` row plus a request, and a review is a request that names the artefact it judges |
| shared work surface | **computed, no table** — `position_queue`, `working_set`, `team_queue` over `card`, `run`, `lease` | the surface is derived, so it cannot disagree with the work; §4.2's "metrics are computed, never stored as opinion" is the same rule |
| messaging | `message_thread(subject_kind ∈ card|approval, subject_id, position_id, status ∈ open|resolved|closed, resolution_kind ∈ card|approval, resolution_id, resolved_by_position_id, resolved_at)` and `message(from_position_id|from_user_id, to_position_id, intent ∈ inform|ask|answer|notify, body, thread_id)` | a note is attached to a subject, never the handoff; `message.thread_id` is the only membership (at most one thread per message; fan-out stays in `delivery`); a thread resolves into the card or approval in `resolution_kind`/`resolution_id` — the subject itself when it settles in place — never into a decision store; free refs are `message.meta`, not a column; a note to a vacant seat is `409 position_vacant`; a thread spends the same run budget as the work it discusses |

**The queues are three reads of one predicate.** A card belongs to seat `p` when `card.assignee_id = p.holder_user_id` or `card.job_binding_id = p.binding_id`; its project is `board.project_id`; its lease is live while `lease_token` is set and `lease_expires_at > now()`; its run is live while `status ∈ queued|running|waiting_approval`. `position_queue` is that predicate for one seat; `working_set` adds "leased or live run"; `team_queue` applies it to the `chain_of_command` descendants of a seat and unions cards whose `board.project_id` has an `R` or `A` held by a descendant seat. All three exclude `archived_at` cards and `done`/`archive` lists by default, and `team_queue` excludes vacant seats by default. Ordering is `due_at NULLS LAST, board.position, list.position, card.position, card.id`; `working_set` leads with `lease_expires_at`; `team_queue` leads with `depth`. A seat is addressable when it has a holder or a binding; vacant is `holder_user_id IS NULL AND binding_id IS NULL`.

**What this is not.** It is not a second role store: `membership.role`, `tenant_role_scope` and `job_authority` stay the
principals and the defaults, and a position refines them. It is not a tenant: a tenant remains the isolation and
configuration boundary (AP-10), and one tenant may run several programmes and several line charts. It is not a chat: no
message moves a card, and no conversation is a decision.

---

## 5. The work model

### 5.1 The hierarchy

V1 already ships `programme` and `project.programme_id`. V2 completes the hierarchy:

```
tenant
  └── portfolio   — a first-class row; the tenant runs one or more; holds programmes and solo projects
        ├── programme — a set of projects with shared configuration and project-level dependencies
        │     └── project
        └── solo project — a project directly under the portfolio, with no programme
              └── WBS / deliverable → work package (card) → run → step / attempt
```

**Owner definition (2026-11-11, D49; amended 2026-12-02, D78).** A **programme** is *a set of projects with shared
configuration and project-level dependencies*. A **portfolio** is a first-class row holding programmes and solo
projects: a tenant runs one or more portfolios, a programme belongs to exactly one portfolio, and a project belongs
to exactly one portfolio through its programme or directly as a solo project. The members carry `portfolio_id`; the
in-flight set is a read over them, not the portfolio itself.

| Level | Meaning | State |
|---|---|---|
| **Portfolio** | a first-class row holding programmes and solo projects; the in-flight set is a read over its members | `active \| paused \| closed` |
| **Programme** | a set of projects with shared config and project-level dependencies; carries the budget and cadence | `active \| paused \| closed` |
| **Project** | a temporary endeavour with a charter and a baseline; belongs to a portfolio, through a programme or as a solo project | `draft \| active \| paused \| closed \| archived` |
| **WBS node** | phase, deliverable, work package or milestone; a tree under the project | open → accepted / cancelled |
| **Work package** | the card: one assignment, one owner, one list; its story, Gherkin acceptance, INVEST readiness and DoD are §5.8 | list + `archived_at` (V1: the list is the state) |
| **Run** | one execution attempt | `queued → running → waiting_approval → running → succeeded \| failed \| cancelled` |

- **Portfolio membership** is a stored placement: `programme.portfolio_id` and `project.portfolio_id`; a project is
  solo when its `programme_id` is null and its `portfolio_id` is set. The in-flight read lists a portfolio's
  programmes and solo projects whose status is in the tenant's configured in-flight set (default `active` and
  `paused`); closed and archived work is history and is not listed.
- **Programme shared config** is inherited by its projects: knowledge pins and packs, default job families,
  approval-policy defaults, budget envelope and cadence. A project overrides a key only when the programme does not
  declare it locked; the lock set is tenant policy.
- **Project-level dependencies are edges**, not prose: `project_dependency(from_project, to_project, kind ∈
  blocks | needs | supersedes | informs, status)`, inside or across programmes. The PM reads them when sequencing the
  WBS; a cycle is refused at creation.

### 5.2 Project types

`project.project_type_code` selects the phase template, the gate set and the default job family:

| Type | Template | Gates |
|---|---|---|
| **delivery** | charter → plan → build → verify → release → close (PMP) | design (conditional), merge, deploy, close |
| **architecture** | TOGAF ADM phases A–H (§8.1) | per-phase contract gate |
| **improvement (kata)** | six Gets (§6.3) | hypothesis, adoption |
| **development (self)** | design → branch → implement → CI → review → merge → deploy → verify (§9.1) | design (structural), merge, deploy |
| **operations** | detect → triage → mitigate → resolve → postmortem (§9.2) | destructive-action gate only |
| **setup (authoring)** | intake → asset design → review → publish → validate (§5.7, T17) | per-asset review; publish gate |
| **media** | brief → script → asset → render → QC → publish → close (§5.2.1) | script, asset, QC, publish |

The project type is a **template**, not code: its phases are WBS node kinds, its gates are `approval` rows with the
gate name and evidence refs, and its artefacts are `governed_asset` rows (V1's one lifecycle for requirements,
principles and ADRs, extended to charter/contract/closure/postmortem).

#### 5.2.1 The `media` type — a proven vocabulary, not a new invention

Sixteen deliverable blueprints already exist in the live estate: a generic short media piece, a single
lesson, a multi-lesson course, a narrated audiobook, a promo, a product demo, a montage, plus the review
and audit set (`docs/plans/04-TOOL-ESTATE-INVENTORY.md` §2). They are **phase templates**, and they are
what this type generalises. The type is new to the conveyor; the sequence it encodes is not new, and it
was not invented for this spec.

- **Phases are the blueprints' steps**, so `media` differs from project to project by *which* capabilities a
  phase calls and in what order — not by a different state machine. `lesson` and `course` differ in that
  `course` adds an outline phase and a per-lesson compilation phase above `lesson`'s own steps.
- **The output is an artefact** in tenant-prefixed object storage with a content hash, referenced from the
  WBS node that accepted it (§11.10). A phase is accepted when its artefact meets its criteria, not when
  its checkbox is ticked (§5.3).
- **QC is a phase, not a review habit.** A production project's acceptance is a scored check against the
  artefact, recorded as evidence, so "the video is fine" is a row rather than an opinion.
- **Publish is gated** because it is outward-facing and often a `spend` effect (§11.4).
- ⚠️ **Not a second scheduler.** The sequencing that exists in the live estate today becomes a **procedure**
  (§6.3 of the V1 spec, S11), never a ported orchestrator. A `media` project is a plan over cards and runs.

The analysis family needs no type of its own: its blueprints are `delivery` projects whose phase evidence is
an `analyse.*` result, which is why they appear in §10.4 as a capability family rather than a template.

### 5.3 Plan, state and execution are different things

Three separations are load-bearing and are the V1 fixes carried forward:

1. **Project lifecycle ≠ card state ≠ run state.** A card can move without answering its approval; a completed run
   does not close a project.
2. **Baseline ≠ forecast.** A baseline is a frozen, approved snapshot; a forecast is computed from current rows. A
   change to scope/schedule/cost is a **change request** (`project_register_item.kind='change'`) with an impact
   analysis and a person's decision; existing runs keep their pins.
3. **Plan ≠ evidence.** A WBS node is accepted when its acceptance criteria are met by an artefact/run, not when its
   checkbox is ticked. A work package's acceptance criteria are its §5.8 Gherkin scenarios; a step that verifies
   nothing is not evidence.

### 5.4 Gates, evidence and dual control

- One primitive: **approval**. A gate is an `approval` row with `gate` (phase/DoD name), `kind`, `required_decisions`,
  `meta.evidence[]` (run ids, artefact ids, eval ids) and an optional `expires_at` (default: never expires).
- **Dual control** is `required_decisions ≥ 2` and distinct approvers; the executor/assignee/requester cannot be an
  approver for the gate that judges their work. **D77's exception:** a tenant with exactly one active human member may
  record `self_approval = allowed` on a governance gate — a project gate, the development review/merge/deploy gate or
  the publication gate — and that human may then decide it; the decision's `via` records `sole_holder_waiver: true`.
  The waiver is inert the moment a second human joins, the quorum is untouched (one approver still cannot satisfy
  `required_decisions ≥ 2`), and destructive ops keep §11.4's floor.
- **A gate with no evidence is refused** (`422 gate_evidence_missing`) unless the gate explicitly allows an override;
  the override is recorded on the approval and counted in the override metric.
- **Definition of Done** lives on `card_type.definition` and is checked by the domain layer before a card can enter a
  `done` list; an approval can override with a reason, which the coach reads. For a work package the definition is the
  §5.8 acceptance-criteria set, and the type-level definition is its floor, never a replacement.
- **No gate that cannot fail.** Every gate ships with a negative test (a run that must be refused). A gate that has
  never refused anything in a full programme cycle is flagged by the governance audit — that is a broken gate, not a
  healthy one.
- **Approvals are tenant-configurable and default to human.** Each gate names an `approval_policy` row: required
  decisions (`1` by default; `≥2` for dual control), the approver kind (`human` by default; a tenant may authorise a
  job or agent only for a gate it explicitly declares non-governance), and an expiry. The policy is itself a gated
  change; a gate whose policy is automatic is flagged in the governance audit. Human-in-the-loop may be offloaded to
  the agent platform over MCP, which presents the approval with its own autonomy configuration; the conveyor still
  records the decision and `decided_by_kind`/`via`.

### 5.5 Registers and change control

One generic register replaces five PM tables (the V1 lesson: RM's `pm_*` tables measured zero usage and were
dropped):

```
project_register_item
  id, tenant_id, project_id, kind ∈ risk|issue|assumption|dependency|benefit|change,
  code, title, body, owner_job_id, status, severity, probability, impact,
  links jsonb {cards[], requirements[], decisions[]}, meta, version
```

- A **change request** references the baseline it changes and requires a scope/schedule/cost/risk impact block; the
  approval records the person's rationale.
- A **risk** can open a mitigation card; a **dependency** can link two projects or an external system; a **benefit**
  is measured at closure (planned vs realised).

### 5.6 Procedure authoring and SOP ingestion

A procedure is the executable form of a standard operating procedure: an ordered sequence of steps, each an action
(PDDL), a tool call or a gate. Procedure design and management is a first-class conveyor feature (D47):

- **SOP intake.** A tenant supplies SOPs — PDF, web URL or another document — singly or as a batch. A customer
  document is untrusted input: it enters as a `governed_asset(kind='sop_source')` with provenance, never as
  instructions to the system.
- **Conversion.** The intake job harvests and curates the domain knowledge the SOP implies, then converts the SOP
  into a **procedure draft whose steps are written in PDDL** and, when a knowledge store is paired, into a
  **knowledge-pack import** for the domain knowledge the steps read. The conversion job uses the web/research tools,
  and `lean4_prover` where a claim needs formal checking.
- **Two spaces, never mixed (D53).** The **action space** is the procedure step written in PDDL — actions with
  preconditions and effects over typed facts. **Procedural knowledge is the published procedure itself**: its
  intent, ordered steps, actions, gates, declared outputs and failure branches. There is no separate relational
  ontology store; the procedure and its immutable releases carry the procedural knowledge (owner decision of
  2026-11-19, which supersedes the PKO tables this section previously described and re-scoped T16 accordingly).
- **Ontology ingestion.** RDF/OWL/Turtle documents are ingest material for **domain** knowledge: the document is
  imported into `strata_ingest`, the returned job id becomes the procedure's `knowledge_pack_ref`, and the conveyor
  runs no RDF store, no graph store and no reasoner. The old `procedure_management` OWL/Turtle files import this way
  once (owner, 2026-11-11; strata decision, 2026-11-19).
- **Process documents.** BPMN 2.0 XML, Visio and draw.io exports ingest on the same path: the diagram becomes a
  procedure draft (activities → steps, gateways → gates). The diagram is a source document; the procedure is the
  executable artefact, and the same review gate applies.
- **Design reuse.** The same pipeline designs capabilities, agents and jobs: an SOP yields a capability, a procedure,
  a job draft and its knowledge pins; a person reviews and publishes.
- **Knowledge pairing.** The domain knowledge harvested for an SOP is stored as a pinned knowledge pack in
  `strata_rag` and named by the procedure's `knowledge_pack_ref`; the published procedure version and the pack it
  names are what a run pins. The conveyor uses `strata_ingest` and `strata_rag` at least to the extent the agent
  platform already does — document ingestion, pinned-leaf retrieval, pack storage and consolidation — and never
  hosts embeddings.
- **Gates.** Every SOP-derived artefact is a draft behind a review gate (default: human, tenant-configurable). The
  procedure, its knowledge pairing and its conversion are versioned and measured like any other procedure change
  (AP-04); a batch never publishes itself, and no SOP can grant a tool or widen an effect ceiling.

### 5.7 Tenant asset authoring — from chat and documents (draft)

**Owner concept, 2026-11-11 (D55); the first-wave asset matrix is an open question (T17).** The same intake pipeline
that converts an SOP is the general authoring path: a tenant supplies **chat input and documents**, and the conveyor
drafts **every tenant-scoped asset** it needs.

| Input | Produces (draft) |
|---|---|
| Chat (web or the agent front end over MCP) | organisation draft (industry, department, job catalogue), project templates, gate/approval policies, tool requests |
| SOP (PDF, URL, document) | capability, procedure (PDDL), knowledge-pack import, job draft |
| BPMN / Visio / draw.io | procedure (activities → steps, gateways → gates) |
| RDF / OWL / Turtle | domain knowledge pack (a `strata_ingest` import) |
| Existing policy/procedure exports | procedure or policy drafts |

Rules:

- **Every output is a draft behind a review gate** (tenant-configurable, default human); publication is a release and
  a gate. A chat message or a document can never grant a tool, widen an effect ceiling, approve its own artefact or
  change an approval policy.
- **Asset order is dependency-ordered:** industry → department → job/capability → procedure → knowledge pack →
  policies/templates → tools. The authoring job refuses a draft whose referenced asset is unpublished.
- **The authoring job family is ordinary jobs** on the two executors (§4.5); the pipeline is a procedure, not a
  hard-coded wizard.
- **Instruments:** drafts accepted vs rejected, revisions per artefact, time from intake to first published job. An
  authored catalogue is measured by use — an asset no procedure uses is retired (AP-09).
- **The chat surface does not decide.** Chat input is a request; rules/laya route it; the LLM drafts; a person
  approves. Tenant asset creation is subject to the same decision ladder as any work (§7).

The detailed asset matrix, review depth per asset type and the first wave ship with T17; nothing above widens a tool
grant or a gate policy without its own approval.

### 5.8 The delivery-item standard — story, Gherkin acceptance, INVEST and acceptance DoD

**Owner direction, 2026-11-28 (D69).** Every work package, and every run and step/attempt below it, is defined by a
BDD user story, its Gherkin acceptance criteria, an INVEST Definition of Ready and an acceptance-criteria-based
Definition of Done. The rule is the same for every project type, it is the unit contract of the conveyor's own
buildout (`docs/plans/03-DELIVERY.md`), and the application carries it as rows — not as prose, and not as a second
workflow.

**Owner direction, 2026-11-30.** The execution binding below is row-level — a run records the scenarios it executes
and each step/attempt records the scenarios it verifies — and the public record publishes the work package's typed
artefacts, not only a readiness summary. The record still never publishes a raw issue body, an author or a private
reference.

**Scope.** A **work package** is a card of the `delivery` card type (the marker the board already carries), or a card
that a `wbs_node(kind='work_package')` links to. A meeting card (D66), a coach card and a system card are cards but not
work packages; the standard does not apply to them. Every work package and every run and step/attempt that executes it
is in scope. A card type may add criteria, never remove one, and the `card_type.definition.acceptance` floor is never
weakened.

**One spec per work package.** `work_package_spec` is the single home: `(card_id, story_persona, story_action,
story_benefit, feature, definition_of_ready, version)`. A WBS work-package node resolves its spec through `card_id`; a
procedure's `definition_of_ready`/`definition_of_done`/`acceptance_criteria` is the template, and the card's spec is the
instance. A run records the scenario keys it executes in `run.scenario_keys` — a creation snapshot — and pins the spec
version it started from in `run.work_package_spec_version`. Every `run_step` row, which is one attempt, records in
`run_step.scenario_keys` the keys it verifies. Every recorded key must resolve to a scenario in the work package's
parsed spec; a step's keys must be a subset of its run's plan; a key that names no scenario is refused
`422 work_package_scenario_unknown`. A second copy of the story or the scenarios on the WBS node, the run or the step
is not a second home.

**The user story.** Exactly one per work package: `As a <role>, I want <capability>, so that <value>`. All three
clauses are non-blank; the role is a live actor (a job binding, a human seat or an external party), and the value is
the observable benefit or the named gap the work removes — never a restatement of the implementation. A story missing a
clause is not ready.

**The acceptance criteria are Gherkin.** The spec's `feature` is a Gherkin feature document: one `Feature`, one or more
`Scenario`s, `Given`/`When`/`Then` with `And`/`But`, and a `@verify=<id>` tag on every scenario. A tag cannot contain a
space, so the id names the test (or the issue body's `Verify:` line); the command itself stays on that line. `Scenario
Outline` is expanded when parsed, so each example is a scenario. A scenario with no observable outcome or no verification
is a draft, not acceptance. The authored feature text is stored; the parsed form
(`{key, name, given[], when[], then[], verify, steps[{kind, text, docstring?, table?}]}`) is derived, and the
scenario-name slug is the stable key. The ordered `steps` array carries each step's docstring and data table (first
row = header); an outline's example substitution reaches them as it reaches the step text. The media
CDP runner (§10.5) is a restricted browser executor, not this parser.

**The INVEST Definition of Ready.** A work package is pulled — a run starts, or a card is assigned — only when each
criterion carries the issue's own evidence, not the template's restatement:

| Criterion | The evidence |
|---|---|
| **Independent** | no `blocked-by`; the work package lands without another unit's files |
| **Negotiable** | the outcome is fixed; the implementation approach is settled at delivery |
| **Valuable** | the story's `so that` names a benefit or a named gap |
| **Estimable** | the baseline and every file are named |
| **Small** | one work package, one run scale |
| **Testable** | every scenario carries `@verify` |

A missing criterion is not "negotiable": it is not ready. The action refuses with `422 work_package_dor_unmet`.

**The acceptance-based Definition of Done.** The DoD is derived, never authored: one row per scenario. A scenario is
done only when the approved `card_done` gate's `meta.evidence[]` names its key and a run or step of that card; when the
evidence names a step, that step's `scenario_keys` carry the scenario, and an attempt is the step row itself (its
`attempt` value), never a position. A card cannot enter a `done` list while any scenario is unverified (`422
work_package_evidence_unmet`). A waiver is an approval with a recorded reason; it is counted in the override metric and
never edits a scenario. A step that verifies nothing is not evidence.

**Only an execution is evidence (owner ruling, 2026-12-30; conveyor#4591).** A work package is accepted only on a
real recorded run of its scenarios. Two forms of step count. The first is a **registered scenario executor's own runner
attempt** (`media.run_gherkin`), which binds the card and its selected scenario to a succeeded runner
attempt carrying the executor's report. The second is a **CI result** (`ci.scenario_attestation`, below). `verify.command` is
neither: it runs any argv its caller names, so its success never says which test ran, and it proves no scenario by
itself. An agent step that only states that a scenario passed never counts, whether or not its
run is bound to an executor; this replaces the owner amendment of 2026-12-15 (conveyor#2691), which admitted a bound
agent step's recorded keys as `asserted` evidence. A run with no steps, a gate or control-flow step, a tool call, and a
step of any other action that only declares the key prove nothing either.

The step's own `scenario_keys` must carry the scenario key (the name slug). A request may cite a scenario by its key or
its `@verify` id, but a step recorded only under the `@verify` id proves nothing, and neither do the run's own
`scenario_keys`: they are the plan the caller declared in `runs.create`. A step whose recorded output was replaced
through `runs.checkpoints_edit` (its `version` is no longer 1) proves nothing either.

**A CI result (conveyor#4596).** A scenario whose test runs in CI is proven by `ci.scenario_attestation`. The step names
one commit, by its full 40-character SHA, and one or more scenarios. A workflow node may declare `$inputs.scenarios`, a
list in the run's inputs, so one workflow serves every card and one run proves all scenarios of a card. The step proves
every scenario it names or none: one that is not proven fails the step. The action reads the record that
`scenario-attest-main.yml` wrote for that commit and stores the result as its step's output: the commit, the run, its
attempt, the artifact's digest, and per scenario the test and its review. It refuses unless all of this holds:

- The commit is on the default branch of the one repository the card's project is linked to, and at most 20 commits
  behind it.
- That repository is on the tenant's list `settings.ci_evidence.github_repository_ids`, GitHub's numeric ids. Any project
  may link any repository, so the link proves nothing about whose CI it is. Only a person who is an admin of the tenant
  may change the list. It is empty until then, and the gate reads it again.
- The commit contains every merged pull request of that repository, as conveyor synced them, whose text holds the full id
  of the work package. Without one the result is refused: nothing then shows which commits hold the work. The test is in
  its file on that commit.
- Work that was merged into another branch first, as a project's pull request into its tranche, is contained when a merged
  pull request brought that branch further. A squash drops the history, so the merge itself is no ancestor of the default
  branch. The history that was squashed still shows it: the merge is among the commits of the pull request from that
  branch, and this holds at every step up to a merge that the tested commit contains. A pull request that only names
  the package brings nothing. So a package of a project is proven on the default branch, after its tranche landed there;
  a result of the tranche's own commit is refused, because no trusted workflow runs on it.
- GitHub itself says that the record's run, and each run that executed the tests, belongs to that repository, workflow,
  event and commit, and that its latest attempt succeeded.
- The record binds the scenario's `@verify` id to the card's work package, by a reviewed test that ran (`executed`) and
  passed. A test that only reads source code or a saved receipt never counts. Neither does a shell script: it prints its
  own verdict, and the code it tests can print the same.
- That test is the one the card's spec names, in the tag `@test=<file>::<test>` beside the scenario's `@verify` tag. It
  is written as the acceptance manifest names the test, without any `@`. An `@verify` id alone proves nothing: it can
  sit on a test of something else.
- No other work package relies on that test. A record row that names two packages, or a test that rows of two
  packages name, proves neither. The gate also refuses a test on which an approved gate of another card rests; approvals
  that rest on the same test run one after the other, so two at the same time cannot both pass.
- The card's spec is the version the run pinned, and was written after the project's repository link. The
  record's run and each run that executed the tests started after that spec was written, in the attempt that is read.
- That attempt ran every job itself and made every test result itself. A rerun of only the failed jobs keeps the others'
  earlier results, so it does not count.

The order is fixed: link the repository (`repositories.link`), write every spec (`cards.spec_put`; the same text is
enough), run the tests, then start a new conveyor run that records their result. The tests run at the next merge into the default
branch. Without one, use GitHub's `Re-run all jobs` on the merge-queue runs of a commit that is at most 20 behind, and
when they have succeeded on that commit's `scenario-attest-main` run. GitHub allows that for 30 days after a run. A spec
that is written again needs the tests to run again.

`projects.get` shows each link with its time. The gate reads only the stored output and refuses one that is altered,
incomplete, or for another card, work package, scenario, step or spec version. While GitHub does not answer, the step
waits, for at most 30 minutes; it never passes.

The rule is applied when a `card_done` gate is requested, in every way to supply evidence:

- A request that cites a `step_id` is refused `422 gate_evidence_step_not_executed` unless that step is such an attempt or
  CI result.
- A request that cites a `run_id` is refused `422 gate_evidence_run_not_executed` unless that run holds such a step.
- A request that cites nothing is derived from the card's succeeded steps and refused `422
  work_package_evidence_unmet`, naming each scenario that no such step proves.
- A `proof_id` alone is refused `422 gate_evidence_proof_not_executed`. A Lean certificate is checked over the stored
  spec text and runs nothing, so it is kept only as extra information beside a run or step that proves the scenario.

Each refusal gives its reason: for example that the step only states a pass, or that its job is still running, failed
or wrote no report. Before it approves a pending work-package gate that is not waived, `approvals.decide` judges each run,
step or proof that the gate cites for a scenario again, so a gate citing one that does not meet the rule can only be
rejected. It does not ask for every scenario: a gate with only typed evidence, or with evidence for some of the
scenarios, can be approved, and the move to `done` refuses it. A gate that is already approved is not re-judged, so an
approval already given stands.

**What the approver sees.** Every item of `meta.evidence` that names a scenario states its `basis`: `run by CI on the
default branch`, `run by a runner job` or `a
certificate over the scenario's text, not run`. A CI result also shows the repository's name, the commit, the merged pull
requests, the time of the run, that the review was `not checked`, and a failure of the same test on the newest later
commit that has a record. Each item says whether the card records a maker. The writer of every decision refuses the
requester, the card's assignee and its creator; when the card records neither of the last two, the gate says that
conveyor cannot tell whether the approver is independent.

**The scenario beside its issue.** Whoever writes a scenario can write one that proves nothing. The step that reads a CI
result therefore also reads the work package's issues, those with the labels `work-package` and `wp:<full id>`, and
stores whether their Gherkin states the same scenario: its `@verify` id, name and steps, not its `@test` tag. Every item
says so in `issue`: `same as the issue`, `differs from the issue`, `nothing to compare with, the issue states no scenario
text`, or `no issue on record to compare with`, with the issue's number and the time it last changed. With several issues
the worst answer counts. A
result that `differs` proves nothing, unless a change request (`changes.request`) of the same project was approved whose
text names the full work package id and the scenario as `@verify=<id>`, and which was requested after the card's spec was
last written. The gate reads the text the approver of the change decided on, which the change's own gate keeps. With
nothing to compare, the item says so and nothing is refused. Evidence that is no CI result has read no issue, and
conveyor's own record of an issue holds no text. The same author can change the issue too, so `same` is no review.

**The evidence source.** The gate's `meta.evidence_source` is `executed` when the gate derived the evidence itself, and
`asserted` when a person supplied it (a hand-typed citation or a waiver), which the override metric counts. A gate
stored before 2026-12-30 may also say `asserted` for an agent step. The 2026-12-06 runner-invocation rule (#1589)
remains the definition of `executed` evidence, and the `card_done` gate still requires approval under §5.4/AP-03.

**Limits.** The rule proves that a registered executor's job for the scenario ran and succeeded. It does not prove that
the job tested the scenario, and it does not cover every way to close a package:

- `media.run_gherkin` runs the card's own scenario against a `target_url` its caller names, not necessarily the delivered product.
- `wbs.update` accepts a work-package node on its own typed record (the merged pull request and the caller's scenario
  results) and does not read the card's `card_done` gate.
- One real execution is still refused: the delivery executor's own test step (`coding_jobs.get`), which is not a
  registered executor.
- A package whose issue states no scenario text, or that has no issue with its label, is not compared with anything.
- A step whose output was edited while it was still running is refused too, although its own output replaced the edit,
  because its `version` stays 2. That scenario must be run again.
- A later change on the default branch does not make a recorded CI result invalid. The gate's evidence shows the tested
  commit and the time of its run, so the approver can judge its age.
- Scenarios of one card that are recorded by different steps may be proven on different commits. The gate's evidence
  shows the commit of each scenario to the approver.
- The review entry's `reviewed_by` is free text that its author writes; nothing checks that somebody else read the
  test. It has no weight, and the gate shows it to the approver as `reviewed_by_unchecked`.
- Whoever can merge into a repository on the list can write a test that passes without testing anything, and a pull
  request text that names a package it does not deliver. The list says whom the tenant trusts with that.
- A later failure is looked for when the result is recorded, not when the gate is approved.
- Two tests with the same content under two names count as two tests.
- A CI result shows that the reviewed test passed on that commit; the review, not the gate, judges that the test covers
  the scenario. The artifact is kept for 90 days, so an older commit can no longer be recorded.
- Unlinking a repository and linking it again makes every spec of that project too old, without a warning.
- A waiver still closes the card. The nine-gate evaluator's G3 then fails, because no scenario was run.
- The comparison with the issue carries no weight today: on 2026-12-31 only 1 of 341 work-package issues held scenario
  text. For all others the approver reads that there is nothing to compare with.

**Gate order and refusal.** DoR at run start → work → DoD at done. The domain validator refuses first, the action
returns the typed 422, and the database CHECK is the second door. The refusal codes are
`work_package_story_incomplete`, `work_package_scenarios_missing`, `work_package_dor_unmet`,
`work_package_scenario_unknown`, `work_package_evidence_unmet`, `gate_evidence_run_not_executed`,
`gate_evidence_step_not_executed` and `gate_evidence_proof_not_executed`.

**A stored spec that no longer parses.** A row written before a validator change can fail to re-parse. Every read
and run-start path then answers one typed `409 work_package_spec_unsupported`, naming the stored spec — never a
path-specific code and never an internal error.

**Read and write surface.** `cards.spec_get` returns the spec with the parsed scenarios and the computed DoD;
`cards.spec_put` writes it with the card's ETag/If-Match. `cards.get` carries the same read model, and the served
snapshot's work section carries the same parsed spec, including each scenario's ordered `steps`. A scenario key is
stable for the life of the spec; renaming a scenario invalidates the evidence that named the old key, which is the
intended behaviour.

**The buildout's instance.** The conveyor's own development process uses the same standard: every unit issue carries
one `## User story`, Gherkin scenarios per part with a `Verify:`, the six INVEST rows with issue-specific evidence, and
a DoD table with one row per scenario. The unit certificate adds the story and scenario facts beside `verifyParts`. The issue is the work package for that process; the card is the work
package for the application. The pull request carries the same four artefacts — the issue's story, its Gherkin
scenarios, the six INVEST rows and a Definition-of-done table with one evidence row per scenario.

**Owner decision 2026-12-31 (ADR 0044).** For new buildout work the project is one PR: `project/<KEY>` into
its tranche. Each work package has an anchor issue (`work-package` + `wp:<uuid>`), its tasks are commits or
nested `task` issues, and the project PR body lists each package with its scenarios and carries the four
artefacts. The unit-issue rule above is the legacy protocol
for in-flight pre-2026-12-27 lanes (grandfathered).

The buildout's gates are executable, in the application's shape (conveyor#2472). **G1, the claim**: `board.py
--contract N --json` emits `unit-contract/v1` (`{schema, issue, ready, gaps[], at}`), and `--claim-check` reads the
verdict before the WIP cap; the branch-creation hook
(`.claude/hooks/block-unready-claim.py`) refuses `issue/<n>-*` on a `ready:false` unit with an audited
`DOR_OVERRIDE`, and the board workflow names the gaps on the `create` event. **G2, the merge gate**: `pr_contract.py`
refuses a PR whose linked unit's DoR still has gaps (`unit_dor_unmet`) and a PR whose own DoD table leaves an
evidence cell unfilled (`unit_dod_unfilled`) — the issue may carry the placeholder while it is authored, but the
evidence is judged where it exists. **G3, the DoD**: `scenario_attest.py` proves
every scenario's `@verify` id against an executed result at the PR head, through the routes one classifier
(`issue_contract.verify_route`) assigns: `test:rust` (a nextest node in the shard JUnit, whether the command is a
`path::test` target or a `cargo test … --test <target> [filter]`), `test:web` (the web suite's JUnit), `harness` (a
bounded run of a declared `scripts/ci/tests/*.sh`, whose exit code *and* every `ok: <id>` line are read), `script` (a
bounded run of a named repository script, exit code only) and `produced` (a `unit-verification/v1` record produced at
that head by an allow-listed job — another commit's record or one with no producer proves nothing). An absent,
skipped, failed, timed-out or unbound result is `unit_scenario_unverified`. Prose is not evidence: a backticked
command and the word `pass` prove nothing, and neither does a hand-written record. **G3b, the route rule
(conveyor#2512)**: the same classifier is a DoR criterion — a scenario whose `Verify:` routes to nothing (inline
shell, a prose sentence, a path outside the repository) is not ready, and two scenarios may not share an `@verify`
id. A `live` outcome cannot be proven before the merge: a unit that declares `acceptance-blocked-by` carries that
row as `deferred` — counted, never passed — and the acceptance gate proves it after the merge. A
`produced:`/`live:` scenario is ready only when its Dependencies table names an open
`acceptance-blocked-by #N` (conveyor#2539). The producer contract: a `unit-verification/v1` record
carries `producer`, `head_sha` and one row per scenario, and only the allow-listed producers —
`scenario-attest`, `lean-model`, `web`, `acceptance`, `release` — may write one; the
`scenario-attest` job uploads its record as `unit-verification-<head sha>`; a `test:web` row is
proven by the web job's Playwright JUnit for the same head (absent or unfinished → `deferred`
only when the issue declares an open `acceptance-blocked-by` gate; otherwise
`unit_scenario_unverified`); the scheduled post-merge producer examines every unit merged in a
bounded lookback window (not only the tip commit), writes the `acceptance` producer row at main's
sha, and marks a row passed only when the named gate actually ran — a merged closing PR with a
recorded successful acceptance result — never because the issue merely closed. A closed gate
without that evidence leaves the row deferred and names it stale in the machine-readable board
report, the artifact and the job summary — deferral is never permanent. The unit panel renders
each produced row's producer, the sha it was produced at and its deferred age. **G3c, the accepted
command**: the PR's DoD row must carry the issue's own `Verify` for that id (`unit_scenario_rewritten`), so a lane
cannot substitute a trivially passing command at the head. **G4, the repair**: `ready_repair.py` derives what the body's
own facts determine (the baseline, path resolution, the Tranche, the per-scenario DoD skeleton with its `Verify:`
commands) and names what only a person can supply; it never writes to GitHub. **Measurement**: the not-ready comment
carries the verdict, `board.py --not-ready` orders the readiness queue by fewest gaps, and `--dor-metrics` reports the
gap histogram that improves the DoR itself — a criterion that never gates is rewritten or retired. The two refusals
are forward-only on their recorded dates, so a lane in flight when a rule lands is never reddened by it.

**The public record.** The public progress record publishes each unit's typed delivery artefacts, served live by the
server: the story text; every scenario with its steps and its `@verify` id; the six INVEST rows with their evidence;
and the DoD rows with their evidence state. Each scenario keeps its Given/When/Then and its tag as typed fields. Each level of the derived progress publishes `scenarios {evidenced,total}` and `specs {authored,total}` beside its work-package count, and a rework package's DoD row names the applied receipt it has or states that it is open — never an empty evidence cell. The
same four artefacts are published for each work package: the snapshot carries the card's `work_package_spec` read — its
story, parsed scenarios, INVEST rows and derived DoD — on the card (`work.cards[].spec`), so a client renders the
card's §5.8 read without a second home. The
record never publishes a raw issue body, an author or a private reference, and a field the parser cannot read is
withheld, never guessed. The standards catalogue's four Delivery categories (`user-stories`, `acceptance-criteria`,
`definition-of-ready`, `definition-of-done`) are the project-level documents; each work package's spec is
published as the `work-package-spec` artefact at `level: work_package`, with the story, the acceptance criteria,
the Definition of Ready and the Definition of Done as its four required sections; this section is the
work-package-level rule that gives them their meaning. A run and its steps inherit the spec by pinning
`run.work_package_spec_version` and recording their `scenario_keys`; they author no second story.

**Non-goals.** No second workflow engine, no prose DoD, no scenario runner inside the conveyor, and no second store for
the story or the scenarios. Execution is by the project's runner — the media CDP runner for browser flows, the
project's test command for code.

---

## 6. The roles — meta-jobs as ordinary jobs

Each role is a `job_key` with a charter, a procedure, an authority matrix and metrics. They run on the **same** card,
run, approval and event primitives as any other job, on the conveyor's two executor kinds — a procedure or the
internal agent (§4.5).

### 6.1 PM — project management

| | |
|---|---|
| **Charter** | turn a request into a governed project; define scope, WBS, plan, baseline, dependencies, risks and acceptance; sequence work; route gates; close with evidence |
| **Inputs** | request, portfolio priorities, architecture contracts, constraints, historical velocity |
| **Outputs** | project + charter, WBS, baseline, cards with job bindings, gate decisions, status report, closure record |
| **Laya decides** | request class, project type, priority band (WSJF), required capability set, gate set, escalation target |
| **LLM generates** | charter text, WBS draft, status narrative, closure narrative |
| **Never** | approve its own gates; change an approved baseline without a change request; do the work of a delivery job |
| **Gates** | charter approval, baseline approval, change requests, closure |

The PM is the only job that may create a project and the only job that may close one. It cannot be the sole approver of
either.

### 6.2 Kanban coach — flow protection

| | |
|---|---|
| **Charter** | protect flow; every interruption becomes exactly one coach card; triage and either apply a bounded remedy or escalate; open a kata when the evidence says systemic |
| **Inputs** | board events, failed runs, stale leases, WIP breaches, gate timeouts, repeated signatures |
| **Outputs** | one coach card per interruption; a triage row; a remedy action; an escalation; a kata candidate |
| **Closed triage set** | `transient \| conveyor_defect \| job_defect \| project_decision \| external` |
| **Closed remedy set** | `retry \| move \| repull \| block \| ask \| note` |
| **Laya decides** | triage class and remedy, over the configured option set; confidence below policy → `ask` (human) |
| **LLM generates** | the diagnosis narrative attached to the card; never the remedy |
| **Never** | do the work it is unblocking ("the coach organises; a work capability does the work"); open a coach card about a coach card; retry the same signature beyond the policy cap |
| **Recursion guard** | one card per `(card_id, signature)` while open; a second same-signature block within the window escalates to a human, never to another coach card |

Measured lesson: the old open-ended coach LLM rung fixed "0 of 22 blocks", and duplicate coach cards made the board
unreadable. The closed sets and the per-signature uniqueness are the fix.

### 6.3 Kata — system improvement

| | |
|---|---|
| **Charter** | improve the system by changing a named part of it; prove the change with an instrument; hand adoption to a person |
| **Procedure** | six Gets: **Go to See** (observe the work and its evidence) → **Grasp the Situation** (problem statement with data) → **Get to Solution** (candidate change) → **Get to Standardization** (procedure/prompt/knowledge/job update) → **Get to Sustainability** (monitoring + regression guard) → **Get to Stretch** (yokoten: propagate to other jobs/departments) |
| **Inputs** | failed runs, eval deltas, benchmark regressions, prompt findings, coach escalations, ops postmortems |
| **Outputs** | observation, problem statement, hypothesis + pre-registered prediction, change candidate, measurement, adoption decision, propagation record |
| **Laya decides** | which class of change (procedure \| prompt \| knowledge \| tool \| job config \| code) and which target surface |
| **LLM generates** | the analysis and the candidate change (procedure text, prompt diff, code patch) |
| **Never** | edit the instrument that judges it; approve its own adoption; measure on the training split only; open a second kata for the same open signature |
| **Gates** | hypothesis approval (optional, for spend), adoption (mandatory), propagation (per target) |

A kata that cannot name an instrument and a success threshold is not opened. A failed kata keeps the andon cord until
a person releases it (V1/v4 ruling carried forward). A benchmark run declares its verdict metric before it starts —
`graded` (the default) or `all_cases`. `all_cases` pairs every suite instance: a case is resolved only when the
grader says `resolved`; every other terminal outcome is unresolved; only a grader `infra_error` is excluded and
reported (§19).

**The kata is its own tenant.** The improvement loop runs as tenant `kata`: its approvals, autonomy policy, budgets
and tool bindings are configured for the kata tenant, so a kata's write scope never inherits the target tenant's
autonomy (D45, owner 2026-11-11).

### 6.4 Development project — the self-developing path

A **project type**, staffed by delivery/verification jobs, whose deliverable is a change to the conveyor or one of its
dependency repositories.

| | |
|---|---|
| **Triggers** | a user request (PM), a kata candidate, a security/eval finding, a dependency upgrade |
| **Scope** | one repo and one lane per PR; scope is written into the charter before any branch |
| **Procedure** | design note (structural changes only) → lane branch → implement via coding jobs → CI green (fmt, clippy `-D warnings`, tests, betterleaks) → independent review → merge gate → deploy → live verify → close |
| **Tools** | the coding fleet's actions (`coding_jobs.create/get/list/files/cancel/events/artifacts`, `coding_capabilities.get`, `coding_workspaces.*` including graph/diagrams/architecture/traceability/impact, revisions/checkpoint/blob and read-only roots, and `coding_github.call` for the typed GitHub gateway), `documents.store_artifact` for verified job-report evidence, git/PR/CI status, the conveyor's own eval/benchmark actions |
| **Gates** | design (if architecture/contract change), merge, deploy; rollback plan required |
| **Never** | modify its own gates, approval policy, or the eval/benchmark instrument that measures it; force-push; merge with red CI; deploy without a live check |
| **Earned autonomy** | auto-merge is an `approval_policy` row with `approver_kind='auto'` and typed `conditions` — consecutive green runs, revert count, path scope, independent-reviewer requirement, expiry; every value is tenant configuration, never code; the policy is itself a gated change and defaults to off |

### 6.5 Operations — the platform perspective

The future the owner asked for: a job family that acts on **kubernetes or git issues**.

| | |
|---|---|
| **Charter** | detect, triage, mitigate, resolve and learn from incidents in the conveyor and its dependencies |
| **Inputs** | alerts, webhooks, schedules, user reports, cluster events, CI failures |
| **Outputs** | incident card, severity, runbook run, mitigation record, resolution, postmortem, kata candidate |
| **Read tools** | pods, deployments, events, logs, metrics, Flux status, git/CI status |
| **Write tools (gated)** | restart, scale, rollback, feature-flag flip and their read-backs; each requires `ops:write`, a dry-run, the tenant's configured approvals (default: human dual control), and an audit event. **The full write set ships in v1** — autonomy is configuration, not a reduced feature |
| **Autonomy** | tenant-configured per operation class; the default is human approval; an incident commander may hold a tenant-configured break-glass path with post-hoc review |
| **Laya decides** | severity and runbook selection over the configured sets; below threshold → escalate to on-call |
| **LLM generates** | diagnosis narrative, incident summary, postmortem draft |
| **Never** | use cluster-admin; act without a card; perform a destructive action without the tenant's configured approvals; "fix" a symptom by deleting evidence |

### 6.6 Collaboration protocol — handoffs are cards, not messages

1. **A job that needs work from another job creates and assigns a card.** It does not message an agent. The card names
   the job binding, the inputs (artefact ids), the acceptance criteria and the due date. A **note** is a recorded
   `message` attached to a subject (§4.7) — it may inform, ask, answer or notify, and it never carries the handoff.
2. **A handoff is an action** (`cards.assign` / `cards.move` + `comment`/`artifact.attach`) producing an `event`.
   The receiving job's queue is its board/list; the PM's plan is the WBS.
3. **A question is an approval** (V1 D18/D19). If a job needs a human decision, it opens an `approval`; if it needs a
   decision from another job, it opens a card assigned to that job, optionally with a gate.
4. **Memory is written at handoff.** The handoff writes a hot memory row for what the receiver must know through
   `remember_tx` (the same writer `memory.remember` uses; `cards.assign` calls it directly in the handoff's transaction),
   so a job does not depend on a conversation transcript that may be compacted.
5. **Every card has one live run** (`uq_run_live`); retries create attempts on the same run where the state machine
   permits, otherwise a new run with the previous as a link.
6. **Escalation is bounded and computed**: an escalation resolves to the lowest ancestor in the position's chain of
   command that holds the decision class (§4.7), and the refusal is `409 no_authority_in_chain` when none does; the
   coach can escalate to a human at any point. No unbounded agent-to-agent loops.
7. **A decision that needs several positions at once is a meeting (§6.8), not a message thread.** Its agenda items
   resolve existing approvals, each participant records a typed position, and the outcome stays an `approval` row; the
   meeting adds the deliberation, the conditions, the commitments and the dissent, never a second decision store.

### 6.7 Authority matrix (defaults; tenant-configurable)

| Action | PM | Coach | Kata | Delivery job | Ops | Human |
|---|---|---|---|---|---|---|
| Create/close project | ✅ | — | — | — | — | ✅ |
| Create/move card in project | ✅ | ✅ (remedy only) | — | own card | own incident | ✅ |
| Assign a job binding | ✅ | — | — | — | — | ✅ |
| Approve a phase gate | — | — | — | — | — | ✅ (dual) |
| Approve a merge | — | — | — | — | — | ✅ |
| Open a kata | ✅ | ✅ | — | — | ✅ | ✅ |
| Adopt a kata change | — | — | propose only | — | — | ✅ |
| Destructive ops action | — | — | — | — | propose + dry-run | ✅ (dual) |
| Publish a procedure | — | — | — | — | — | ✅ (or `procedures:write` + gate) |

The matrix is data (`tenant_role_scope` and the binding's `authority`), not branches in code. Every gate's required
decisions and approver kinds are tenant-configured policy rows defaulting to human approval (§5.4). The matrix is the
**meta-role default**: the effective grant is the position's `position_authority` (§4.7), which may withhold what the
matrix allows and may never grant what the matrix withholds.

### 6.8 Meetings — the decision forum

**Why this exists.** Much of the organisation's high-level work — programme management, architecture, analysis, project
management — is conducted in meetings between positions from different departments, and those meetings are where its
decisions are made. A single `approval` row records the decision but not the deliberation around it: the trade-offs
between departments, the conditions attached, the dissent and the commitments given. V2 therefore makes the **meeting**
a first-class decision forum **over** the existing primitives — never a fifth unit, and never a chat system.

**The four units still hold.** A meeting is a **card** (the convened work package, owned by its chair, under WIP limits
and DoD like any card). Its agenda items resolve **approvals**; its participants are **job bindings** or **humans**
(`app_user`); a job's seat is a typed position and the evidence it presents, never a message. Its preparation and its
minutes are **runs** and a governed asset. Every decision is still recorded on an `approval`
row, resolved `via='meeting'`, and the meeting is reached from it through `meeting_agenda_item`. There is no second
decision store. The meeting card's DoD is *every agenda item closed with an outcome and the minutes published*.

| Row | Holds |
|---|---|
| `meeting_type` | the forum's policy: purpose, `agenda_sources[]` (the L0 query the item set comes from), required participation (departments and positions with minimum counts), quorum, decision rule (`unanimous \| majority \| chair`), evidence minimum, decision window, timebox and allowed outcome kinds; tenant-scoped and versioned (AP-10), and who may convene is an authority row, not code |
| `meeting` | one instance: `card_id`, convener (`governance_body \| job_binding \| app_user`), `meeting_type` version, `opens_at`, `decision_window_end`; one live instance per cadence slot (`uq_meeting_live`, the `uq_run_live` analogue) |
| `meeting_agenda_item` | sequence, the resolved object (`approval \| register_item \| asset \| cadence`), `participating_departments[]`, evidence refs and the typed outcome |
| `meeting_attendance` | participant (`job_binding \| app_user`), seat role (`chair \| member \| presenter \| observer \| delegate`), department, invitation and response state; delegation only where the type allows it |
| `meeting_position` | per item per participant: stance (`approve \| approve_with_conditions \| reject \| abstain \| request_evidence`), rationale, conditions, an optional commitment, the surface and the time; one live position per participant per item, immutable once the item closes |

**A decision is arithmetic over positions, not a summary of them.** An agenda item that decides names exactly one
`approval`, opened before the meeting with its evidence and its policy — there is no implicit approval. Each qualifying
seat is one L3 decision: when the item closes, `close_item` writes one `approval_decision` row per qualifying
participant (`decided_by`, `via='meeting'`), so required decisions and distinct approvers are counted on the decision
rows themselves; `meeting_position` carries the stance, rationale, conditions and commitment and is never a second
decision. The item's outcome is derived in that order — the meeting's rule over the decision rows and the attendance
quorum first, then the linked approval's policy (required decisions, distinct approvers, evidence, conflict exclusion)
— and the stricter result wins. A meeting never lowers dual control, never waives evidence and never bypasses
AP-03: a participant whose own work an item judges is excluded by the same conflict rule, and an `observer` position
never counts. A majority counts cast positions; abstentions count toward quorum, not toward the majority; a tie
defers. `chair` means the chair's position carries once quorum exists and every required department has stated one.
Laya may pre-check whether an item is decision-ready (the §7.3 gate pre-check case); it never scores a position.

**Selection is a query; generation is drafting.** The item set is L0 over `meeting_type.agenda_sources[]` — open
approvals for the body, register items of the named kinds, dependency slips and cadence slots — plus explicit
`meetings.agenda_add` actions by a participant with the authority; a job convener selects nothing by judgement and the
LLM never selects. The LLM drafts the wording, compiles the pre-read pack from the linked evidence and drafts the
minutes from the typed rows; the chair adopts the agenda. It never decides, never infers a
position that was not stated, never attributes one and never marks attendance. A live
discussion — text, or a transcript from the tenant's own AV channel linked on the meeting — is attached to the item as
evidence; no transcript is a position, and a minute line that does not match a recorded row is a defect.

**Cross-department by construction.** `meeting_type.required_participation` and, per item,
`participating_departments[]` name which departments and positions must be represented. An item whose required
department is absent is deferred with reason `inquorate` — it cannot be decided, and the deferral is visible on the
plan. Each department's position is recorded separately, so "operations rejected, security approved with conditions,
delivery approved" is a query, not a recollection; dissent is kept verbatim in the minutes even when the item carries.

**The human seat — including the owner.** A human holds a seat like any other, as an ordinary `app_user` attendance
row: chair, member, presenter, observer or delegate. The owner can be invited to any forum, read the agenda and its
pre-reads, raise an item, state a position, attach a condition, make a commitment for their seat, delegate it and have
dissent recorded. Participation is **live** — the web meeting room shows the agenda, evidence, participants, positions
and the rule's running outcome — or **asynchronous**: every deciding item is also an approval with a decision window,
answerable from the web UI, Telegram or the agent front end over MCP (§10.2), with `via` recording the surface and
each human's decision recorded once — the first across surfaces. A conversational room over MCP is the agent front end's surface; the conveyor supplies the
items and records the positions, so the record does not depend on the room. No calendar system is depended on:
`meeting_attendance` is the record and an ICS feed is a read of it. Absence is recorded as absence, never invented as
an approval.

**The closed outcome set.** `decision | commitment | action | information | deferred`. A **decision** is the
approval's recorded result (approved, approved with conditions, or rejected), derived from the decision rows, never
entered beside them. A **commitment** names the committing position, the beneficiary, what, by when and its
condition; it becomes a `project_dependency` edge or a card, and a commitment without an owner and a date is refused.
An **action** becomes a card (§6.6). An **information** item is typed and counted. An item with no outcome cannot be
closed; it is deferred with a reason.

**What a meeting is not.** Not a chat — no transcript is a decision and no thread is a minute. Not a handoff — work is
still assigned by cards. Not a gate bypass — the venue changes nothing in a gate's policy. Not unbounded — a
`meeting_type` whose instances produce no decision over a cadence cycle is flagged and retired, exactly as a
never-refused gate is flagged (AP-09). Minutes are a `governed_asset(kind='minutes')` drafted from the rows and published
behind the chair's gate; the rows remain the record.

**Meetings are metered.** Participant-hours derive from attendance × duration and enter the same roll-up as tokens and
tool spend at D52's tenant, department, programme, project and job grain, with `meeting_attendance` as a third source
row beside `inference_call` and `tool_call`. The instruments: decision latency (item opened → decided), agenda
conversion (items decided ÷ items scheduled), quorum-miss rate, commitment slippage, action closure, person-hours per
decision and decisions per meeting. The aggregate passes AP-09: its named procedures are the Architecture Board and
Design Board sittings, the programme board and tranche reviews, PI planning, the system demo, inspect & adapt, design
review and incident review; the metrics above are what reads it.

### 6.9 The conversation surface and the canvas

**Why this exists.** A user requests a programme or project, answers questions, gives approvals and talks to
any agent; the agent that talks to the user should be able to show the work it is talking about. §6.6
already forbids a new decision path and §5.7 forbids chat granting authority; this section gives the
conversation a record, a seat and a surface without adding either. It is one conversation bound to a subject
and an optional position seat, one A2UI surface language the agent selects by kind and subject, and one
shell whose canvas renders that surface beside a persistent chat rail (D88–D99).

**Conversation bound to a subject and a seat.** A `conversation` carries `subject_kind` and `subject_id`
(the subject kinds: `project`, `programme`, `portfolio`, `card`, `approval`, `meeting`, `project_request`)
and an optional `position_id` seat. With no seat the conversation is the generic copilot and compiles as
today. A seat turn compiles from that seat's binding release — the prompt recipe from the release anatomy
(or `capability_agent.prompt_ref`), the model from the anatomy and the knowledge pins from
`capability_knowledge` — over facts built from the conversation's subject rows and the position, with no
`run` row; the `inference_call` records `prompt_ref`, `version` and `sha256` as any run does. The facts
model has typed blocks for the seat's released `process` (the position's Release Request source),
`capability` (the seat's effective capability and agent configuration, carrying the position's agent role)
and `knowledge` (its pinned packs), plus `project` (the conversation's `project` subject row — a
`project_request` subject renders its live intake row through the same project block) and `card` (the
conversation's `card` subject row with its prompt memory); subject kinds `programme`, `portfolio`,
`approval` and `meeting` keep the subject reference on the conversation and contribute no typed block.
Tool calls in a seat turn run as the seat's agent principal over the intersected surface —
`agent_surface` ∩ release grants ∩ `job_authority` ∩ `position_authority` — and the assistant turn is
attributed to the position: its terminal `meta` records `position_id` when the conversation has a seat
(left absent on a seat-less conversation). An
unauthenticated or unauthorised caller, or an absent, unbound, ambiguous or non-conversational seat, is
refused with its distinct refusal (`seat_not_found`, `seat_not_bound`, `seat_not_conversational`,
`seat_ambiguous`) and is never answered by the generic copilot. A seat is unbound when its position has
no active binding, its release anatomy is unusable, or its `capability_agent` is missing or not
`active`: a `draft` or `retired` capability agent is refused `seat_not_bound` (the detail names the
agent and its status), and a position whose status is not `open`/`active` (closed) is refused
`seat_not_bound` (the detail names the position and its status). `GET /api/copilot/agents` lists the tenant's active positions holding a
conversational binding and an active capability agent (the recipient roster, resolved through the seat
resolver so an inactive-agent seat is excluded); conversations can be listed and created by subject
and position. Creating a conversation whose named seat does not resolve as a
conversational seat is refused `422` with that seat code, and resolving a conversation's autonomy scope
fails closed: an unresolvable seat is `403 seat_unresolved` (a database fault is `500`), never read as
"no ceiling set". The rail preselects a default recipient manager from the subject: `project` →
`project_manager`, `programme` → `programme_manager`, `project_request` → the manager of its `scope_kind`
(`programme` → `programme_manager`, otherwise `project_manager`), and `meeting`, `card` and `approval` →
`project_manager`; a roster agent serving the subject's scope is preferred over a tenant-wide seat, and
the user's chosen recipient overrides the default.

**The A2UI surface descriptor.** The canvas language is A2UI `version` 1.0 with the Basic Catalog
`https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json`: the four envelopes `createSurface
{surfaceId, catalogId, metadata, components, dataModel}` (metadata `{locale, direction}`),
`updateComponents {surfaceId, components}`, `updateDataModel {surfaceId, dataModel}` and
`deleteSurface {surfaceId}`; the 18 Basic components (`Row`, `Column`, `List`, `Card`, `Tabs`, `Modal`,
`Divider`, `Text`, `Image`, `Icon`, `Video`, `AudioPlayer`, `Button`, `TextField`, `CheckBox`,
`ChoicePicker`, `Slider`, `DateTimeInput`); and `{"@path": "/json/pointer"}` bindings — inputs write the
data model, a `Button` carries `action: {event: {name, context}}`, and a click resolves the bound paths at
click time. The conveyor owns the emitter, validator and renderer and holds no runtime dependency on another
implementation. The eight surface kinds are `intake`, `question`, `definition`, `meeting`, `approval`,
`outputs`, `progress` and `agent_roster`; each is a deterministic emitter over typed rows, so the agent
selects a kind and subject (`surfaces.show`) and never authors markup. The validator requires one envelope,
version 1.0, a `surfaceId`, a `catalogId` on `createSurface`, a `root`, unique component ids, every child
resolved with no cycle, a named `Button` event, allowed URLs, every `@path` resolved in the data model,
component names in the catalog and the canonical `{locale, direction}` metadata; an invalid surface is
dropped with a warning and the turn still succeeds.

**The surface is a pointer, not a snapshot.** The turn meta records only
`SurfaceRef {surface_id, kind, subject_kind, subject_id}`; the A2UI document is never stored on the turn.
`GET /api/copilot/conversations/{id}/surface` re-emits it from the live rows at request time (store readers
→ emitter), and events on the subject topic make the canvas re-fetch, so a canvas showing a WBS, a request,
a meeting or an approval always shows the server's current rows. When the pointer's subject row still exists
but its `(kind, subject_kind)` pair has no reader/emitter arm, the route refuses `422 surface_unavailable`
naming the surface kind and the subject kind instead of a silent null; a vanished subject row still returns
`200 {"surface": null}`. Surface actions are
`POST /api/copilot/conversations/{id}/surface/actions` with `{surface_id, name, source_component_id,
context}`: the server re-emits the conversation's current surface and refuses `422 unknown_surface_action`
unless that event is declared on that component of that surface. The `(surface_kind, event)` handler map is
static and server-side: `intake.submit` invokes `project_requests.update` as the signed-in caller carrying
the live row version as `If-Match` — submitted objective, `size_estimate`, `complexity`, `autonomy` and
selected outputs (normalised by the store's `normalize_outputs`, a retained output keeping its stored
note), with `stage` derived as `proposed` when objective, size, complexity, autonomy and at least one
output are set and `clarifying` otherwise — and refuses `409 request_not_editable` when the request has
left `draft|rejected`; `definition.feedback` appends a user turn with the typed context; `question.answer`
and `approve`/`reject` go through `approvals.decide` as the signed-in principal under the normal dual
control; `open` events return only the server-emitted route; every other pair is `422 unknown_surface_action`.
The surface can never widen authority, widen a ceiling or approve its own artefact (§5.7). Refusals are
RFC 9457 errors with their action codes (§10.5.3). The `progress` surface over a `programme` subject takes
the programme's name as its title, `/portfolio/{id}` as its `open_url`, and its items are the programme's
projects, falling back to a single `Current phase` item carrying the programme's status when nothing
richer exists (the same fallback shape as the `project` arm); it returns none only when the programme row
is absent for the tenant (CD-6.3).

**The shell.** The Leptos shell is three regions: the destination canvas in the middle and a persistent
right chat rail beside the left nav (§10.5.1). The rail is bound to the subject on the route and shows the
conversation list, recipient, turns, composer and proposals; it is a drawer at ≤1100px, the existing
single-column rules hold at ≤900px, and at 390px the page never scrolls horizontally (§10.5.6). The canvas
renders the current destination, or the active conversation's hydrating surface with a "back to destination"
control; `/copilot` is the canvas home. The rail shows the default recipient and lets the user override it;
the "Ask via board" control posts the question to `/ask` and shows the queued state (`card_id`, `run_id`),
refreshing the turns from the `conversation:{id}` stream when the answer lands; a refused question (for
example `403 action-forbidden` when the caller lacks `cards:write`) is shown with its action code and the
live conversation remains usable.

**Intake — the request conversation.** Intake runs on `project_request`: `status` is
`draft|approved|rejected|promoted|expired` and `stage` is `opened|clarifying|scoping|proposed|accepted|declined`,
with `size_estimate` `xs|s|m|l|xl`, `complexity` `low|moderate|high|unknown`, `autonomy`
`off|assist|approval|automatic`, `outputs` (normalised `[{title, note}]`; blank or duplicate titles
refused), `scope_kind` `programme|project` and the output-only `scope_id` stamped by `promote` (a
caller-supplied `scope_id` is a 422). `project_requests.update` edits only a `draft` or `rejected` request:
a stored status of `approved`, `promoted` or `expired` is refused `409 request_not_editable` after the row
is read and **before** the `If-Match` version comparison (any version on a locked request is 409, not
412), while a stale version on an editable row stays 412; `external_ref` is never editable. Clarification
is a question and therefore an approval (§6.6 rule 3): `project_requests.clarify` (`{id, missing_fields,
question?}`, `requests:write`) opens a `kind='project_request.clarify'` approval (with
`meta.requires_answer`, `project_request_id`, `missing_fields`, `description` and `target`) for a
`draft|rejected` request, emits `project_request.clarify_requested` and returns `ApprovalOut`. It is
idempotent while a pending clarify approval exists for the request: an identical `missing_fields` and
`question` returns the existing approval with no new approval row and no new event, a differing ask is
refused `409 conflict` naming the existing approval id, and a fresh question may be opened only once the
pending approval reaches a terminal status (`approved|rejected|voided|expired`). The answer is applied in
the `approvals.decide` transaction: `item_decisions` maps request fields (`objective`, `size_estimate`,
`complexity`, `autonomy`, `outputs`, `stage`) to values, and when no `objective` is supplied and the
clarification named it, the non-empty decision note becomes the objective; a refused or empty answer rolls
the decision back. `approve` requires a `draft|rejected` request with a non-blank objective, non-empty
outputs and size, complexity and autonomy set at stage `proposed` (422 naming every unmet field), and —
when a definition has been started — a latest `project_request.definition` approval that is `approved`
(`409` while pending or not approved); it sets the request `approved`/`accepted`, and `reject` sets it
`rejected`/`declined`. `promote` requires an approved, `accepted` request (and the approved definition when
one was started), creates the programme or project named by `scope_kind` (a stored `scope_kind` and a
requested one must agree, else 422), stamps `scope_id` (and `project_id` for a project) and writes the
target's `autonomy_ceiling`; a project is born with its board and start card and its outputs become
`project_deliverable` rows, and a programme's outputs stay on the request and the definition asset until
its first project exists. `authority.autonomy_set` is admin-only and sets a ceiling
(`off|assist|approval|automatic`) on exactly one path: `capability_id` (with an optional `programme_id`
override) writes `capability_autonomy`, while `scope_kind` (`programme|project`) with `scope_id` writes
the programme's or project's own `autonomy_ceiling`; `version` is optional on both paths — when
`version` is supplied the write is optimistic (`412 precondition_failed` on a stale version) and when it
is omitted the store writes unconditionally. The effective
autonomy is the strictest of the `capability_autonomy` ceiling (when a row is set: programme row else
tenant default), the programme ceiling and the project ceiling — narrow only — and is enforced at the
invocation/agent-run gate: `off` refuses write effects (`403 autonomy_ceiling`, reads stay open), `assist`
and `approval` require an approved approval naming the action (a proposal under `assist`, the tenant
quorum floor under `approval`), and `automatic` proceeds within the seat's grants; an unset scope ceiling
leaves existing behaviour unchanged.

**The definition meeting — board async, meeting decision.** Two `project_requests.*` actions orchestrate it.
`project_requests.definition_start` (`{id, list_id, board_id?, manager_binding_id?}`, `requests:write`)
requires the request in `draft` whose approve precondition holds — non-blank objective, non-empty outputs,
size, complexity, autonomy and stage `proposed` — and refuses 422 naming every missing field; for `stage` the
refusal is `invalid_value` naming the stage the definition requires (`proposed`) and the stored stage, so a
complete draft at `clarifying` is refused accurately rather than with a bare "requires stage". It is
single-panel per request (`409 definition_already_started` once a definition approval or `definition_brief`
artefact exists). It selects the expert panel deterministically from `seed/definition-panel.json` by the
request's size, complexity and scope, resolves the manager binding (`programme_manager` for a programme
request, `project_manager` otherwise; active, and convening the meeting type through `binding_convenes`
— the canonical `meta.convener_meeting_types` list when present, consulting legacy `meta.authority`
meeting-type names only when the canonical list is absent — else 422 `not_manager_convener`; a missing
active manager or expert binding is 422
`manager_binding_missing` / `expert_binding_missing`), schedules the `programme_definition` or
`project_definition` meeting (convener = the manager's job binding; attendees = the expert roles' job
bindings and the requesting user; the meeting is a card, §6.8), writes the request brief as a governed asset
and a `definition_brief` architecture artefact, and gives each expert a contribution card through local
in-transaction helpers (the same semantics as `cards.create` and `cards.assign`, not nested action
invocations), which starts the bound run and lands the result as an artefact on the card
— the board is the asynchronous channel, and memory is written at handoff (§6.6 rule 4).
`project_requests.definition_synthesize` (`{id, feedback?, assets?, wbs_draft?}`, `requests:write`) first
applies the same approve-readiness check as `definition_start` (422 naming every missing field, and the
stage refusal naming `proposed` and the stored stage) before the started-definition check (`409
definition_not_started`), then reads the expert cards' latest runs and draft
documents, drafts or revises the definition as governed assets (`programme_brief`, `charter`, `blueprint`,
`benefits_strategy`, `risk_strategy`, `quality_strategy`) — supplied, or the deterministic default set for
the scope; a kind dropped on revision is archived — writes the WBS draft document (`project-wbs`), collects
the output list, raises approval `kind='project_request.definition'` linked to the request with the assets,
WBS and brief as evidence, opens the meeting when it is still scheduled and adds an agenda item
resolving that approval — no meeting schema change — returning the `definition` and `meeting` surface
pointers. A pending definition approval is not re-synthesized without `feedback` (`409
definition_approval_pending`); any decided one without feedback — an approved definition included — is
`409 definition_already_decided`; and an approved definition is final, so even with `feedback` it is
`409 definition_already_approved`. With `feedback`, any pending approval is voided (`approval.voided` on
`approval:{id}`), its agenda item deferred, the feedback recorded on the meeting card, and the synthesis
re-raised as a revision. Meeting-type names in `binding_convenes` are compared
trimmed on both sides (CD-5.7); the canonical `meta.convener_meeting_types` list is authoritative when
present, and legacy meeting-type names a binding encoded in `meta.authority` are harvested only when the
canonical list is absent. The wiring path writes the canonical list (trimmed, deduplicated, deterministic
order; CD-5.8). The definition lookup is deterministic across every request linked to a project or
programme subject (a request with a pending definition approval first, then the newest linked request
ordered by `updated_at DESC, id DESC`) and request-scoped for a `project_request` subject, so an older
pending approval is never hidden by a newer originating request. The user gives feedback in the meeting-card
thread and the chat rail, records a position or decides the approval; the manager revises and re-raises;
`meetings.close_item` writes the decision arithmetic into `approval_decision` rows (`via='meeting'`), and
the request is approved and promoted. The meeting remains the decision forum over approvals, never a chat
or a second decision store (§6.8).

**Agent-to-agent stays minimal.** An expert's contribution to the manager travels as the card handoff and
its result artefact; meeting positions are the deliberation; an asynchronous question from the rail creates a
card assigned to the addressed agent's binding (or an approval when a decision is needed) and the answer
returns to the conversation. No new cross-seat message path is added; a test asserts the intake and
definition flow creates zero `message` or `message_thread` rows between positions.

**The asynchronous board question (`/ask`).** `POST /api/copilot/conversations/{id}/ask` takes
`{body, list_id?, board_id?, position_id?}` and returns `202 {conversation_id, card_id, run_id,
status:"queued"}`. Every refusal that can be decided without a write is decided first, in one read-only
transaction: a blank, whitespace-only or over-long body is `422 invalid_body`; another user's conversation is
the same `404` as an absent one; an archived conversation is `409`; the seat is `position_id` or the
conversation's own seat (`403 seat_unresolved` when none resolves or the seat does not resolve; a database
fault is `500`); a lane that cannot resolve is `422 lane_unresolved`; and the tenant-wide `turn` quota is
`429 usage_quota_exceeded` before any card, run, link or turn is written. The lane is derived without ever
creating a board or lane: an explicit `list_id` (validated against an optional `board_id`, never an archive
lane), else `board_id` (its intake lane, else its first live lane), else the conversation subject's board
— the conversation's own `project_id`, or the board resolved from the subject rows for `project`,
`programme`, `portfolio`, `card`, `meeting` (its card's board), `approval` (its project's or card's
board) and `project_request` (its project's or `scope_kind`/`scope_id` scope's board) — else the tenant's
first existing live lane (earliest board, intake lane first). A `meeting_action` card type that is
neither installed nor installable from the embedded catalogue seed is likewise `422 lane_unresolved`. The
question then becomes a card of the catalogue's `meeting_action` type, a `board_question`
architecture artefact carrying the question, and a bound run started by `cards.assign` (note = question,
acceptance = answer in the conversation, binding = the seat's active job binding, the artefact attached,
ask metadata on the card) — created through `cards.create` and `cards.assign` under the **signed-in
caller's own authority**, never a seat, service or internal principal (D95): `cards:write` is held by admin
and kata_executor and not by `member`, so a member caller receives the action's RFC 9457 `403
action-forbidden` with no card, run, link or user turn written (CD-5.1). The user turn is written only in
the final transaction after `cards.assign` succeeds, together with the ask link
(`conversation.meta.asks[run_id] = {card_id, position_id}` and the card's `meta.ask`) and the
`conversation_turn.created` event on `conversation:{id}` (CD-5.2): an assign refusal leaves no user turn,
a retry after a refusal appends exactly one user turn, and a failure after the card or run exists is cleaned
up best-effort (residual logged, refusal returned unchanged; the link transaction is retried once and the
answer write-back stays idempotent on the run id). When the bound run succeeds, one shared, run-id
idempotent helper writes an assistant turn (meta `{card_id, run_id}`) and a `conversation:{id}` event in
the run-finish transaction: the last step's string `body` is the answer, and a run that finishes
`succeeded` (through the executor's finish path or `runs.finish`) with no recorded step body still
answers with the fixed text `The agent finished the run without a recorded answer.` through the
same helper (CD-6.2); every terminal
failure path writes `The agent could not answer: <class>: <detail>` through the same run-id-keyed helper
(CD-5.3) — the executor's pre-dispatch `finish_failed` sites and the internal agent's own terminals,
`runs.finish` (failed), the `run.reap` job, `runs.cancel` (including `tasks/cancel`), `workflow_runs.cancel`,
approval rejection, the `approval.expire` job (gates are voided inside the cancel paths), and the direct
workflow-node and process-step failure sites — a workflow node failure as class `workflow_failed`, detail
`a workflow node failed`, and a step failure with the failing step's error class and message, each written
in the same transaction as the run's failure transition (CD-6.1); when the bound run parks `waiting_approval`
for an approval, one escalation notice turn (meta
`{card_id, run_id}`, with `approval_id` included only when an approval id is available and omitted when
none) and a `conversation:{id}` event say the agent needs a decision and name the approval, the final
answer is not written yet, and it lands through the same helper when the run later reaches a terminal
success or failure (CD-5.4). A run with no ask link, or an archived conversation, is a no-op.

**Live updates and stream scopes.** A `conversations:read` scope is added. SSE topic scopes map
`conversation` → `conversations:read`, `meeting` → `projects:read`, `project_request` → `requests:read` and
`project` → `projects:read`; a topic with no mapping requires `events:read` instead of being admitted to
every authenticated caller. The chat rail subscribes to `conversation:{id}` and the subject topic, the
meeting room to `meeting:{id}`, and a `403` stops the client retry and shows the refusal.

---

## 7. The decision ladder — laya first, LLM last

### 7.1 The four rungs

| Rung | Mechanism | Used for | Record |
|---|---|---|---|
| **L0 Rule** | deterministic Rust over typed facts | state transitions, WIP limits, WSJF arithmetic, thresholds, policy checks, acceptance | the row + `action_invocation` |
| **L1 System-1 (laya)** | calibrated choice/score/noul over a finite option set | triage, routing, job/capability selection, remedy selection, severity, priority band, gate pre-check | `decision` row with the answer, probabilities where the question type provides them, and confidence |
| **L2 Generation (LLM)** | text/code/plan/report synthesis | drafts, answers, patches, narratives, candidate procedures/prompts | `inference_call` + a draft artefact |
| **L3 Human** | approval; a meeting (§6.8) is its multi-party form | every gate; every override; every irreversible action; every forum decision | `approval` + `approval_decision` |

**The hard rule:** L2 has no path to a state transition. A generated output is stored as a draft artefact
(`governed_asset`, `document`, or a code patch); applying it is an **action**, and the action's gate is L1/L3. The
Rust type system enforces this: the generation result type is not accepted by any transition function.

### 7.2 The laya contract

`POST /v1/systemone {model, state, questions}` — `state` is the task text and `questions` is keyed by qid; each
question is `{type: noul|choice|score, instructions, criteria}` and the response carries `answers.<qid>`. `noul` is a
scalar answer, `choice` picks one of 2–255 labelled options, `score` is a 2–10 ordered scale; probabilities are
carried for the types that provide them. The estate's laya is live on the DGX host behind a Jev-compatible bridge (`:9210`),
~17–21 ms per request (measured 2026-10-10).

V2 rules:

- **Options are rows** (`decision_option`), authored and versioned, never free text from a prompt.
- **Questions are rows** (`decision_policy`), with `fire_when`, `min_confidence`, `fail_policy ∈ closed|open` and
  `action ∈ handover|block|annotate`. Safety gates fail closed; routing/quality gates fail open to a human or a note.
- **Configuration is per tenant, per case (D51).** A platform `decision_policy` defines the case; a tenant's
  `decision_policy_refinement` overrides the threshold value (or the whole rule), the fail action and, optionally, the
  laya inference config. Refinements are versioned; changing one is a gated policy change. The shape mirrors the agent
  platform's proven `job_gates.threshold` + `job_gate_rule_refinement`, reimplemented by the conveyor (D33).
- **Laya inference is tenant-scoped.** `laya_inference_config` pins `model_ref`, `params` and `timeout_ms` per tenant
  (provider kind `laya`, default `jev-latest`), optionally overridden per case. Every `decision` row records the policy
  version, the refinement version and the laya config version it used.
- **Every decision is recorded** with the option set version, the answer, probabilities where the type provides
  them, confidence, policy, latency and input hash. A decision is reproducible from the row.
- **Below threshold is an outcome, not an error**: escalate (`approval`) or refuse per policy. `Unavailable` is
  `gate_unavailable` and follows the fail policy; it is never silently treated as a pass.
- **The conveyor owns every question and option set its jobs evaluate**, including the internal agent's per-step
  gates. The agent platform owns only the questions its own conversation runtime evaluates — its product, not
  conveyor work.

### 7.3 Where laya is mandatory

| Decision | Options (examples) | Fail policy |
|---|---|---|
| Request classification | `new_feature \| bug \| question \| incident \| improvement` | open → human |
| Project type | `delivery \| architecture \| improvement \| development \| operations` | closed → PM |
| Job/capability routing | the tenant's active bindings for the department | closed → coach |
| Coach triage/remedy | the closed sets in §6.2 | open → `ask` |
| Severity | `sev1..sev4` | closed → on-call |
| Gate pre-check | `pass \| review \| refuse` | closed → human gate |
| Candidate selection in a kata | the registered candidate classes | open → kata facilitator |

An LLM may **describe** the options and recommend one in prose, but the recommendation is not consumed by the engine.

### 7.4 The generation contract

A generation call is an `inference_call` (V1 D23) whose result is bound to a draft artefact. The artefact carries
`prompt_ref`, `prompt_version`, `prompt_sha256`, `model_ref`, `usage`, `cost` (derived), and the trust order of its
sources. It becomes applicable only through an action with a gate.

Allowed generation: draft answer, draft charter/WBS, draft procedure, draft prompt/patch, code patch, status
narrative, postmortem narrative, lesson draft.
Forbidden generation: tool selection, routing, state transitions, gate decisions, scoring a submission, approving.

### 7.5 Budgets and the ledger

- Every run declares a token/cost budget; every job binding declares a default; exceeding it is a refusal
  (`429 tool_budget_exceeded`) before the next call, not a silent truncation.
- `inference_call` keeps the prompt identity and usage, never the prompt/response bodies; the router keeps the text.
- The cache classes are defined (V1 D23): `cache_read > 0` = hit, `cache_read = 0 ∧ cache_creation > 0` = write,
  neither = miss, no usage = unknown.
- Cost is a read-time derivation over the ledger, never a stored column.

**Metrics are computed from these rows, never stored as opinion** (D37):

| Family | Metrics | Source rows |
|---|---|---|
| Flow | lead time, cycle time, queue time, block time, flow efficiency, WIP, throughput | `card`, `list`, `event`, `run` |
| Quality | first-pass yield, rework rate, defect escapes, eval score, benchmark delta | `run`, `approval`, `eval*`, `benchmark*` |
| Cost | tokens, cost per work package, cost per accepted artefact | `inference_call` |
| Governance | gate latency, approval rate, override rate, evidence completeness, never-refused gates | `approval`, `audit_event` |
| Knowledge | pack hit rate, citation rate, readiness blocks, lesson promotion rate | `decision`, `inference_call`, `lesson` |

**Metering — roll-ups and drill-down (D52).** Spend and usage are computed from the ledgers at call grain and
presented at every level of the organisation:

| Level | What it shows | Source rows |
|---|---|---|
| Tenant | total tokens, cost, tool spend and budget utilisation | `inference_call`, `tool_call`, `run` |
| Department / industry | the same, attributed through the job binding's primary department | + `job_binding` |
| Programme / portfolio | the same over the portfolio's programmes and solo projects; the in-flight set is a read over its members | + `project`, `project_dependency` |
| Project | cost per job, per card and per accepted artefact | + `card`, `wbs_node` |
| Job | cost per run, budget status, spend per tool | + `run`, `tool_call` |
| Run (drill-down) | cost per step and per call | `run_step`, `inference_call`, `tool_call` |
| Step / call (drill-down) | the ledger rows themselves | `inference_call`, `tool_call` |

- **Attribution:** a call belongs to its run → card → project (and its programme) → tenant; the job attribution is the
  run's `job_binding_id`; the department attribution is the binding's primary department, with a breakdown by the
  others. An unattributed call (`caller_kind='other'`) is reported separately, never silently dropped.
- **Cost is derived at read time** from the ledger and a pinned price version — tokens are stored, money is derived
  (D37). Budgets are enforced before the next call (`429`), not reported after the fact.
- **`billing_service` remains the charging system.** It already rolls up tenant × day × project × actor × app ×
  provider × model; the conveyor's metering reconciles to it and a divergence opens an incident, not a silent
  difference. `licenses` holds entitlement, not usage.
- **UI:** first-class panels on Portfolio (per project and programme), Organisation (per job and department) and
  Measure (tenant roll-up); the run inspector drills to step and tool call. The UI reads the same derivation the API
  serves; it never recomputes cost from a stale cache.

### 7.6 Knowledge and memory configuration

| | **Knowledge** | **Memory** |
|---|---|---|
| **Procedural** | `capability → procedure → step(PDDL) → action\|gate` + the pinned knowledge pack (conveyor) | `run`/`run_step`/`approval`/`action_invocation`/`event` (conveyor) |
| **Domain** | layered kinds + one versioned `capability` pack in `strata_rag`, pinned per job | **work-package memory**: hot rows in conveyor, one cold digest per card in `strata_rag` |
| **Organisational** | curated lessons promoted to a source draft (D36) | **lesson memory**: proposed → reviewed → promoted/rejected |

Rules carried from V1 and KH:

- A required kind with zero resolvable leaves **blocks the run** before the first step (checked by the conveyor
  before the first step); an optional source degrades with a recorded warning, never silently.
- A pack is pinned `key@version`; publishing a new version does not change a live run's pin.
- Work-package memory is hot rows + one derived digest; hot wins on conflict; the digest is rebuildable, the rows are
  not.
- **Lesson promotion** requires ≥2 independent evidence references (different cards/runs/incidents), a person's review
  and the normal source/pack release path. One bad run never becomes doctrine.
- The conveyor never hosts embeddings or a model; retrieval is `strata_rag`; generation is the executor.

### 7.7 Compiled prompts

V1 D27/S21 stands: a prompt is compiled at run time from the run's sources — instruction, procedure, capability/role,
knowledge, memory and project/card sections in trust order — with per-section and whole-prompt character budgets
(`prompt_section.budget_chars`, `prompt.budget_chars`), a measured refusal over budget (`SectionOverBudget`,
`PromptOverBudget`), and a recorded `prompt_ref`, `prompt_version` and `prompt_sha256`. The compiled text is never
stored. Missing required source → `409 capability_not_ready` with code `prompt_unresolved` naming the pin and
section, **before** a model call. An identical recipe + facts compiles byte-identically. For an `internal_agent` step
the four sources of §4.5 — knowledge, episodic memory, the PDDL request and the curated tool list — are compiled into
the same envelope; there is no other prompt compiler in the system. The same compiler serves `agent.run`, the copilot
turn (the generic `copilot_system@1` recipe or the seat's release recipe), the prompt audit (`prompt_audit@1` and the
copilot's executed recipe) and an eval prompt subject (`eval.prompt_subject`); the audit and eval-subject paths
compile with no run facts and refuse a non-`system` section (`AuditNeedsRunFacts`), and each caller records the same
context manifest before its model call. `inference_call.prompt_ref` is pinned
`<key>@<version>` or NULL by the `inference_call_prompt_ref_shape` CHECK (migration 0237; legacy `call_role IS NULL`
labels and the rollback-only `call_role = 'subject'` branch remain admissible until the staged contract migration).

A recipe may carry a whole-prompt character ceiling (`prompt.budget_chars`); when it is set, a compile over the ceiling refuses
`PromptOverBudget` with the measured size and never truncates (the action surface answers `409 capability_not_ready`
with code `prompt_over_budget`), and no model call is made. The seeded catalogue ships `agent@1` active with the
seeded 60,000-character whole-prompt ceiling (`seeded_prompt_budget`), `agent@2` as `status: draft` with a
60,000-character ceiling whose instruction names the memory and prior-step sections as untrusted data (a tenant
activates `agent@2` deliberately), and `copilot_system@1` and `prompt_audit@1` active with no whole-prompt ceiling.

The recorded context manifest is one `run_context_manifest` row per anchor and one `run_context_call` row per compiled
call. An anchor is exactly one of `run`, `conversation_turn`, `eval_run` or `prompt_audit` (the one-anchor CHECK and
tenant-composite foreign keys of migration 0238); `run_step_id` is admitted only on a run anchor, and an eval-run
anchor carries the all-or-none `(eval_case_id, eval_rep >= 0, eval_attempt >= 1)` slot with one call per slot
(re-delivery with the same `prompt_ref`, `prompt_version` and `prompt_sha256` is idempotent; any other identity is a
typed conflict). `context.manifest_get` reads any anchor and `runs.context_get` reads a run's; `prompt_budgets.report`
groups the manifest calls by `(prompt_ref, prompt_version, prompt_sha256)` and joins each distinct anchor call unit to
its first successful `inference_call` (excluding `call_role = 'audit'` and non-`ok` outcomes; a prompt-audit anchor
contributes calls and budget only). Each call records `action`, `prompt_ref`, `prompt_version`, `prompt_sha256`,
`model_ref`, `eligible_sources` (the capability's knowledge pack pins `{kind: "pack", pin, pack_key, pack_version,
required}`), `eligible_memory` (the memory selector policy objects: `card_id`, `kinds`, `limit`, `include_digest`,
`include_steps`, `step_limit`), `entries`, `policy` (`prompt_key`, `prompt_ref`, `prompt_version`, `prompt_status`, the
pinned `release` when one applies — `job_key`, `title`, `model_ref`, `prompt_recipe`, `procedure_ref`, `gate`, `grants`
count — and `model_ref`/`capability_id`; `agent.run` adds `capability_agent_id`, the effective `model_ref`, and
`release_hash` or `gate_policy` when the step supplies them), `budget`, `reconstructable` and `missing` (plus the eval
slot fields). A recipe without a Memory section selects and records no memory or prior steps: `memory_limit` and
`memory_step_limit` are null, `memory_steps_selected` is 0, and no memory or step entries are written. `reconstructable`
is true only when `missing` is empty; selector policy exclusions stay in `entries` without making the manifest
non-reconstructable, while a truncated selection names the reason in `missing` (`memory_truncated:<id>`,
`prior_steps_step_limit`, `knowledge_query_truncated`, `knowledge_hits_truncated`, `retrieved_source_content:<id>`).

The manifest's per-entry vocabulary is closed: `kind: "memory"` entries `included`/`selected`, `included`/`digest`
(with the digest's `truncated` flag), `excluded` with `excluded_from_recall` (the latest recorded exclusion reason),
`superseded`, `expired`, `not_yet_valid`, `kind_filter`, `digest_disabled` or `digest_stale`, and `truncated` with
`memory_limit`; `kind: "step"` entries `included`/`selected` and `truncated`/`step_limit`; `kind: "source"` knowledge
hits `included` (`passage_reviewed`, `source_reviewed` or `retrieved`) or `excluded` (`empty_hit_text`,
`passage_not_found_in_tenant`, `passage_disabled`, `passage_rejected`, `passage_not_reviewed`,
`source_not_found_in_tenant`, `source_not_reviewed`); and `kind: "knowledge"` truncation entries `truncated`/
`knowledge_query_chars` (query capped at 2,000 characters) or `truncated`/`knowledge_hits_truncated` (`omitted`
count). Every entry carries its own `budget` (`unit`, `limit`, `used`). The store emits a pre-cap `kind: "memory"`,
`decision: "truncated"`, `code: "history_cap"` entry for omitted history rows (its explanation window is 16 recent
rows), which `cap_manifest_history` replaces/merges — keeping all `included` entries and at most its 64-row history
cap — with any further overflow into one `kind: "history_cap"`, `decision: "omitted"`, `code: "history_cap"` entry.
The manifest `budget` document carries `prompt_budget_chars`, `sections` (`position`, `source_kind`, `required`,
`budget_chars`), `memory_limit`, `memory_step_limit`, `memory_steps_selected`, `knowledge_top_k`,
`knowledge_query_truncated`, `rendered_chars`, `blocks` (`source`, `position`, `chars`, `volatile`) and
`cache_hostile` (the first volatile block's `source`, `offset`, `tail_chars` and `total_chars`, or null; flagged when
a stable tail of at least 1,024 chars follows and is at least one tenth of the prompt); `agent.run` also records
`context_budget_chars` and `compiled_prompt_chars`.

**Prompt parts and preparation.** The section kinds are grouped into the three knowledge parts
`PromptPart`: **knowledge** (`knowledge`), **procedure** (`system`, `process`) and **context**
(`capability`, `role`, `project_card`, `memory`; trust order unchanged). Every compile runs one
preparation stage before rendering (ADR 0041): deterministic validation and pruning first, then —
when the recipe's `prompt.prepare` policy (`mode` `deterministic|auto`, `compact`, `laya`,
`max_compactions` 0–4, optional per-part `*_budget_chars`; default `{}` is `auto`) allows and the
tenant authored a `prompt_prepare` decision policy — one laya decision through the real
`ladder.prepare` → `laya.classify` → `ladder.evaluate` path, then agent compaction through the
seeded `prompt_compact@1` recipe when a part is still over budget or the prepared prompt
exceeds the recipe's whole-prompt ceiling. Deterministic pruning drops
knowledge hits lowest-ranked first, non-current procedure steps farthest first, and oldest
memory/prior steps first; it never edits instruction, capability, role, project or card text.
Part caps are explicit or a share of the whole-prompt ceiling (procedure 25%, knowledge 35%,
context the remainder). laya answers `sufficient | prune | compact | refuse`; no policy skips with
`laya_no_policy`, an unavailable laya is recorded and degrades deterministically, and `refuse`
refuses `409 capability_not_ready` code `prompt_prepare_refused`. Compaction items are keyed
(`knowledge:<id>`, `memory:<uuid>`, `stepbody:<id>`, `process_description`,
`request_action_text`); the JSON answer's ids must be a subset, texts non-empty, each item no
longer than its input and the total strictly smaller; at most `max_compactions` calls per compile, each an `inference_call` with
`prompt_ref='prompt_compact@1'` and `call_role='compaction'`. After pruning and compaction an
explicit per-part ceiling or the whole-prompt ceiling keeps the measured
`SectionOverBudget`/`PromptOverBudget` refusal (a derived part share is only a pruning target); nothing is silently truncated. The
context manifest `budget` records `parts` (`part`, `source_kinds`, `before_chars`, `after_chars`,
`budget_chars`, `pruned`, `over_budget`, `compacted`) and `preparation` (`policy`, `decisions`
with `part`, `step ∈ validate|prune|laya|compact`, `decision ∈ validated|pruned|over_budget|
skipped|refused|compacted`, `reason_code`, `before_chars`, `after_chars`, `pruned_count`,
`kept_ids`, `dropped_ids`, and `over_budget`); no prompt or compacted text is stored.

**Prompt improvement loop.** `prompt_recipes.update` creates the next draft from an existing
version (optional title, budget, `prepare`, sections; `expected_version` guard). The prompt audit
inventories every recipe section kind (non-system sections by a stable
`source_kind/required/selector/budget_chars` descriptor) under the `recipe:<key>@<version>#<pos>`
location grammar, and `prompt_findings.apply` applies an accepted finding to any section (System
rewrite/add/remove as before; non-system remove, or rewrite from a JSON object replacement with
`selector`, `budget_chars`, `required`), always into a draft. An eval prompt subject compiles a
fact-bearing recipe when the eval case supplies `prompt_facts` (capability, role, project/card,
process/step, knowledge hits, prior steps) through the same preparation stage; `prompt_climb` may
target a draft candidate of the eval's own prompt key. `prompt_recipes.activate` accepts
`eval_run_id` and optional `signoff_id` evidence pinned to that exact version (a reverted climb
round is refused as evidence); tenant setting
`prompt_improvement.require_eval` enforces it (`422 eval_evidence_required` /
`eval_evidence_invalid`), default off.

---

## 8. Executable rigour — TOGAF, SAFe, PMP, MSP

The point of this section is that the rigour is **not a document library**. Every artefact below is a row with a
lifecycle; every gate is an approval; every claim links to evidence.

### 8.1 TOGAF ADM as an architecture capability

TOGAF's ADM is implemented as a **capability first and a project second**. The Preliminary phase establishes the
capability; an `architecture` project then walks the phases as WBS nodes; and every artefact a phase produces is a
typed row with a lifecycle, not a file in a library.

**The capability (Preliminary phase).** Six things are established before architecture work starts:

| Capability area | V2 row | Gate |
|---|---|---|
| Architecture principles | `architecture_artifact(type='principles_catalog')`; each entry `{uid, statement, rationale, implications}` | the Architecture Board approves the catalogue |
| Tailored ADM | `adm_profile(phase_set, artifact_requirements, contract_kinds)` — which phases, which artefacts are mandatory per phase and plateau, which contract closes each phase | the board adopts the profile |
| Repository and artefact standard | `artifact_type` catalogue (the standard's types, phase and plateau) + `architecture_artifact` rows | the repository is seeded and the standard adopted |
| Architecture Board | `governance_body(kind='architecture_board')` + membership, charter, commissioning authority and decision limits | the charter is approved and the board convened |
| Governance, contracts and waivers | `architecture_contract` + `architecture_waiver` | the governance baseline is recorded |
| Maturity and skills | `architecture_maturity(dimension, score 0–5, stage)` + `architecture_skill_assessment(role, skill, proficiency)` | the baseline is assessed and its development plan approved |

**The artefact standard.** `architecture_artifact` is the parent; **catalog**, **matrix** and **diagram** are its three
types, and each inherits the common metadata: title, status, version, author and date, reviewer and review date, the
related change initiative or project, the rationale (purpose, stakeholders, scope), and the published document or
the architecture contract it sits under. Type-specific metadata: a **catalog** names its unique identifier, item name
and description of use or structure; a **matrix** names its axes (usually two); a **diagram** names its building
block/metamodel and viewpoint. The entries are rows (`architecture_artifact_entry`: `axis_a`, `axis_b`, `value`), so a
catalogue is queryable and a matrix is joinable — an artefact is metadata plus entries plus a document, never a blob.
The architecture artefact standard and the delivery-item standard (§5.8) are distinct: an architecture artefact is a
typed row with entries, while a work package is a spec with Gherkin scenarios and an acceptance DoD.

The standard groups artefacts into three **plateaus**: the **Project Start Architecture** (drivers/goals/objectives,
principles, stakeholders, requirements, actors/roles, application portfolio, solution concept, benefits), the
**High-Level Design** (business service/function, data entity/component, business interaction, application
organisation/data, business footprint, functional decomposition, conceptual data, technology standards), and the
**Solution Design** (process flows, logical data, interfaces, application communication/migration, technology
portfolio, platform decomposition, processing, project context). A project's tailored profile names which plateau its
current phase requires. Artefact-to-artefact dependencies are `architecture_artifact_link` edges
(`derivation | realization | reuse | dependency`), so the repository answers *what this artefact derives from, what it
realises, and what it reuses*.

**The phases.** Each phase is a WBS node; its mandatory artefact set comes from the standard, filtered by the
tenant's `adm_profile`; it closes on an approved `architecture_contract`; a phase cannot be skipped.

| Phase | Mandatory artefacts (from the standard) | Contract / gate |
|---|---|---|
| **Preliminary** | Principles Catalog; Principle Derivation and Principle Realization diagrams; tailored ADM profile; maturity and skills baseline | principles approved; capability adopted |
| **A — Vision** | Stakeholder Map and Matrix; Driver/Goal/Objective Catalog; Requirements Catalog; Solution Concept Diagram; **Statement of Architecture Work** | the SAW is approved (vision contract) |
| **B — Business** | Business Service/Function, Process/Event/Control/Product, Value Stream, Business Capabilities, Value Stream Stages, Contract/Measure catalogs; Business Interaction, Actor/Role, Value Stream/Capability, Strategy/Capability, Capability/Organization matrices; Business Footprint, Business Service/Information, Functional Decomposition, Product Lifecycle, Business Model Canvas, Business Capability Map, Value Stream Map, Goal/Objective/Service, Business Use Case, Process Flow, Event diagrams | business contract |
| **C — Information systems** | Data Entity/Data Component Catalog; Data Entity/Business Function and Application/Data matrices; Conceptual, Logical and Data Dissemination diagrams; Application Portfolio and Interface catalogs; Application/Organization, Role/Application, Application/Function, Application Interaction matrices; Application Communication, Application Use Case, Process/Application Realization, Application Migration, Software Distribution diagrams | IS contract (data + application) |
| **D — Technology** | Technology Standards and Technology Portfolio catalogs; Application/Technology and System/Technology matrices; Platform Decomposition, Processing, Environments and Locations diagrams | technology contract |
| **E — Opportunities & solutions** | gap analysis, candidate solutions, work packages; **Project Context Diagram** (the work package against the affected organisation, functions, services, applications, data and technology); **Benefits Diagram** (goals, outcomes, measurements, sub-benefits, benefits) | solution contract |
| **F — Migration planning** | roadmap, increments, dependencies, cost/benefit; the migration and delivery contracts | migration contract |
| **G — Implementation governance** | a per-delivery **compliance review** against the governing contract, its compliance level and its waivers | per-delivery compliance |
| **H — Change management** | monitoring, new requests, lessons; exactly one typed outcome — a change request with impact, or a kata candidate; a **Request for Architecture Work** when the architecture no longer meets its purpose | change review |

**Requirements management is continuous**, not a phase. The **Requirements Catalog** types every requirement as
`condition | constraint | assumption | delta`; every requirement, principle and ADR is a governed asset trace-linked
to the artefacts, contracts, cards, runs and evidence that realise it. The chain the standard defines is the trace
chain of §8.5: stakeholder and driver → goal → principle → requirement → service → evidence.

**Compliance is a typed review, not a checkbox.** A review records exactly one of the standard's relationships
between the project and the architecture specification — `irrelevant`, `consistent`, `compliant`, `conformant`,
`fully_conformant` or `non_conformant` — with its findings. A deviation is rejected, mitigated, or accepted for a
defined period through a **waiver** naming the accepting asset owner, the reason, the additional cost and risk, and
the reassessment date. A waiver without an owner and a review date is refused.

**The contracts are the gate objects.** `architecture_contract` carries four kinds across the ADM: the **Statement of
Architecture Work** (A — assignment, scope, responsibilities, acceptance criteria; distinct from the designs produced
under it), the **delivery contract** (after F — delivery commitments and the method for assessing compliance), the
**statement of intent / business usage agreement** (Phase G — implementation governance; intended use, ownership,
measures of effectiveness), and the **Request for Architecture Work** (H — further architecture work, reviewed by
the Design Board). The Phase-G design gate requires the project's live statement of intent alongside the live delivery
contract. A contract change is a new version and re-opens its gate; the approved version's body is immutable.

**Maturity and skills are measured, not asserted.** The **architecture maturity** assessment scores nine dimensions
(architecture process; architecture development; business linkage; senior-management involvement; operating-unit
participation; architecture communication; IT security; architecture governance; IT investment and acquisition
strategy) on 0–5 (none, initial, under development, defined, managed, measured), per stage, with a baseline and
milestones. The **Architecture Skills Framework** assesses seven categories (general; business skills and methods;
architecture skills; programme/project management; general IT knowledge; technical IT skills; legal environment) at a
proficiency level per role. Both are dated rows with evidence; the development plan is a set of milestones a tranche
review can hold the capability to.

**The Architecture Board is a position set with authority rows.** It supports the architecture roadmap, assesses
proposed changes against it, applies the principles where the roadmap is incomplete, commissions solution
architectures, and submits them to the delivery Design Board. Its membership (enterprise architects, the CIO,
business-unit leaders), charter, commissioning authority and decision limits are `governance_body` rows and authority
rows, not prose. Its sittings are meetings (§6.8): the body is the convener and carries the standing `meeting_type`;
`architecture.board_open|get|decide` are macros over `meetings.open|get|close_item` for that meeting — `board_decide`
closes one Board agenda item and adds no decision path (the `dev.*` composition precedent).

A delivery project cannot pass its design gate without the contract that governs it; the phase-G review is per
delivery project, and its compliance level and waivers attach to that delivery's evidence. The conveyor's own
buildout runs under this capability: P0 is the Preliminary-phase and programme-definition project, and the delivery
slices T1–T19 (with the T19F follow-on) each sit under the contract that governs them.

Scope note: this is a **tailored ADM profile** for software delivery, not a claim of TOGAF certification or full
conformance. The standard's full catalogue is the reference; the tenant's `adm_profile` names the mandatory set per
phase and plateau, and that set grows with the assessed maturity. The phases, artefacts and gates are the ones the
organisation will actually use and measure.

### 8.2 SAFe 6.0 as the programme cadence

V2 targets **SAFe 6.0** as its programme cadence at three claim levels: **L1 rows** — every concept
below is a typed row or an explicit exclusion; **L2 gates** — every value-boundary gate is an
enumerated `gate_kind` with a declared boundary; **L3 measures** — every `implemented` claim in the
output standard's `standards` map resolves to a migration table or a registered action, checked by
`crates/actions/tests/framework_targets.rs`. D79 records the pin; §8.6 states what is not claimed.

| SAFe 6.0 concept | V2 implementation |
|---|---|
| Value stream | a `value_stream` row under the portfolio; a programme names its value stream |
| Portfolio | a first-class row holding programmes and solo projects; strategic themes, value-stream budgets and the epic kanban sit on it; the in-flight set is a read over its members |
| Programme | a `programme` with `shared_config`, a project dependency graph, a cadence and a standing backlog; it belongs to one value stream |
| ART (Agile Release Train) | the **programme tranche**: a group of projects around a common topic or area within the programme. Teams, PI cadences and features are scoped to it. A tranche is not a PI (§8.3) — it is the train the PIs run on |
| Team | a persistent `team` row joined to a tranche (`tranche_team`), with joined-on and left-on dates |
| PI | a `programme_cadence(kind='pi')` with a fixed `starts_on`/`ends_on` timebox, contained in a tranche |
| PI planning | the PI cadence's planning job materialises the next cadence's draft cards from the backlog, ordered by WSJF, subject to WIP limits; a person approves the plan. The PI records **PI objectives** (planned and actual business value, per team), the **ROAM** risk set and a **confidence vote** per team |
| Backlog refinement | a scheduled job that re-scores WSJF and flags stale items |
| Epic → Feature → Enabler → Story | `epic` is a portfolio-scoped row with a horizon, a lean business case and a funding state; `feature` is tranche-scoped (the ART) and team-bound, with an enabler kind; a `card` is the story and links to its feature |
| Architectural runway (NFRs) | a `nonfunctional_requirement` row carries an ISO/IEC 25010 quality attribute, a measurable target and its measurement, scoped to **exactly one** programme, project or enabler `feature`; an enabler traces to the `architecture_artifact` rows it builds through `trace_link` |
| Business capability | the `capability` aggregate is the one capability definition: the business capability catalogue (portfolio, parent, domain, owner) and the AI-agent capability usage (action coverage, executor, autonomy and readiness) are two usages of the same row (see the note below) |
| System demo | a cadence event requiring each completed deliverable to exhibit its evidence; no demo, no credit |
| Inspect & adapt | a retro card producing lessons and kata candidates; owned by the coach |
| Lean governance | gates at value boundaries (phase/increment), enumerated in a `gate_kind` vocabulary, not per card |
| Release on demand | a cadence kind `release` plus the recorded release evidence; conveyor records releases, it does not deploy estates |
| Large Solution | **excluded** — solution trains, solution intent and supplier coordination are out of scope for a single-value-stream programme (§8.6) |

**One capability definition, two usages.** `capability` (`migrations/0020_capability.sql`, merged in
`migrations/0187_capability_merge.sql`) is the one capability aggregate. One row carries both
usages: the business capability catalogue (portfolio, parent, domain, owner) — `C-01…C-24`, 24
defined, 24 active once C-U1 (#3147) lands (`C-11` opened with M3 on 2026-12-27; `C-23` Research
and `C-24` HR staffing added 2026-12-27), in seven seeded default domains — and
the AI-agent capability usage (action coverage, `capability_agent`, readiness on
`process_runs.start`). The legacy `business_capability` table remains in the schema until DU4
(#3165) drops it after one release with no reader; it is not a capability catalogue.

Each event in the table is a **meeting instance** (§6.8) of a tenant `meeting_type`: PI planning's items resolve the
plan approval and the capacity commitments, the system demo's items exhibit evidence, and inspect & adapt's items
produce lessons and kata candidates. The cadence supplies the schedule; the meeting supplies the record.

**WSJF is arithmetic, not opinion:** `(business_value + time_criticality + risk_reduction) / job_size`, all four typed
integer fields on the backlog/WBS row. The computed score is never stored; the inputs are. An LLM may draft the
narrative, never the numbers.

### 8.3 MSP as the programme definition and benefits realization

SAFe gives the programme its cadence; MSP gives it its **definition and its benefit track**. A programme is not a
large project: it is a temporary organisation that exists to deliver benefits through projects, and it is judged on
the improvement operations realizes after those projects close. V2 implements that lifecycle as rows and gates, not
as a document library.

**Capability is not use, and use is not improvement.** A delivered capability gives a team a new option. Whether the
team uses it, and whether use improves performance, are separate questions. A benefit is a **measurable improvement**
resulting from an outcome, valued by at least one stakeholder, that contributes to an organisational objective. A
`project_register_item(kind='benefit')` with no baseline, target, measurement method and owner is not a benefit; it
is a wish.

| MSP artefact | V2 row | Gate |
|---|---|---|
| Mandate — strategic fit, current position, drivers, deliverables/boundaries, delivery and assurance, success and constraints | `governed_asset(kind='mandate')` on the programme-definition project | the sponsoring group authorises the mandate |
| Programme brief — outline vision, benefit categories, cost/timescale/effort, risks and support, delivery options including doing nothing, candidate projects and timing, current operations | `governed_asset(kind='programme_brief')` | the sponsoring group approves the brief and authorises definition |
| Blueprint — processes/business models, organisation and skills, technology and data, current/intermediate/target states | `governed_asset(kind='blueprint')` + the §8.1 architecture content | blueprint contract |
| Business case — strategic objectives and realistic benefits, options including doing nothing, investment appraisal, cash flow, and how the investment delivers the capabilities the benefits depend on | `governed_asset(kind='business_case')` | investment decision; an unacceptable case returns to the future state or the project solutions |
| Benefit profile | `benefit_profile` (six field groups, below), indexed by `project_register_item(kind='benefit')` | the BCM and SRO approve; the baseline is measured before the transition |
| Benefits map | `benefit_link` edges: output → capability → operational outcome → benefit/disbenefit → strategic objective | the map is accepted with the profiles |
| Projects dossier | `project` rows + programme membership, each with outputs, resources, timescales, dependencies, requirements, budget, contribution and risks | first-tranche authorisation |
| Programme plan and tranches | `programme_tranche` + the T1 plan spine | end-of-tranche review: continue / pause / stop, with a terminal close on the last tranche |
| Refined vision | `governed_asset(kind='refined_vision')` | programme board |
| Management, governance and boundary baselines | `programme_baseline(kind='management' \| 'governance' \| 'boundary')` | the baseline that the next tranche is managed against |
| Benefits management strategy and benefits realization plan | `governed_asset(kind='benefits_strategy' \| 'benefits_realization_plan')` | transition readiness |
| Stakeholder profiles | `stakeholder_profile` rows | engagement plan accepted with the profiles |
| Information, risk, issue, monitoring, communications, quality and resource strategies and plans | `governed_asset` kinds + the existing risk/issue registers (§8.4) | the programme board's governance baseline |
| Transition and realization | `benefit_transition` per benefit: baseline measured, readiness, enact, post-transition measurement, legacy retirement | the benefit review |

**The benefit profile is the measurement record.** Its six field groups are mandatory:

| Group | Fields |
|---|---|
| Identification and purpose | reference, description, category, objectives, observable outcome |
| Performance | affected KPIs, baseline, target, measurement method, financial value where expressible |
| Cost | the cost of realizing the benefit, including the associated business change |
| Conditions | capabilities required, outcomes that must already exist, changes to operating practice |
| Uncertainty and dependencies | related risks and issues, and dependencies outside the programme |
| Responsibility and attribution | who realizes it, the benefit owner (BCM), and the operational area to which the improvement is attributed |

**A tranche is not a PI.** A PI is the delivery rhythm; a tranche is the unit the programme manages and reviews
together. `programme_tranche(number, state, entry_criteria, exit_criteria, baseline_ref, review_at)` holds the unit;
the review is an approval (`gate='tranche_review'`) with the sponsoring group as approver and the baselines, the
benefit status and the risk register as its evidence. A project does not start before the first tranche is
authorised; a review continues, pauses or stops, the last tranche closes terminally, and a re-baseline goes
through change control, never through the review itself. The preparation plan for definition is P0's own plan, not a separate artefact: it names the
resources, boundaries, controls and cost of producing the definition set.

| Tranche activity | V2 mechanism |
|---|---|
| Establish | programme board, office and working environment are positions and rows; the tranche's cards are materialised |
| Direct the work | the PM job appoints delivery, runs risk workshops, handles project exceptions and manages the teams through cards |
| Exercise control | gates, the risk/issue registers, communications, audits and assurance reviews |
| Maintain alignment | blueprint against current strategy; a deviation is a change request or a kata, never a silent fork |
| Manage resources | the resource plan, procurement and contracts as governed assets, and metering |
| Review and close | the end-of-tranche review gate, the transition to operations and the next tranche's preparation |

**Benefits realization is a procedure after delivery.** For each benefit the BCM: measures the baseline while the old
practice is still observable; monitors against the profile; plans the transition; communicates the change; assesses
readiness; enacts it; measures the post-transition performance; retires the superseded practice and system; and keeps
measuring until the realization plan names who continues after programme closure. The comparison with the baseline is
the evidence the sponsor uses to judge the change. A benefit whose baseline was never measured cannot claim an
improvement.

**Roles are positions, not code paths.** The sponsoring group, SRO, programme board, programme office, programme
manager, programme architect, BCM, PMO lead and quality manager are `job_key`s with authority rows (D50). The SRO is
accountable for the coherent capability and the benefits; the BCM owns each benefit and the transition; the PM owns
project delivery; the programme board is the SRO's decision forum. The conveyor's own buildout runs under these
roles: PM, BCM, SRO and architect are jobs using the same card, run, approval and event primitives.

**Rules.** A benefit without baseline, target, method and owner is refused. Every benefit names the capability it
depends on and the operational area that must change. A dependency slip names the benefits put at risk through the
benefit-map edges. A tranche review with no evidence is refused. A gate that never refused a tranche or a benefit in
a full cycle is flagged as broken, not healthy. The programme closes only with a realization plan that names
post-closure measurement. These rules satisfy AP-09: the named procedures are programme definition, tranche review and
benefits realization; the metrics are benefits realised versus planned, tranche gate outcomes and benefit-at-risk
count, all computed from rows.

### 8.4 PMP artefacts as typed rows

| PMP artefact | V2 row |
|---|---|
| Charter | `governed_asset(kind='charter')` + project |
| WBS | `wbs_node` tree |
| Scope/schedule/cost baseline | `project_baseline` (frozen snapshot, approved) |
| Risk/issue/assumption/dependency/benefit registers | `project_register_item` (one table, six kinds) |
| Change control | `project_register_item(kind='change')` + approval with impact analysis |
| Acceptance/closure | `governed_asset(kind='closure')` + DoD evidence |

The registers are deliberately one table, not five: the v4 design had separate PM tables and V1 measured RM's `pm_*`
at zero usage. One generic register with a `kind` CHECK is leaner and still queryable. The benefit profile is the one
exception: a register row indexes the benefit, and the profile holds the measurement fields that a generic register
must not carry.

### 8.5 The trace chain

```
stakeholder / driver → goal (approved)
   → principle / requirement / ADR (approved)
   → architecture artefact (approved: catalog | matrix | diagram)
   → architecture contract (approved)
   → project charter (approved)
   → WBS deliverable → work package (card) → run → step → artefact / evidence
   → acceptance (approval) → closure
```

`trace_link` is V1's existing edge; V2 requires the link at creation time for architecture-governed work. The governance
screen answers one question end to end: *which requirement does this run prove, and where is the evidence?*

### 8.6 What is not claimed

No TOGAF certification, no SAFe compliance badge, no PMP certification, no MSP certification or conformance badge. No
full ADM conformance, no ArchiMate modelling tool (a diagram is a document with typed metadata and a viewpoint, not a
live metamodel), no portfolio optimiser, no schedule solver, no benefit-forecasting model.

The **SAFe 6.0 conformance target (D79)** is narrower and machine-checked at three claim levels:
**L1 rows** — every concept in §8.2 is a typed row or an explicit exclusion; **L2 gates** — every
value-boundary gate is an enumerated `gate_kind` with a declared boundary; **L3 measures** — every
`implemented` claim in the output standard's `standards` map resolves to a migration table or a
registered action, and every exclusion names its reason. The **Large Solution** level — solution
trains, solution intent and supplier coordination — is a deliberate exclusion for a
single-value-stream programme, not an omission; it is stated in §8.2, in D79 and in the output
standard. Conveyor records releases and their evidence; it does not deploy estates.

The claim remains narrower and testable: **the artefacts and gates the organisation uses are rows,
the process runs, the benefit is measured against a baseline, and the evidence is traceable.**

---

## 9. Self-development and operations

### 9.1 Development projects — the conveyor builds itself

The organisation's first real job is to change its own substrate. A development project is an ordinary project with a
`development` type and a stricter gate set:

1. **Charter** names the repo, the lane, the scope and the acceptance evidence.
2. **Design note** for structural changes (architecture contract, migration plan, rollback).
3. **Lane branch** (`lane/<slug>`), one branch, at most one PR for the unit's life (house rule). For new
   work a project is one PR, `project/<KEY>` into its tranche, that lists its work packages; packages and
   tasks are commits or nested issues (owner decision 2026-12-31, ADR 0044); legacy in-flight lanes keep their branch.
4. **Implement** through coding jobs; the executor cannot merge.
5. **Verify**: CI-equivalent locally first (fmt, clippy `-D warnings`, the full suite), then the pipeline; betterleaks;
   the relevant eval/benchmark if the change touches a measured surface.
6. **Review**: an independent reviewer job; the reviewer cannot be the implementer.
7. **Merge gate**: a human (or an earned auto-merge policy) approves; red CI is a refusal, never a retry-until-green.
8. **Deploy and verify live**: rollout by image digest, `/health`, the slice's own acceptance check; a rollback plan
   exists before the deploy.
9. **Close**: the closure record links the PR, the pipeline, the deploy evidence and the acceptance.

**Dependency repos are in scope.** A dependency change is a development project against that repo, with the same
gates; the conveyor's own dependency bump is a linked project, not a side effect. A dependency is in scope only if its
own change protocol permits an agent project; **shared infrastructure** (cluster control plane, ingress, DNS,
registry) remains a human-run change, never a development project.

### 9.2 Operations — the platform perspective

The operations job family closes the loop on the substrate:

- **Incident** is a card type with `service`, `severity`, `detected_at`, `mitigated_at`, `resolved_at` and a link to
  the run/evidence. Detection is an alert/webhook/schedule; a person can also open one.
- **Runbook** is a published procedure whose steps are k8s/git actions with gates. The first runbooks: pod crash-loop,
  rollout stuck, dependency/DB down, certificate expiry, disk pressure, queue backlog, stale lease storm.
- **Read-first**: diagnose with read actions (pods, deployments, events, logs, metrics, Flux status, git/CI). Write
  actions (restart, scale, rollback, flag flip) are `ops:write`, dry-run first, approved under the tenant's
  configured policy (default human dual control), and audited. The full write set ships in v1; autonomy is a tenant
  configuration, not a reduced feature.
- **Least privilege**: the ops connector uses a namespace-scoped service account, never cluster-admin; the action
  registry declares every verb.
- **Postmortem** is a `governed_asset`; a systemic finding becomes a kata candidate; a one-off becomes a runbook
  improvement. Blameless, evidence-linked, due within the policy window.
- **The andon cord** (V1/fr) is an incident-class action: stop new runs for the tenant (global today; the scope model in D78 allows local scopes later), keep the record, alert
  the on-call; only a person releases it.

### 9.3 Guardrails — the system cannot grade its own homework

- A development project **cannot modify the gate set, approval policy, eval instrument or benchmark suite** that
  judges it. Those are changed by a separate architecture/governance project with a different approver set.
- A kata **cannot approve** its own adoption; a kata that changed the instrument is void for that measurement.
- The **merge gate** and the **deploy gate** are separate decisions; a green CI is evidence, not an approval.
- **Auto-merge is earned**, policy-scoped and revocable: the conditions (track record, revert count, path scope,
  reviewer requirement, expiry) are tenant configuration rows, not constants in code; one revert revokes it and opens
  a kata. The default is off; the database model, the UI and the code all read the policy, never a hard-coded number.
- **Rollback is mandatory** for deployable changes; a deploy without a tested rollback is refused.
- The **benchmark harness and eval versions are frozen per measurement** (V1 D24–D26); a change to an instrument
  creates a new version and voids its sign-offs.

### 9.4 The improvement loop, end to end

```
alert / failed run / eval delta / prompt finding / coach escalation
  → coach card (one interruption, closed remedy set)
  → if systemic: kata (six Gets, evidence, candidate)
  → development project (code) or procedure/prompt/knowledge change (config)
  → measurement (benchmark / eval / run outcome, held-out)
  → adoption gate (person; dual control)
  → production (new procedure/job/binding version)
  → monitoring + lesson
```

This is one loop, not four. The kata-executor's inputs are the prompt findings and eval deltas V1 already produces;
the coach's escalations are cards; the PM's closure record is evidence; the operations postmortem feeds it back.

**Prompt improvement closes on the same loop (ADR 0041).** a prompt finding is accepted by a
person and applied to a draft recipe version (`prompt_findings.apply`, any section), or a draft
candidate is authored with `prompt_recipes.update`; the candidate is measured as a prompt eval
subject (fact-bearing when the case supplies `prompt_facts`) and by a `prompt_climb` round whose
target may be the draft version; activation names the verified `eval_run_id` (and optional
`signoff_id`) evidence and, when `prompt_improvement.require_eval` is enabled, refuses without it.

---

## 10. Architecture and ownership

### 10.1 Ownership matrix — one record per fact

| Concern | System of record | Consumer |
|---|---|---|
| Industry, department, job, job release, knowledge layers/kinds, packs, decision policies and their tenant refinements, laya inference config, model providers, tool grants, channels, conversations/turns | **`conveyor`** | jobs execute on it; humans and the agent front end |
| Tool estate: tool/toolkit versions, tool bindings, credential profiles, the `tool_call` ledger (§11) | **`conveyor`** | conveyor jobs through the broker; humans |
| Tool backends: the coding fleet, the kag-era services, the w2v fleet and `video-compiler`, AHTAPol services, k8s/git APIs | each service / the cluster | the conveyor broker only (§11.3) |
| Programme, project, WBS, board/list/card, run, approval, meeting forums and typed positions, procedure, capability, requirements/principles/ADRs, architecture artefacts and contracts, compliance reviews and waivers, maturity and skills assessments, evidence, evals/benchmark, inference ledger, decision options/policies, job bindings | **`conveyor`** | humans; the agent front end over `/mcp` |
| Documents/bytes | conveyor `document` + **MinIO**, written by the conveyor's own storage adapter under tenant-separated prefixes (§11.10) | all |
| Domain knowledge bytes/embeddings | `strata_rag` / `strata_ingest` | conveyor |
| Models/inference | `inference-router` for text; `mlx-api`/`modality-gateway` for media; laya on the DGX host | conveyor |
| Charging and entitlement: cost rollups, plans, licences | `licenses`, `billing_service`; the conveyor's metering read models are computed from its own ledgers | conveyor |
| Git/CI execution | the `coding-*` fleet, through the conveyor broker's coding toolkit (§11) | development jobs |
| Kubernetes | the cluster, through the ops toolkit (§11.2) | operations jobs |
| The agent platform's own conversations, cases, journeys and its autonomy configuration | **`agent`** (its product, outside the conveyor's model) | its own users and channels |

**The conveyor owns every decision it evaluates.** Its `decision` rows cover work routing, gates and the internal
agent's per-step choices; there is no second decision store for conveyor jobs. The agent platform's own runtime
decisions are its product and never enter the conveyor's model.

**The join is internal.** `job_binding` references the conveyor's own `job_catalogue`, `job_release`, `capability`
and `procedure` rows; `release_hash` pins the immutable release. There is no imported manifest and no live copy of
another system's data.

**Channels.** The conveyor's web/Telegram/MCP channels are the **work and approval** surfaces (cards, runs, gates,
task input requests). The agent platform is a conversation front end over MCP with its own autonomy configuration; a
conversation that needs internal work opens a card across the MCP seam. Customer care is not conveyor work (D48).

### 10.2 Seams and contracts

| Seam | Contract |
|---|---|
| agent → conveyor | MCP `/mcp`, licence bearer, MCP tasks (V1 D19/D21); the agent front end acts as a user; tool names carry `_meta.operation`; a task start names the `job_binding_id`; the tool surface is versioned like an external API (V1 R11) |
| conveyor → agent | **no call.** The agent front end may present approvals and questions with its own autonomy configuration; the conveyor records the decision and `decided_by_kind`/`via`. An agent outage does not stop any conveyor run |
| conveyor → laya | `POST /v1/systemone`, 1500 ms default / 3 s hard budget; fail policy per decision policy |
| conveyor → inference-router | V1 D23: `inference_call` ledger, prompt identity, cache classes |
| conveyor → strata | `knowledge.query` over pinned `leaf_ids`; `ingest.*` for authoring and SOP/RDF/process-document intake; `memory.consolidate` writes one digest per card; `strata` is never the system of record |
| conveyor → coding | the coding toolkit through the broker (§11.3): operations imported from the coding gateway's `openapi.json`; timeout/breaker; normalised result |
| conveyor → k8s | the ops toolkit through the broker: namespace-scoped service account; read/write verbs declared as tools with effect classes (§11.4) |
| conveyor → tool backends | the broker (§11.3): registered destination alias, sealed credential profile, closed input schema, effect class, one `tool_call` row. No caller-supplied URL at call time; no runtime dependency on `nonagenticai_mcp_server` (§11.7) |
| conveyor → MinIO | the storage adapter: S3 API to tenant-prefixed keys, server-side encryption, content hash, size cap; bucket administration is never a job action (§11.10) |
| any → human | approval — including a meeting agenda item with its decision window — from the web meeting room, Telegram, an MCP task input request, or the agent front end under its own autonomy configuration |

**How a meta-job actually runs.** The job is a conveyor release; its internal agent executes a PDDL step from a
prompt compiled from the four sources of §4.5, and its turn opens or advances a **card**. The unit of work is the
card/run, not the turn: a turn can end, the worker can restart, and the card remains with its owner, state and
evidence. The conveyor records the run, every decision and every model call; the agent front end, if it presented
the conversation, records only its own turns.

### 10.3 Data model additions (proposed; refined in slice plans)

| Table | Purpose | Notes |
|---|---|---|
| `industry` / `department` | the organisation spine | ordered departments; a job in one industry |
| `job_catalogue` | the position: key, placement, status | the conveyor's own job table; not V1's durable `job` queue |
| `job_release` | the immutable compiled release | content hash, snapshot, status; a change is a new release |
| `job_binding` | the join of a position to its release/capability/procedure/executor | tenant-scoped, versioned; immutable `release_snapshot` + `release_hash`; `executor_kind` is to be extensible (D61, T0) |
| `approval_policy` | per-gate approvals | required decisions, approver kinds, expiry, autonomy conditions; default human |
| `wbs_node` | phase/deliverable/work package/milestone tree | `card_id` nullable; WSJF inputs; acceptance; a `work_package` node's acceptance is the card's §5.8 spec |
| `project_baseline` | frozen, approved scope/schedule/cost | immutable; change requests reference it |
| `programme_cadence` | PI/sprint/demo/retro/refinement | state machine; materialises cards |
| `programme_tranche` | the unit the programme manages and reviews together | number, state, entry/exit criteria, baseline ref, review date; the review is an approval |
| `programme_baseline` | the management, governance and boundary baselines | `kind` CHECK; immutable; a tranche is managed against a version |
| `project_register_item` | risk/issue/assumption/dependency/benefit/change | one generic register, six kinds; a benefit row indexes its profile |
| `benefit_profile` | the measurable improvement behind a benefit row | six field groups (§8.3): purpose, performance, cost, conditions, uncertainty, responsibility; baseline, target and method are mandatory |
| `benefit_link` | the benefits-map edges | `output → capability → operational outcome → benefit/disbenefit → strategic objective`; also the dependency that puts a benefit at risk |
| `benefit_transition` | the realization record per benefit | baseline measured, readiness, enact, post-transition measurement, legacy retirement, post-closure owner |
| `stakeholder_profile` | stakeholder concerns, influence, interest, exposure, support and engagement target | programme- or project-scoped; trends over time |
| `architecture_artifact` | the typed architecture artefact (§8.1) | common metadata + `type ∈ catalog\|matrix\|diagram`, `phase_code`, `plateau ∈ psa\|hld\|sd`; versioned and superseded, never edited in place once approved |
| `architecture_artifact_entry` | a catalog item or a matrix cell | `axis_a`, `axis_b`, `value`; a catalog uses one axis, a matrix two |
| `architecture_artifact_link` | artefact-to-artefact edges | `derivation \| realization \| reuse \| dependency`; the repository's trace |
| `artifact_type` | the seeded artefact standard | type, phase, plateau, mandatory flag; the tenant's profile filters it |
| `adm_profile` | the tailored ADM | phase set, mandatory artefact types per phase and plateau, contract kinds |
| `architecture_contract` | SAW, delivery contract, statement of intent, request for architecture work | `kind`, `phase_code`, version; a change re-opens its gate; the approved body is immutable |
| `architecture_compliance_review` | one typed verdict per delivery project | the six §8.1 levels, findings and evidence refs |
| `architecture_waiver` | a time-boxed accepted deviation | accepting owner, reason, cost/risk, reassessment date |
| `governance_body` | the Architecture Board and other decision forums | membership, charter, commissioning authority, decision limits, and its standing `meeting_type` |
| `meeting_type` | the forum policy (§6.8) | required participation by department/position, quorum, decision rule, evidence minimum, decision window, allowed outcomes; tenant-scoped and versioned; who may convene is an authority row |
| `meeting` | one convened instance | `card_id`, convener, `meeting_type` version, window; one live instance per cadence slot |
| `meeting_agenda_item` | one item: the resolved object, participating departments, evidence, typed outcome | an item that decides requires evidence (`422 item_evidence_missing`) and names exactly one `approval` |
| `meeting_attendance` | participant, seat role, department, invitation/response state | human seats are `app_user`; job seats are `job_binding`; delegation only where the type allows it |
| `meeting_position` | one participant's typed stance per item, with conditions and an optional commitment | one live position per participant per item; immutable once the item closes |
| `architecture_maturity` | the capability assessment | nine dimensions, score 0–5, stage, date, evidence |
| `architecture_skill_assessment` | the Skills Framework assessment | seven categories, role/`job_key`, proficiency, date |
| `decision` | one L1 decision | probabilities, confidence, policy, latency, input hash |
| `decision_option` | options for a choice/score question | authored, versioned |
| `decision_policy` | thresholds, fail policy, action | per decision kind/gate |
| `lesson` | organisational memory proposal | evidence refs, independent count, review state |
| `project_dependency` | project-level dependency edges | `blocks \| needs \| supersedes \| informs`; a cycle is refused |
| `decision_policy_refinement` | tenant per-case decision config | threshold/rule override, fail action, optional laya config; versioned |
| `laya_inference_config` | tenant-scoped laya inference | `model_ref`, `params`, `timeout_ms`; optional per-case override |

Reused, not created: `programme` (extended with `shared_config`), `project`, `card`, `run`, `approval`, `governed_asset` (extend `kind` to
`charter | closure | postmortem | sop_source | mandate | programme_brief | blueprint | business_case |
refined_vision | benefits_strategy | benefits_realization_plan | projects_dossier | minutes`; a programme-level asset is attached
to the programme-definition project; the architecture contract has its own table so a phase gate never depends on a
generic asset row), `trace_link`, `event`, `job`, `audit_event`,
`inference_call`, `eval*`, `benchmark*`; `procedure`/`procedure_step` extend with PDDL action text and the
`knowledge_pack_ref` the procedure pins. New
columns only where unavoidable: `card.job_binding_id`, `card.wbs_node_id`, `run.job_binding_id`/`release_hash`,
`project.project_type_code` (exists). The tool tables (`tool`, `toolkit`, `tool_binding`, `tool_call`) are specified
in §11.8.

**Added by §4.7 (T20):** `position`, `position_authority`, `position_delegation`, `raci_assignment`,
`collaboration_request`, `message_thread`. `message` (S06) gains nullable `from_position_id`, `to_position_id`,
`thread_id` and `intent`; `thread_id` is the sole message→thread link, and `meta` already carries free-form refs, so no
`refs` column is added. `message_thread` records `resolution_kind ∈ card|approval`, `resolution_id`,
`resolved_by_position_id`, `resolved_at`. The four views —
`chain_of_command`, `position_queue`, `working_set`, `team_queue` — are computed, never stored; their membership is
defined in §4.7. `development_project.implementer_id` stays as the project-scoped instance of the `R ≠ A` rule rather
than a second rule. A seat is addressable when it has a holder or a binding; vacant is `holder_user_id IS NULL AND
binding_id IS NULL`.

### 10.4 Action families

| Family | Examples |
|---|---|
| programme/plan | `programmes.*`, `programme_config.*`, `governed_assets.compose\|submit\|approve` (the MSP artefacts), `tranches.*`, `tranches.review`, `project_dependencies.*`, `cadences.*`, `wbs.*`, `baselines.*`, `registers.*` |
| board | `cards.spec_get\|spec_put` — the §5.8 work-package spec — with the V1 board actions (`cards.*`, `boards.*`) |
| benefits | `benefits.list\|get\|create\|update\|retire`, `benefits.link\|unlink`, `benefits.baseline\|transition\|measure\|close` |
| architecture | `architecture.artifacts_list\|get\|entries\|links\|create\|update\|approve\|supersede\|link`, `architecture.repository_search` (reuse), `architecture.contracts_request\|get\|list\|approve\|supersede`, `architecture.phases_advance`, `architecture.reviews_record\|waive`, `architecture.board_open\|get\|decide`, `architecture.maturity_assess\|plan`, `architecture.skills_assess`, `architecture.profile_get\|tailor` — the action macro requires exactly one dot, so the family is `architecture.<noun>_<verb>`; the Board is a `governance_body` row, opened by `board_open`, read by `board_get` and decided by `board_decide` |
| organisation | `industries.*`, `departments.*`, `jobs.create\|update\|release\|retire`, `job_releases.publish\|retire`, `job_bindings.create\|retire\|list` |
| positions | `positions.create\|update\|close\|get\|list\|chart\|chain\|escalate_for\|delegate\|revoke_delegation` — `chart` returns the whole graph at one scope (§4.7's four projections from one read), `chain` the `chain_of_command` path, `escalate_for` the resolved seat or `409 no_authority_in_chain` |
| authority | `authority.grant\|revoke\|list\|resolve` reads and sets `position_authority` — a grant may withhold the meta-role default and may never add to it (§4.7) |
| raci | `raci.assign\|revoke\|list\|matrix` enforces the one-`A` and `R ≠ A` rules (§4.7) |
| collaboration | `collaboration.request\|answer\|list` (the structured layer: consultation, review, handoff, co-assignment) |
| messages | `messages.open_thread\|post\|list\|resolve` (a note is attached to a subject and never moves a card) |
| queues | `queues.position\|queues.working_set\|queues.team` (the shared surface, computed over `card`, `run` and `lease` — never stored) |
| procedures | `procedures.create\|update\|publish\|retire`, `procedures.ingest_sop\|ingest_process\|ingest_rdf\|validate\|review_source`, `capabilities.design\|publish` |
| authoring | `authoring.intake\|draft\|review\|publish`, `authoring.assets` |
| approvals | `approval_policies.list\|get\|set`, `approvals.request\|decide\|escalate` |
| meetings | `meetings.schedule\|open\|invite\|respond\|agenda_add\|position\|defer\|close_item\|close\|minutes_publish\|list\|get` — `close_item` writes one `approval_decision` row per qualifying seat on the linked approval (`via='meeting'`) and derives the item outcome by the type's rule; `meeting_position` is the rationale and commitment record, never a decision, so there is no second decision store. `architecture.board_open\|get\|decide` compose `meetings.open\|get\|close_item` for the Board's standing meeting — `decide` closes one Board agenda item and adds no decision path (§8.1) |
| decision | `ladder.record\|evaluate\|list\|apply_draft` (the ladder's verbs; a human answer is `approvals.decide` and an escalation opens an approval, not a ladder action), `decision_options.*`, `decision_policies.*`, `refinements.publish\|list`, `laya_configs.*`. ⚠️ `decisions.*` is the **ADR family** (`governance/assets.rs`); the ladder does not reuse it, so the §7 record and an ADR cannot be confused |
| PM | `pm.charter`, `pm.plan`, `pm.baseline`, `pm.close` |
| coach | `coach.interrupt`, `coach.triage`, `coach.remedy`, `coach.escalate` |
| kata | `kata.open\|observe\|analyse\|hypothesise\|propose\|measure\|standardise\|sustain\|adopt\|stretch\|propagate\|close\|list`, `kata.get` |
| development | `dev.open\|implement\|verify\|merge\|release\|rollback` (composes coding/git/CI actions) |
| operations | `ops.incident\|triage\|mitigate\|resolve\|postmortem`, `ops.k8s_*`, `ops.git_*`, `ops.host_*` (§10.4.1) |
| analysis | `analyse.site`, `analyse.app`, `analyse.video`, `analyse.brand`, `analyse.content`, `analyse.report`, `analyse.assess`, `analyse.extract_frames`, `analyse.inspect` (the last three arrived with the M5T delivery, #1725) |
| production | `produce.brief`, `produce.script`, `produce.asset`, `produce.speech`, `produce.render`, `produce.still`, `produce.deck`, `produce.qc`, `produce.publish_youtube` |
| studio | `studio.project_create`, `studio.project_get`, `studio.timeline_create`, `studio.timeline_get` (W1) and the family the M5V design declares (§5.2 of `docs/plans/merqi/M5V/video-editor-design.md`): `studio.timeline_apply`, `studio.timeline_revert`, `studio.timeline_revisions`, `studio.timeline_restore`, `studio.media_import`, `studio.media_list`, `studio.media_generate`, `studio.preview_render`, `studio.render_start`, `studio.render_status`, `studio.render_finalize`, `studio.caption_transcribe`, `studio.caption_update`, `studio.propose`, `studio.proposal_decide`, `studio.presence_report`, `studio.presence_list`, and the three per-clip operations (`studio.clip_regenerate`, `studio.clip_renarrate`, `studio.clip_voiceover`, #2418) |
| tools | `tools.list\|get\|probe\|call\|publish\|retire`, `toolkits.import_openapi\|publish\|list`, `tool_bindings.create\|update\|retire`, `tool_calls.list`, `tool_authoring.draft\|validate\|test\|review` (§11.8) |
| memory | `memory.remember\|recall\|records_list\|record_get\|record_supersede\|record_exclude\|record_expire\|digest_rebuild`, `lessons.propose\|review\|promote\|list\|get` |
| metrics | `metrics.flow`, `metrics.job`, `metrics.usage`, `metrics.programme`, `metrics.maturity`, `metrics.reconcile`, `metrics.threshold_get`, `metrics.threshold_update` (the metering levels, the billing reconciliation and the C0–C5 threshold configuration, D50/D52) |

Every action is an `ActionSpec` (V1 §5.5): one declaration → HTTP + MCP + OpenAPI + generated client.

#### 10.4.1 Two boundaries this table must not blur

**`analyse.*` is not `metrics.*`.** `analyse` measures **the thing we were asked to look at** — a site, an
application, a video, a brand's presence, a piece of content — and its result is **evidence** for a gate or a
QC phase (§5.2.1). `metrics` and the eval slices (S17–S20) measure **this system's own process quality**: flow,
quality, cost, governance, and scored evaluations of our runs. A capability that scores our work belongs to
`metrics`/evals; a capability that scores the subject of the project belongs to `analyse`. Building the second
inside the first is the double-build this paragraph exists to prevent.

**`ops.host_*` is a different credential class from `ops.k8s_*`.** The cluster operations reach a namespaced
API server under a service account. A host operation reaches a bare-metal machine and can restart anything on
it. The family is declared here so a procedure can name the intent; the mechanism is T7's, and it is fixed to
these constraints rather than left open:

1. a **host registry** row names an addressable host and its role — a job never supplies a destination;
2. a **per-host agent** holds the host credential; the conveyor pod holds none, mirroring the broker's rule
   for tool destinations (§11.3);
3. the agent answers a **forced-command** verb set, so a compromised conveyor cannot ask for an arbitrary
   command;
4. `destructive` effect applies in full — approval, dry run and dual control (§11.4).

Until T7 lands that mechanism, `ops.host_*` operations do not exist and a procedure must not claim them.

### 10.5 UI additions

**The real UI is the app.** Every V2 destination is a route in `apps/web` — one Leptos CSR/WASM
application served by the same binary on the same port (8930). The design pack in `docs/design/`
remains two things and only two: the **public programme site** served at `/design/` from the same
image, and the **reviewed design reference** whose pages (`studio.html`, `v2.js`, `game.html`) are
evidence of intent. `game.html` is the seeded mock game, the design-reference demo of the §10.5.11
Walk client; it reads no API and renders no live row. A page in the pack is never the implementation
of a destination, and no production screen
renders a fixture row (D64). The V1 routes stand (Today, boards, cockpit, runs, approvals,
procedures, requirements, models, evals, usage, settings, search, copilot, platform); V2 adds the
destinations below and rehomes the operator navigation around them.

| Destination | Route (app) | Screens | Owning slice | Spec |
|---|---|---|---|---|
| **Organisation** | `/organisation` | departments/jobs, the job catalogue + release, bindings, the authority matrix, approval policies, decision-policy refinements, laya config, job performance and metering | T0, T2 | `organisation.spec.ts` |
| **Procedures** | `/procedures` (V1: `/build/processes`, `/build/process-map`) | capability → procedure → step, SOP intake (single/batch), RDF/OWL and BPMN/Visio/draw.io intake, the PDDL step workspace, the knowledge-pack pairing, the process map, publish | T16 | `procedures.spec.ts` |
| **Authoring** | `/authoring` | intake queue (chat + documents), asset draft catalogue, review/publish, asset dependency status | T17 | `authoring.spec.ts` |
| **Portfolio** | `/portfolio`, `/portfolio/:programme_id` | the tenant's portfolios, each with its programmes and solo projects, the in-flight set, programme shared config + dependency graph, WSJF backlog, cadence, capacity, per-project metering; the L1/L2 delivery view | T1, T10 | `portfolio.spec.ts` |
| **Meetings** | `/meetings`, `/meetings/:id` | my invitations and seats; the meeting room (agenda with pre-reads and evidence, participants by department and seat, live positions and the rule's outcome); the asynchronous decision queue; minutes and action items; forum history, decision latency and meeting load | T19 | `meetings.spec.ts` |
| **Programme** | `/programme` | mandate, brief, blueprint and business case; benefit profiles and the benefits map; projects dossier; tranches and end-of-tranche reviews; stakeholder profiles; transition and realised benefits | T10 | `programme.spec.ts` |
| **Architecture** | `/design/adm` | Preliminary capability, ADM phases A–H with their artefact sets and contracts, the artefact repository, compliance reviews and waivers, the Statement of Architecture Work and the Request for Architecture Work | T9 | `adm.spec.ts` |
| **Documents** | `/documents` | the tenant's documents and outputs: the filterable list, compose and upload, the detail with its Markdown body, the revision history and the publish window | S09 | `documents.spec.ts` |
| **Plan** | `/plan` (V1: `/boards`) | WBS, baseline vs forecast, registers, change control, each work package's §5.8 spec; the Boards tab joins the project's GitHub issues | T1 | `plan.spec.ts` |
| **Execution** | `/execution` | the tenant's runs and the run inspector (provenance, executor kind, job binding and release pin, steps, gates, inputs and run tree) at `apps/web/src/screens/execution.rs`; the tool-call ledger panel stays owned by T13 | T18 | `execution.spec.ts` |
| **Improve** | `/improve` (V1: `/evals/improvement`) | coach triage, the kata queue and six Gets, lessons, adoption | T4, T5 | `improve.spec.ts` |
| **Operations** | `/operations` | incidents, on-call, runbooks, dry-run and gated writes, postmortems, andon | T7 | `operations.spec.ts` |
| **Tools** | `/tools` | toolkit versions, bindings and grants, effect ceilings, the call ledger, probes, BYO, authoring, the MinIO adapter, credential profiles | T13–T15 | `tools.spec.ts` |
| **Content studio** | `/studio` | the content tool bench: speech, transcription, unauthenticated browser recording, site redesign (when the M5T estate lands), deck rendering and the media executor monitor, each with its real artefact | T15 | `studio.spec.ts` |
| **Canvas and chat rail** | `/copilot` | the shell: the middle canvas renders the current destination, or the active conversation's hydrating A2UI surface with a "back to destination" control (`/copilot` is the canvas home); the persistent right chat rail carries the subject-bound conversation (list, recipient, turns, composer, proposals), a drawer at ≤1100px | T18 | `surface.spec.ts` |
| **Repository connect** | `/repositories` | repository connect and manage, the project link and the repository's probe state (`apps/web/src/screens/repositories.rs`) | T18 (#3179) | `repositories.spec.ts` |
| **Development project** | `/development` | development-project charter, ordered steps, review/merge/deploy gates, close and rollback (`apps/web/src/screens/development.rs`) | T18 (#3179) | `development.spec.ts` |
| **Issue backlog** | `/issues` | the live issue registry backlog joined to its project and development unit (`apps/web/src/screens/issues.rs`) | T18 (#3179) | `issues.spec.ts` |

The route cell is the measurement contract: the first path is the V2 route, a `V1:` path is the
ancestor it extends. `scripts/build-v2-coverage.py` reads this table, `apps/web/src/app.rs` and
`apps/web/e2e/*.spec.ts`; a destination is `exists` only when its V2 route **and** its named spec
exist. The mock's page is cited as design reference, never as implementation evidence (D65).

#### 10.5.1 Shell and route model

One `Router` in `apps/web/src/app.rs`, one sidebar, one top bar. The nav groups are the mock's,
trimmed to the destinations that exist: **Portfolio & plan** (Today, Portfolio, Meetings,
Programme, Projects, Outputs, Plan, Validation, Execution, Decisions, Runs), **Organisation** (Organisation,
Org chart, RACI, Jobs, Agents, Tools, Project types), **Procedures & authoring** (Procedures, Capabilities,
Authoring, Content studio), **Govern & design** (Assurance, Requirements, Principles, Models, Architecture
capability, System architecture, Documents), **Knowledge & memory** (Knowledge design, Sources,
Memory), **Measure & improve** (Improve, Evals, Benchmarks, Hillclimb, Usage, Metering),
**Operations**. A nav item appears only when the signed-in principal holds the scope for at least
one of its actions or read routes; the existing `has_action` gate is the rule, not a role name.
The tenant switcher, command palette, theme control and profile sit in the top bar. A deep link to
a destination the principal cannot read is a sign-in or permission gate, not an empty page.

**The org-chart destinations (§4.7).** `/organisation/chart` is one destination with a scope switcher — whole
organisation, programme, project, work package — because the four charts are one read of one graph, and a route per
scope would let them diverge. The chart is a DOM tree: a node is a button, and its ancestors and their authority are
a list beside it, so no capability exists only in the drawing. `/organisation/raci` is the assignment matrix: a row is
a subject of §4.7, a cell is a position, and a second `A` on a subject is refused in the form with the server's own
`409 accountable_exists`. `/organisation/positions/:id` is one seat — its chain, its delegated authorities with their
expiry, and the resolved escalation per decision class — so a chart node is a URL and the escalation path is
linkable.

**The shell canvas and chat rail (§6.9).** The shell holds three regions: the left nav, the **canvas** in
the middle and the persistent **chat rail** on the right. The canvas renders the current destination, or —
when the active conversation's latest turn carries a surface — the hydrated A2UI surface with a "back to
destination" control; `/copilot` is the canvas home for starting or selecting a conversation. The chat rail
is bound to the subject on the route (project, programme, meeting, card or approval) and carries the
conversation list, recipient, turns, composer and proposals. The rail preselects the default recipient
manager by subject (the user may override it) and offers an "Ask via board" control whose queued question
answers through the `conversation:{id}` stream (§6.9). The rail is persistent at desktop width, a
toggleable drawer at ≤1100px, and at ≤900px the single-column rules hold; the 390px and 200% zoom rules are
unchanged (§10.5.6).

#### 10.5.2 Destination contracts

Every destination is a contract, not a page. It names its route(s), its screen module, its read
path (literal `GET`s or read actions), its write path (`POST /api/actions/{name}/invocations`),
the permission scope each control needs, its empty/partial/error/denied states, and its Playwright
spec. The action families are §10.4's; the UI adds none. A destination whose owning slice is not
built renders **not yet live**, names the missing action or slice, and keeps its route so the deep
link is honest. Authoring is a contract of five actions: `authoring.assets` reads the catalogue and
`authoring.intake|draft|review|publish` write the brief, the draft, the reviewed decision and the
release. Its intake queue is the catalogue grouped by the intake each draft cites — the family
exposes the intake write-only, so a recorded brief is not a read a screen may show — and §5.7's
dependency order is refused when the draft is attempted, not at publish. The board remains the work surface and the execution canvas remains the run
surface; the run inspector keeps the provenance pattern (every stage's input → output is
inspectable), gains the tools panel (tool version, credential alias, returned evidence) and drills
to step and tool call (D52). The tools panel is T13's ledger (`tool_calls.list`); until that
action exists the inspector names the gap and carries the step's input, output and judge. Metering
panels appear on Portfolio, Organisation and Measure.

#### 10.5.3 States and the no-fixture rule

Loading, empty, partial, denied and error are states of the **server's** rows. `apps/web` carries
no fixture array; a screen with no data says what would create it, which slice owns it and which
action is missing. A client-side refusal (403/404/409/422) is surfaced with its action code and
the server's message; a toast never claims a success the server did not return. A mock page is
design evidence; a fixture value that reaches a production screen is a defect, not a demo.

#### 10.5.4 Writes, approvals and gates

Writes are action invocations; reads are literal `GET`s. Requests carry the bearer, the tenant,
`If-Match` on an update, `Idempotency-Key` on a create, and the approval id on a gated decision.
The UI never decides an approval on the user's behalf: dual control is the server's refusal, shown
with the missing second approver, and the signed-in principal is the deciding human. After a write
the screen refetches the read model; there is no optimistic mutation. A disabled gate names the
server's reason (missing artefact, stale binding, unpublished pack); the UI does not pre-empt a
gate with a rule of its own.

#### 10.5.5 Read models, pagination and live updates

Lists use the action's `next_cursor`; a table pages rather than silently truncating. SSE topics
(board, card, run, approval) drive live updates where they exist; a screen without a topic polls
explicitly and says so. The published snapshot (`docs/design/data/*.json`) is the public pack's
source; it is not the app's source. A screen's data load is cancellable on navigation.

#### 10.5.6 Design system, accessibility and responsive

The app's single stylesheet and its tokens are the design system; the mock's CSS is a reference,
not a dependency. Focus is visible and returned after a dialog; tables and dialogs are keyboard
operable; contrast meets WCAG 2.2 AA; reduced motion is honoured; a skip link precedes the shell;
the mobile layout keeps a 16px gutter and never scrolls horizontally as a page.

The shell canvas and right chat rail follow the same rules. The rail is persistent at desktop width and a
drawer at ≤1100px; at ≤900px the existing single-column rules hold for the rail and the canvas. The 390px
and 200% zoom rules are unchanged — a 16px gutter and no horizontal page scroll — and the skip link still
precedes the shell and reaches the canvas.

#### 10.5.7 Performance

The WASM bundle stays within the budget the web workflow measures; tables virtualise above 200
rows; a screen makes one load request plus its SSE stream, not one request per row; a route's
work is abandoned on navigation. The binary, port and Postgres are unchanged (§10.6).

#### 10.5.8 Verification

One Playwright spec per destination, asserting empty, error, happy and one refusal; `web.yml` runs
the suite on `apps/web/**` and is the browser gate. The design-pack checks are separate and do not
stand in for the browser suite. A screen ships with its spec or it does not ship. The V2 coverage
record is the programme's measure of the real routes; the PR's `web.yml` is the proof they work.

#### 10.5.9 The delivery view

The work model is drawn at four levels from one read model: **L1** the portfolio Gantt of
programmes and standalone change initiatives, **L2** a programme's projects grouped by tranche with
the benefit and capability rails, **L3** a project's Gantt of its root work packages beside its
kanban of work packages and loose cards, and **L4** a work package's own board
(`/projects/:project_id/wp/:card_id`), with its §5.8 story, Gherkin scenarios, INVEST rows and derived DoD. L4 also renders the work package's **architecture artefacts** by type: a package whose `artefact` is a standard diagram key names its type card, a diagram artefact is drawn from its own entries with the type, phase, plateau and recorded viewpoint in its caption, and the Artefact repository counts the standard's diagram types (with the untyped count) and names the three notations — ArchiMate 3.2, UML 2.5.1 and BPMN 2.0. An unrecorded notation or an unlinked document is stated as unrecorded, never guessed. A bar is **actuals** —
first observed card or run activity to completion, or to the snapshot time while in flight — and a
planned window is a dashed track only when the project records both dates; a row with no dated
activity says so. Spend is the ledger's tokens plus the pinned commercial price; an unpriced row
renders `—*` with its count, never `$0`. The public boundary is the tenant; the app shows
the signed-in tenant's rows. The read model is the same derived `work`/`measure`/programme sections
the public site publishes, exposed through the owning slices' read actions.

Progress is **derived, never authored**. The snapshot publishes `work.progress`: one entry per
portfolio, programme, tranche, project and card, each carrying integer `done`/`total`/`state`
counts, `execution` counts (`queued`, `running`, `succeeded`, `failed`, `cancelled`),
`scenarios.evidenced`/`scenarios.total`, and `unproven`/`inconsistent` counts. A project counts its
**root** work packages only, so a parent and its children are never both counted; the tranche,
programme and portfolio sum the projects beneath them. A leaf is done when its lane is done **and**
its §5.8 DoD is fully evidenced; a done lane whose DoD is not evidenced is `done_unproven` and a
done parent with an unfinished child is `inconsistent` — neither is counted done. Runs are
execution evidence, never completion: a succeeded run closes nothing. A level with no root work
package carries `state: "empty"` and renders as "no work packages", never as 0% or 100%. The
studio, the mock game and every later client read these counts; a client that predates the field
may compute a child-aware fallback, but no client authors a percentage.

#### 10.5.10 What is not claimed

No SSR, no second router, no mobile application, no design tool and no retirement of the design
pack. A PR does not invent a live tenant row; the app does not add a table or an action of its own.
Where a backend capability is absent the destination says so and waits, typed, on its owning slice.

#### 10.5.11 The Walk client

A second client, the **Gemba Walk**, is authorised as a candidate primary UI (D67): a static
application served at **`https://game.nonagentic.ai/`** from the same image and service as the API,
reading and writing only through the read routes and the action registry this section defines (where
no literal `GET` exists, the app's own action invocation is the read contract — `programmes.list` is
one). The game host is a hard boundary: it serves the walk tree, `/config.json` and the API, never
the operator app, `/design` or `/mcp`; the operator origin's `/walk/*` redirects to it (D68, ADR
0024). It adds no table, action, event or port; it renders the same honest states and the same
**not yet live** gate, and it renders no fixture. It is not a §10.5 destination and is not measured by the V2 coverage record (D65); its
parity is measured by `scripts/build-walk-coverage.py` and published by the walk workflow to the
rolling `walk-live` ref (`docs/evidence/walk-coverage.json` inside it), specified by
`docs/design/GEMBA-WALK-SPEC.md` and
`docs/plans/GEMBA-WALK.md`. `apps/web` remains the normative UI until the owner accepts the parity
gate; only then may the walk become primary and the app be frozen and retired. The world-renderer
choice is ADR 0022.

### 10.6 Deployment and scale

- Same binary, same Postgres, same namespace, **no new port** (8930). New tables/actions only.
- Durable jobs scale by worker replicas; each run is bounded by its budget; the queue uses `FOR UPDATE SKIP LOCKED`
  (V1).
- A thousand jobs is a thousand catalogue rows and bindings, not a thousand processes. A thousand cards is one
  board with pagination and SSE topics. WIP limits and budgets are the pressure valves.
- The tool broker is in-process: no sidecar, no new port. Outbound calls use registered destination aliases, the
  storage adapter (MinIO) and the cluster's egress policy; the broker holds no model and stores no tool bodies.
- The Redis bus from V1 §5.6 is adopted for the event bus (`crates/bus`, the outbox relay and the worker's
  consumer): a nudge, never the record — Postgres remains the only system of record — and no additional
  datastore. No model hosted. The one internal agent loop (V1 S13 `agent.run`, configured by S15's
  `capability_agent`) is the only runtime; the `Executor` seam is a T0 deliverable (D61) that will make the
  kind extensible, and an external runtime remains an explicit non-goal until D61's four conditions hold.

---

## 11. The tool estate

**The claim.** A job is only as capable as what it may call. V2 makes the tool estate a first-class, versioned,
governed surface: every cluster service that offers a typed operation is a **tool**, tools are published in immutable
**toolkit** versions, a job's access is a **binding** with an effect ceiling, and every call is a **ledgered row**.
The conveyor owns the catalogue, the broker and the ledger. It does not route through `nonagenticai_mcp_server`
(D44), and it does not reach a backend by an ad-hoc HTTP call from a procedure or an agent.

### 11.1 Definitions — five things, one owner each

| Term | Meaning | Not to be confused with |
|---|---|---|
| **Tool** | one callable operation `<service>.<operation>`: closed input schema, output schema, effect class, idempotency, timeout, redaction, destination alias | a conveyor action (the conveyor's own op) |
| **Toolkit** | an immutable, versioned bundle of one service's tools + auth adapter + licence app + destination | a repo, a package |
| **Tool binding** | tenant-scoped grant of pinned toolkit versions to a job binding or a run, narrowed by effect ceiling, rate and credential alias | the release's tool grant |
| **Tool grant** | the release's operation allowlist (`op`, `variant`, `max_side_effect`, `enabled`) and per-call tool gate | the conveyor binding (tool existence + credential) |
| **Tool call** | one audited invocation: run/step, tool version, input hash, status, latency, bytes, cost | `action_invocation` |

**AP-11 applied: one owner, two rows.** The release's grant names the operations the job may use (inside the release
hash); the binding pins the toolkit versions and the credential alias. Both are conveyor rows; the release never
carries tool content, and the binding never widens the grant.

### 11.2 The estate — what exists today (measured 2026-11-11)

| Service (destination) | What it gives a job | Status | First job family |
|---|---|---|---|
| **coding fleet** — `coding.example.com`: gateway, analysis, containers, github, jobs, realtime, repo-jobs, security, test-runs, testing, ai | repository provisioning, dependency graph, verified writes, tests, security audit, PRs | live | delivery, verification, development projects |
| `strata_rag` | pinned-leaf retrieval (`knowledge.query`), routed RAG | live | every job |
| `strata_ingest` | files/URLs → markdown; ingestion | live | knowledge, AHTAPol acquisition |
| `webscraper` :9119 | four-backend scraping (Playwright, curl_cffi, Scrapy, httpx) → Markdown/JSON | live | research, SOP ingestion |
| `media_discovery` :8809 | federated media search, transcripts, quality scoring | live | media production |
| `scientific_processor` :8808 | meta-analysis, survival fitting, verification/trust scoring, sandboxed analysis | deployed; scaled to 0 today (measured 2026-11-11) — a binding needs a scale-up and a green probe | AHTAPol evidence |
| `lean4_prover` :8812 (the media host) | Lean 4 typecheck/elaborate/prove over REST | live | verification, SOP formal checks |
| `evidence_review` :8810 | protocol-locked PRISMA screening, blinded review, adjudication, inclusion export | built; not deployed | AHTAPol screening |
| `w2v-orchestrator` :6300 + stage fleet (analysis, content, slide, tts-gateway, video-production, video-analyzer, app-inspector, bdd-playwright, youtube-upload, frontend-test-runner, html-render; external asr/tts/image-gen on the media host) | deliverable runs and stage capabilities; rendered artifacts | live; **migration target — rewritten in Rust in this workspace: `apps/media` executor images and the `analysis` library (ADR 0007, D54)** | media production |
| `video-compiler` :8200 | ffmpeg render/compile jobs (slide/footage → video), durable `compile_jobs`, MinIO outputs | live; migration candidate — joins `apps/media`'s ffmpeg executor image when rewritten in Rust (ADR 0007, D58) | media production |
| ops — Kubernetes API, GitHub API, Flux, Prometheus/Loki/Grafana | read verbs (pods, deployments, events, logs, metrics, CI); write verbs gated | live (read) / gated (write) | operations |
| `billing_service`, `licenses` :8544 | usage and entitlement facts | live | project office, governance |
| AHTAPol `discovery` :8807 | source discovery, harvest and surveillance over guideline, literature and HTA sources | planned (spec); catalogue `draft` — binds when its slice deploys it (D56) | AHTAPol evidence |
| AHTAPol planned — 8811 research output, 8813 decision modelling, 8814 guideline registry, 8815 terminology broker | governed reports, CEA/CUA/PSA/BIA, guidelines, terminology | planned (specs) | AHTAPol |
| AHTAPol `8812` R stats sidecar | R engine for survival, EVPPI/EVSI, PSM/DES (GPL isolated) | planned (spec) | AHTAPol health economics |
| **BYO** — tenant OpenAPI toolkits + remote MCP servers | whatever the tenant is licensed for | per tenant (§11.5) | any tenant |

Notes that keep the table honest:

- **The kag-era tools are these four.** `webscraper`, `media_discovery`, `scientific_processor` and `lean4_prover`
  are the surviving kag-era tools and enter the first wave; `scientific_processor` is deployed but scaled to 0 today.
  `scientific_discovery` is not a separate service — the capability enters as the AHTAPol `discovery` :8807 draft
  (D56). `evidence_review` :8810 has no deployment in the cluster — it enters as `draft` and binds when its
  deployment lands.
- **Legacy kag is archived and not a tool.** Every kag repo — `kag`, `kag_orchestrator`, `kag_graph_service`,
  `kag_common`, `kag_clients`, `kag-frontend`, `hirag_service`, `karma_service`, `neo4j`, `n8n-nodes-kag` — is archived
  on GitHub (measured 2026-11-11), and no kag, hirag, karma or neo4j deployment exists in the cluster. The direction
  is a **Rust rewrite**, with the home decided per capability in `docs/SPEC_LEGACY_KAG.md`, the separate spec this V2
  creates; neo4j, hirag and karma are explicitly undecided there. `strata_ingest` and `strata_rag` are the live,
  shared ingest/retrieval services both platforms use, and the conveyor binds them at least to the extent the agent
  platform already does (D54).
- **External sources stay behind services.** PubMed, Europe PMC, ClinicalTrials.gov, NICE, GIN/INAHTA, EMA/FDA,
  ICD-11, SNOMED CT, ATC/DDD, RxNorm and the rest are called by the services that own their licences and rate limits,
  not by conveyor jobs directly (D42). Migration is expected, not exceptional: where a Python source must change to
  fit the conveyor's contracts it is re-architected rather than line-ported (owner, 2026-11-11).
- **Planned tools enter as `draft`.** An AHTAPol service that is specified but not live gets a catalogue entry and no
  binding; it cannot be called until its slice deploys it and its probe passes (AP-07).
- **`8812` is two distinct services.** `lean4_prover` is a launchd process on the media host reached by a
  ServiceEntry; the AHTAPol R stats sidecar is a separate planned container reached only by 8808 and 8813 over
  internal HTTP. Same port number, different hosts and networks — never the same toolkit, and a port is not an
  identity.
- **AHTAPol's own documents overstate deployment.** They describe `evidence_review` :8810 and research output :8811 as
  "existing live"; the cluster has no deployment of either (measured 2026-11-11). The catalogue follows the cluster,
  not the document: both are `draft` until a slice deploys them and a probe passes.
- **AHTAPol's plan assumes archived kag components.** Its service documents call the kag gateway, `karma_service` :8801,
  `hirag_service` and `kag_orchestrator` :8806; every one is archived and none is deployed. Their functions are
  re-homed per `docs/SPEC_LEGACY_KAG.md` before the AHTAPol slice that needs them, and none may be bound as a tool (R19).

**Deliberately not tools.** `n8n` and `kata-n8n` (V1 replaces the flow corpus with procedures; n8n is a retired
system, not a tool), `fr` backend and `requirements_management` (replaced at cutover), Planka (`kanban`) and
`kanban-mcp` (retired with Planka), `w2v_frontend` and `portal-bff` (UI surfaces), Keycloak (the broker
authenticates; jobs do not call it), `agent` (a conversation front end and a client, not a tool backend — D33),
`care-bus-agents` and the `care-bus` fleet (customer care is the agent platform's product — D48), `inference-router`,
`modality-gateway` and laya (they are the L1 and L2 rungs, not job tools — a job never "calls a model" through a
tool; its executor does; `modality-gateway` folds into `mlx-api`, which may itself be rewritten in Rust), `provisioning`
:8546 (tenant/user/licence/inference-config control plane — onboarding stays with the website and provisioning
automation), `artifact_service` :8556 and `storage-api` :8391 (file plumbing; the conveyor uses MinIO directly,
§11.10), and the `mcp`/`mcp-executor`/`mcp-external-driver` deployments (the agent platform's gateway — outside the
path, §11.7, and permanently so, D59). **Product applications are clients, not backends:** `commonpractice` (+
coaching), `book-fulfillment`, `frappe`, `tsymeon-*`, `merqi-*`, `chat-bridge*`, `raisemytickets-site`,
`nonagentic-homepage`, `early-access-intake`. **Platform infrastructure** — `alloy-gateway`, `secrets`, PgBouncer,
the registries (`verdaccio`, `pypiserver`), mail (`maddy`, `listmonk`), Prometheus/Loki/Grafana, Istio, cert-manager
— is never a job tool; `worker-management` is legacy and the conveyor's own durable queue replaces it, so it is not
bound.

### 11.3 The broker — one call path

`tools.call` is the only way a conveyor-internal run reaches a **job backend**. The executor's own knowledge and
memory rungs are not tools: the compiled prompt's `knowledge.query` and the per-card `memory.consolidate` (§7.6) stay
where they are. A job that explicitly searches — rather than the executor grounding its prompt — uses the retrieval
toolkit like any other tool. (V1's twelve external actions — S09 Part B added eight, including
`coding_jobs.create|get|list|files|cancel|events`, `coding_workspaces.*`, `coding_github.call`, `retrieval.query`, `artifacts.list`, `billing.summary` — are the seed of this registry and
migrate in T13: the backend operations onto toolkit operations, `artifacts.list` onto the storage adapter (§11.10).
They do not run beside it as a second path. **Settled by #450 (2026-11-19):** `artifacts.list` reads the document
catalogue, `billing.summary` reads the ledger (#46), `workers.list`/`providers.list` read the durable queue and the
host registry (§11.2), and the worker-graph catalogue read is retired with the service it described — the four
remaining are internal actions, so no External action names a non-Rust destination.)

**The coding toolkit's job contract.** `coding_jobs.create` mirrors the coding service's closed job input: the
toolchain profiles are `rust`, `python`, `js`, `go`, `c`, `java` and `csharp`; per-job `input.options` carries
`coverage`, `list_tests` and `race` (each default false, `test`-job options with their profile and kind
constraints) beside `skip_doc_tests`, `test_filter`, `paths` and `result_files`; the rewrite-parity kinds are
`parity_openapi`, `parity_schema` and `parity_behaviour` (the latter two with typed `input.parity.schema`
mapping/ignore and `input.parity.behaviour` cases/sides contracts; `parity_perf` remains refused); and the
code-intelligence batch kinds `graph`, `diagram`, `architecture`, `traceability`, `impact` and `redundancy` take
closed `input.intelligence` options (scope globs/languages, analyses, diagrams, anchors, paths and the workspace
diff); `redundancy` returns the deterministic `coding.redundancy/1` structural-candidate document (`schema`,
`digest`, `scope`, `symbols_considered`, `candidates`, `truncated`, `limits`; candidates are structural evidence
requiring adjudication, never semantic equivalence).
The `analyze` kind takes closed `input.analyze` options: `families` from
`structure`, `complexity`, `duplication`, `dependency`, `quality` and `hunts` (omitted/empty = all applicable);
`scope` (`path_prefix`, `include`, `exclude`, `languages`, applying to `structure`, `complexity` and `duplication`);
and `duplication` (`config` `off|repo`, `min_tokens` 1..=100000, `min_lines` 1..=10000,
`min_similarity_bp`/`threshold_bp` 0..=10000, `kinds` `exact|normalized|near`, `report` `inline|artifact`,
`granularity` `symbol|block|both` default `symbol`, `block_min_tokens` 1..=10000 default 30, `block_min_lines`
1..=1000 default 3, `use_default_excludes`). The additive `coding.duplication/6` request fields are `mode`
(`bounded|exhaustive`, default `bounded` = exact `/5` behavior), `budget` (`{max_pairs_verified}` >= 1, only with
`mode: "exhaustive"`) and `cursor` (opaque resume cursor `pairs:<ordinal>`, only with `mode: "exhaustive"`; a
malformed cursor or one sent with `bounded` is rejected). The default bounded report is engine `coding-duplication`
5.0.0, contract `coding.duplication/5`; the exhaustive profile is engine `coding-duplication` 6.0.0, contract
`coding.duplication/6`. The artifact transport accepts `/6`, `/5` plus legacy `/2`–`/4`, and capabilities advertise
schemas `/2`–`/6`, `runner_capabilities.analyze_exhaustive: true` and `duplication_modes: ["bounded","exhaustive"]`.
The `/6` report adds `mode`, `discovery` (`complete`, `budget_exhausted`, `cursor`, and `enumeration`/`representation`/
`candidates`/`verification`/`clustering` stage counters), `delivery` (`clusters_retained`, `clusters_omitted`,
`items_returned`, `items_omitted`, `complete`) and `scope`-tagged `truncation_details` (`delivery` retention never
makes `discovery.complete` false; discovery truncation including budget exhaustion carries `scope: "discovery"`);
`sampling.exhaustive` is true only when `mode == "exhaustive"` and `discovery.complete`; a budget-exhausted result is a
deterministic partial with `discovery.complete: false`, `budget_exhausted: true` and a resume `cursor`, and the gate
verdict is `indeterminate` while `discovery.complete` is false. The `/5` report carries: a `gate` object (present when a threshold is configured) with `metric`, `basis`,
`kinds`, `threshold_bp`, `threshold_origin`, `value_bp`, `passed`, `exact_normalized_value_bp`,
`exact_normalized_passed`, `comparable_to_jscpd: false`, `enforced: false`, `verdict` (`pass|fail|indeterminate`),
`indeterminate_reason` (`clustering_truncated|no_primary_metric`) and `metrics` — `exact-normalized-duplicated-lines/v1`
(primary, over the requested exact/normalized kinds) plus, when near was requested, the advisory
`near-duplicated-lines/v1`; the primary verdict is exact+normalized over the requested kinds, near is advisory,
`indeterminate` is reported when clustering is truncated, and `analysis:duplication` is never marked `Failed` because
of a gate verdict when `enforced: false`; a `coverage` partition (`files_walked`, `files_eligible`,
`files_outside_scope`, `files_analyzed`, `files_skipped` with `excluded_scope`/`excluded_config`/`excluded_default`/
`unsupported_language`/`too_large`/`unreadable`/`cap` counting every matching exclusion rule and no
`outside_scope`, `unsupported_extensions` `{extension, files}` and `complete`) satisfying
`files_walked = files_eligible + files_outside_scope` and `files_eligible = files_analyzed + sum(files_skipped.*)`;
`sampling` (`exhaustive`, `seeds_total`, `seeds_attempted`, `seeds_unattempted`) and `truncation_details` (one typed
detail per reason with distinct fields — `reason`, `cap`, `retained`, `omitted`, `files`, `seeds`,
`shingles_dropped` — never a shared `affected`); `options` with `near_metric` and `min_similarity_bp_lowered`;
`by_kind` entries with `removable_lines`; `by_kind_detail` (`kind × granularity × role` with `clusters`,
`locations`, `files`, `duplicated_lines`, `removable_lines`, `ratio_bp`); clusters (inline `items` and artifact
`clusters`) with `same_file`, `overlap_lines`, `min_pairwise_similarity_bp`, `actionable`, a per-location `role`
(`production|test|generated`) and `similarity_metric` naming the near metric, where `cluster_id` is stable across
line moves (sha256 over kind, language, granularity and sorted path/symbol or content fingerprint, not line
numbers) and inline `items` rank cross-file production exact/normalized first, then actionable near, then
test/same-file/non-actionable, top 30; and an `artifact` manifest carrying format `/5`, engine, counts, `sha256`,
compressed/uncompressed bytes and `complete`, whose payload carries the full metadata, every cluster/location and
`units.per_file` without copying inline `items_returned`/`items_omitted` counts. Job provenance populates the
duplication family's scanner version (`coding-duplication 5.0.0`) and the resolved commit; an uploaded source
without a commit keeps `resolved_commit: null` with `commit_provenance: "client_head"`.
`coding_jobs.artifacts` (`POST /api/jobs/artifacts`, body `{id, kind, source?}`, closed schema, read effect) fetches
one stored complete report artifact (`kind: "duplication_report"`) as the exact uncompressed JSON bytes the runner
uploaded, so `sha256(response body)` equals the job result's `artifact.sha256`; `report: "artifact"` jobs produce
the manifest and this action is the read path. `documents.store_artifact` (`{job_id, kind: "duplication_report",
title, category, project_id?, card_id?}`, internal, write effect) is the process-level verified store: it reads the
terminal coding job result and the artifact bytes, recomputes `sha256` over the fetched bytes, compares it with the
terminal result's `artifact.sha256`, fails closed on a mismatch or an artifact above the 10 MiB document cap (never
truncating), stores the unchanged JSON as an `application/json` document attached to the card outside agent context,
and returns `document_id`/`sha256`/`bytes` plus normalised provenance (`resolved_commit` recorded only for a full
commit SHA, otherwise null with `commit_provenance: "client_head"`), truncation details, and `/6` discovery
(`discovery_complete`/`discovery_budget_exhausted`/`discovery_cursor`); a budget-exhausted partial is normalised
`complete: false`/`exhaustive: false`. The `code_duplication_analysis` DOING process dispatches the duplication
analyze job with `mode: "exhaustive"`, `timeout_seconds: 3600` and the single `source` card meta object (the coding
`Source` shape: git `url`/`ref`, workspace `id`/`revision`, or upload `id`) beside `scope`, waits for it, then
dispatches a `redundancy` job (`timeout_seconds: 3600`, the same `source`, and `scope` mapped into
`input.intelligence` `path_prefix`/`include`/`exclude`/`languages`) with its own run-scoped idempotency key and
waits for that too; the writer receives both terminal summaries (redundancy
`schema`/`digest`/`symbols_considered`/`candidates`/`truncated`/`limits`), uses this verified store at step 6, and
writes the verified document id/sha/bytes, discovery disclosure and
`redundancy_job_id`/`redundancy_job_status`/`redundancy_schema`/`redundancy_digest`/`redundancy_symbols_considered`/
`redundancy_candidates`/`redundancy_truncated`/`redundancy_limits` into the composed evidence meta; its acceptance
records the engine identity the terminal result reports (current engine `coding-duplication` 6.0.0, contract
`coding.duplication/6`; a future contract/version reported by the job is accepted and recorded), the redundancy job
id/status, and that redundancy candidates are structural evidence requiring adjudication, never semantic
equivalence, with a failed or unsupported redundancy job recorded as a gap; its report-only writer agent holds no
`tools.call`, `jobs_get` or `jobs_artifacts` grant, so the full cluster list never enters its inference request. The
linear process template has no conditionals and the plan projection refuses a reference to an `on_result=continue`
producer, so the redundancy create/wait steps fail the run on a failed/unsupported redundancy job rather than
composing a duplication-only report. Non-symbol granularity and block thresholds are refused pre-Pod with
`sandbox_not_configured` unless the worker enables `CODING_RUNNER_ANALYZE_BLOCKS=1`; the analyze options require
`CODING_RUNNER_ANALYZE_OPTIONS=1`.
`coding_capabilities.get` reads the service's static capability document (`GET /api/capabilities`), including
`runner_capabilities.analyze_blocks` and the duplication family's fixed thresholds (block defaults) and schemas
(`coding.duplication/5`, with legacy `/2`–`/4`), and the workspace intelligence routes
`coding_workspaces.graph|diagrams|architecture|traceability|impact` expose the same reports over a pinned
workspace snapshot.

1. **Resolve** the binding and the pinned tool version; missing binding or version fails closed (`409 tool_not_ready`)
   before any network call.
2. **Check effect** against the binding ceiling and the job authority (`403 tool_effect_forbidden`); check spend budget
   (`429 tool_budget_exceeded`).
3. **Validate** the input against the closed schema (`422 tool_input_invalid`) — `additionalProperties: false`, enums,
   patterns, bounds. A schema-invalid input is refused before any backend call: no `tool_call` row and no
   `tool.called` event are recorded.
4. **Resolve the credential** from the sealed secret store by alias. The broker injects it; the prompt never carries it
   and the `tool_call` row never records it.
5. **Call the destination alias.** The base URL is registered and reviewed at publication; no caller-supplied URL at
   call time (SSRF rule). BYO destinations are tenant-allowlisted at registration.
6. **Normalise and redact**: the result envelope is `{status, data, checks[], next[]}` with
   `ok | precondition_failed | check_failed | pending | backend_error`; declared fields are redacted and the response
   size is capped.
7. **Record and emit**: one `tool_call` row (input hash, status, latency, bytes, cost) and one `tool.called` event. The
   call is never a card transition.

**Long operations are bounded.** Every poll has a fixed budget; on timeout the tool returns `pending` with a
`resume_token`, and the matching status tool continues from it. A timeout never fails silently.

**Writes verify themselves.** A write tool returns read-back `checks[]` and a `verdict`; a write with no verification
path cannot be published. Writes take an `idempotency_key`. These two rules are borrowed from the proven
`nonagenticai_mcp_server` tool contract and are not negotiable in the conveyor's registry.

### 11.4 Effect classes and gates

| Class | Examples | Gate |
|---|---|---|
| **read** | scrape, search, retrieve, pod status, CI status | none; audit only |
| **write** | code write, test run, PR, artifact upload, report assembly | job authority + audit; no human gate by default |
| **destructive** | k8s restart/scale/rollback, branch delete, data purge | approval + dry-run + dual control (`ops:write`) |
| **spend** | LLM generation, w2v render, TTS, paid data source | budget check + ledger |

A binding's ceiling narrows only: a job may lower its effect class at run time, never raise it. The mapping is data on
the tool version; it is not inferred from the HTTP method.

**Tool selection is not an LLM decision.** In a procedure run the step names its tool; a step that must choose among
tools uses L1 over the bound option set. In an `internal_agent` run the release's grant set bounds what the agent may
choose, and every choice is recorded; the broker never widens the grant.

### 11.5 BYO tools (D42)

A tenant may bring two kinds of tool and only two:

1. **OpenAPI toolkit** — an OpenAPI 3.1 document imported as a draft toolkit: operations, closed schemas, mappings,
   effect class per operation (default `read`), a destination base URL and a credential alias. Publication needs
   tenant-admin approval and a contract test against a recorded replay.
2. **Remote MCP server** — a streamable-HTTP MCP endpoint; the conveyor discovers its tools, binds a credential and
   exposes only the bound subset to the tenant's jobs (binding-scoped discovery).

Never: uploaded code, arbitrary container images, caller-supplied URLs at call time, or a tenant credential in a
prompt. The conveyor never executes tenant code; a tenant that needs executable logic runs its own service and
registers it. A tenant toolkit stays tenant-scoped; promoting it to the platform catalogue is a kata/development
project with a platform review, never an admin toggle.

### 11.6 Tools that generate tools (D43)

Development projects already act through the coding toolkit. Three generation paths, all governed:

1. **Spec → toolkit.** An OpenAPI document (a new service, or one being changed) is imported as draft operations,
   contract-tested, then published.
2. **Service → toolkit.** A new service is scaffolded from `template-rust-service`, deployed, and its OpenAPI is
   registered — the tool is the new service, not a wrapper around it.
3. **Missing operation → tool request.** A procedure step that needs an operation with no tool opens a tool-request
   card; a development job implements it, publishes the version, and the step is rebound to that pin.

The pipeline is a governed-asset lifecycle: `governed_asset(kind='tool_draft')` → validation (schema, effect, egress,
credential scope) → security review (a destructive tool needs a named approver) → `tools.publish` (immutable version)
→ binding. A tool cannot be published with wildcard egress, a free-form input schema, or a write effect without an
idempotency declaration. The tool that publishes a tool is itself a tool bound to the authoring job — and cannot
grant itself a wider effect ceiling.

**Tool code lives in the conveyor monorepo (D58).** A new tool is a crate or service inside the conveyor workspace,
registered from its own OpenAPI; a migrated tool joins the workspace on the day it is rewritten in Rust. An external
service stays bindable as a toolkit meanwhile. Nothing is imported from `nonagenticai_mcp_server`'s `toolkits/`
(`coding`, `fr`) — those are read as reference only (D44).

### 11.7 Relationship to `nonagenticai_mcp_server` (D44)

**Concepts borrowed (measured 2026-11-11):** the catalog shape — `mcp_services`/`mcp_sources` →
`mcp_tool_versions`/`mcp_toolkit_versions` → `mcp_bindings` with `mcp_credential_profiles` →
`mcp_tool_call_audit`; immutable version pinning; the closed Draft 2020-12 schema subset; binding-scoped MCP
discovery; the credential broker; the result envelope; write-verify. The server ships two toolkits today — `coding`
(11 operations) and `fr` (3) — and its `mcp_tool_call_audit` is the direct model for `tool_call`. **Not adopted:**
ephemeral Kata execution — BYO is declarative only, so the conveyor never runs uploaded code.

**Dependency refused.** The mcp server is a second control plane: Python, its own Postgres queue, its own catalog and
runner. The conveyor already owns actions, secrets, entitlements, audit and a durable job queue. One repo, one
schema, one queue (owner direction, 2026-11-11). The mcp server remains the **agent platform's** gateway for its own
backends; it is that platform's own roadmap, and the conveyor never routes through it. Its `coding` toolkit (repo
provisioning, verified writes, PRs) is the reference for the conveyor's coding toolkit. The `fr` toolkit retired
with fr (FR retired 2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS; V1 D19).

**Two paths, permanently (D59).** There is no planned convergence: the agent platform keeps its own gateway, and the
conveyor broker is not exposed to it. "One audit path" is explicitly not a V2 goal; the conveyor's ledger covers
conveyor jobs only (§15.2 #11).

### 11.8 Data model and actions

| Table | Purpose | Notes |
|---|---|---|
| `tool` | one operation version | input/output schema, effect, idempotency, timeout, redact, destination alias, status |
| `toolkit` | a service's published bundle | immutable `key@version`, auth adapter, licence app, owner |
| `tool_binding` | job/run access | tenant-scoped, pinned toolkit versions, effect ceiling, credential alias, enabled |
| `tool_call` | the call ledger | run/step, tool version, input hash, status, latency, bytes, cost |

Reused, not created: V1 `secret` (credential storage), `governed_asset(kind='tool_draft')`, `event`, `audit_event`,
`inference_call` (for a spend tool that causes model calls). A tool call is **not** an `action_invocation` and never
transitions a card. The actions are the `tools.*` family in §10.4; each is an `ActionSpec` like every other action, so
it is served over HTTP, MCP and OpenAPI from one declaration.

### 11.9 Metrics, health and retirement

Per tool: calls, success rate, p95 latency, error classes, cost. Per job: tool-budget usage. Every published tool has
a `tools.probe` (read-only health); a probe failure unbinds the tool from new runs (`409 tool_not_ready`) while
in-flight runs finish. A tool with zero calls over one programme cycle is flagged and retired (AP-09). A schema-drift
signature — the backend changed under the contract — opens a kata, not a silent retry.

### 11.10 Object storage — direct MinIO, tenant-separated (D57)

The conveyor does not depend on `artifact_service` :8556 or `storage-api` :8391 for its own bytes. One storage adapter
writes and reads the platform's shared MinIO instance directly — not a private store — with tenant separation
enforced by key prefix and bucket policy: a mandatory tenant prefix (`tenant/<tenant_id>/`), project/run prefixes
beneath it, server-side encryption, a content hash per object, a size cap, and no bucket administration from a job. Credentials
are sealed broker credential profiles; a job never sees an S3 key. `artifact_service` and `storage-api` keep serving
their existing consumers; the conveyor keeps no compatibility shim — `artifacts.list` was migrated onto this
catalogue's own store by #450 (§15.2 #17).

---

## 12. Delivery plan — V2 slices

Each slice is proved locally (compose + real Postgres + integration tests) before it is called done; CI runs when a
slice integrates and when the repo merges. V2 slices build on V1's S-slices and do not re-open them.

| # | Slice | Gate |
|---|---|---|
| **T0** | **Model and contracts** — approve V2; the ownership matrix; `industry`/`department`/`job_catalogue`/`job_release`/`job_binding`; the decision-ladder types; the internal `Executor` contract (two live kinds, extensible `executor_kind`) | a job is created in the conveyor, a release is published, a binding pins its hash, and a run on a retired binding refuses `409 job_binding_stale`; no concept has two stores; a test-only third executor kind registers without editing the run path |
| **T1** | **Plan spine** — `wbs_node`, `project_baseline`, `project_register_item`, `project_dependency`, programme `shared_config` and cadence; `programme_tranche`, `benefit_profile`, `benefit_link` and the programme-definition kinds; project types; DoD | one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels |
| **T2** | **Decision ladder** — `decision`/`decision_option`/`decision_policy`/`decision_policy_refinement`, `laya_inference_config`; laya client; policy evaluation; the generation split | a rule, a laya decision and a human decision produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya config versions; a generated draft cannot transition a card |
| **T3** | **PM job** — charter, WBS, baseline, staffing, gate routing, closure | PM runs a request end to end; cannot approve its own gate; a baseline change requires a change request |
| **T4** | **Kanban coach** — interruption taxonomy, closed remedy set, per-signature uniqueness, depth cap | an injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata |
| **T5** | **Kata** — six Gets, evidence set, pre-registered prediction, candidate, measurement, adoption, propagation | a procedure change is measured on a held-out instrument; a regression is reverted; self-approval refused; an unmeasurable kata is not opened |
| **T6** | **Development project** — the self-development path on conveyor + one dependency repo | a real feature lands: lane → PR → CI → review → merge → deploy → live verify; the project cannot change its own gates; rollback tested |
| **T7** | **Operations** — incidents, runbooks, k8s read actions, the full gated write set, postmortem | an injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive action without the tenant's configured approvals is refused; restart, scale, rollback and flag-flip are callable |
| **T8** | **Organisational memory** — lessons, evidence refs, review, promotion to a knowledge source | a lesson with one evidence ref is refused; two independent refs + review promotes a source draft; a bad run never becomes doctrine |
| **T9** | **TOGAF ADM capability** — Preliminary phase (principles, tailored ADM, the artefact standard and repository, the Architecture Board, governance, maturity and skills), the architecture project type, phases A–H with typed artefacts and contracts, delivery-project compliance and waivers | an architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata |
| **T10** | **SAFe cadence and MSP tranches** — backlog, WSJF, PI planning, demo, inspect & adapt; tranche review, benefits strategy and realization plan | PI planning materialises cards from the backlog by WSJF within WIP; a deliverable without evidence cannot demo; retro produces lessons; an end-of-tranche review with no baselines, benefit status or risk evidence is refused; a transition that never measured its baseline cannot report the benefit realized |
| **T11** | **Metrics, metering and maturity** — flow, quality, cost, governance, C0–C5 (thresholds calibrated from real run/approval data and stored as configuration); metering roll-ups (tenant, department, programme, project, job) and drill-down (run, step, call); billing reconciliation | every metric and every metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0–C5 level changes only when the measured evidence crosses its recorded threshold; a gate that never refused is flagged |
| **T12** | **One organisation loop** — the acceptance of V2 | one tenant runs request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson, all audited, within budget; one benefit is baselined before its transition and measured after it, with the delta attributable to the operational area |
| **T13** | **Tool platform** — `tool`/`toolkit`/`tool_binding`/`tool_call`; the broker; effect classes; credential profiles; the MinIO storage adapter; the coding toolkit and one kag-era toolkit; V1's external actions migrated | a development job calls coding through the broker (not `nonagenticai_mcp_server`); a `tool_call` is recorded; a destructive call without the tenant's configured approvals is refused; schema-invalid input is refused before the backend call; a job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt |
| **T14** | **Estate toolkits** — import wave over the live services: coding fleet, strata, billing and licence reads, webscraper, media_discovery, scientific_processor, lean4_prover, video-compiler, w2v orchestrator, ops read tools; `evidence_review`, `discovery` :8807 and the planned AHTAPol services enter as `draft` | each published toolkit has a probe and one live call; `scientific_processor` is scaled up for its probe and one live call, then scaled back; a zero-use report exists; a backend outage unbinds new runs and in-flight runs finish |
| **T15** | **Tool authoring and BYO** — OpenAPI draft import, service-scaffold registration, remote-MCP binding, tenant binding, promotion path | a tool generated from a spec is published and called by a job; publication approval defaults to a human and is tenant-configurable; a BYO MCP server is bound, narrowed and audited; a tenant cannot exceed its effect ceiling |
| **T16** | **SOP, RDF/OWL and process-document ingestion** — SOP intake as a governed asset; RDF/OWL/Turtle imported as a strata knowledge pack; BPMN/Visio/draw.io conversion into PDDL procedure drafts; capability/agent/job design from an SOP; the source review and human publication gates; re-ingest versioning | a real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure draft is published behind a human gate; a re-ingest creates the next draft version while the published row keeps its source and pack; a job bound to the procedure runs the PDDL steps; an unreviewed source never binds |
| **T17** | **Tenant asset authoring** — chat + document intake producing drafts of every tenant asset (organisation, jobs, procedures, packs, policies, templates, tool requests), the review queue, publication | a tenant supplies a short brief plus documents, and a reviewed catalogue of departments, jobs, procedures and policies is published; no asset can publish itself or widen a tool grant |
| **T18** | **The real V2 UI** — every V2 destination is a route in `apps/web` with its screen module, read/write contract, honest states and a Playwright spec; the shell and navigation; the L1–L4 delivery view; the design pack remains the public programme site and the reviewed reference | a signed-in tenant drives portfolio → programme → project → work package (with its §5.8 story, scenarios, INVEST and DoD), organisation → release → binding, procedures intake → publish, tools call → ledger, improve → kata → adoption, operations incident → postmortem, and the ADM phase rail from the app; every destination's spec asserts empty, error, happy and one refusal; the V2 coverage record reports `exists` only from a real route + spec; no production screen renders a fixture |
| **T19** | **Decision forums (meetings)** — `meeting_type` policy, `meeting`, agenda items resolving approvals, attendance and positions, quorum and the three decision rules, the closed outcome set, commitments as dependencies or cards, minutes as a governed asset, human seats with live and asynchronous participation | a three-department board meeting decides its agenda items by recorded majority with a recorded dissent; an item missing a required department is deferred `inquorate` and cannot be decided; a meeting cannot lower a linked approval's dual control or waive its evidence; the owner decides one item in the web meeting room and another asynchronously from the agent front end over MCP, both recorded `via='meeting'`; minutes publish behind the chair's gate and every action becomes a card; a forum with no decision over a cycle is flagged |
| **T19F** | **Decision-forum governance (follow-on)** — the `meeting_type` authoring route through the tenant's authoring pipeline, and the explicit T9 board / T10 cadence binding to forum types | a reviewed policy asset publishes a new immutable `meeting_type` version while an in-flight meeting keeps its pinned version; a board subject decision is taken in a sitting whose qualifying seats each write one `approval_decision` with `via='meeting'`; a cadence row names its type and materialises exactly one meeting; the direct board path is unchanged |
| **T20** | **Org charts, the chain of command and RACI** — `position` with the line and change chains over the six scopes, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread`, `message`; the `chain_of_command` view; the authority resolver at the gate; the chart, RACI and seat destinations in `apps/web` and the walk | a programme and a project each render their chart from the one graph; a seat resolves `accept` to the lowest ancestor holding it and refuses `409 no_authority_in_chain` where none does; a second `A` on a subject is refused `409 accountable_exists`; one seat as both `R` and `A` is refused `422 dual_control_same_holder`, while a tenant with exactly one active human member may carry the `R` and the `A` on two seats held by that member; a benefit resolves to its accountable seat through the RACI `A` or the change chain's `approve` class; the implementer of a work package cannot be the seat that accepts it; a lapsed delegation stops resolving on its own date; a note to a vacant seat is `409 position_vacant` and no note moves a card |
| **W1** | **Web presence** — product-application website content: the page spec, authoring from a brief, review and publication into the shared website harness, tenant and domain mapping, and the inventory of existing product sites; the conveyor does not own the harness or hosting (§0.4, D82) | a tenant brief becomes a reviewed page spec and a publish that the shared harness serves; a content change is versioned and gated; a site inventory names every product application and its domain; republishing does not require a harness change |
| **C1** | **Measurement and improvement (the CMMI-5 loop)** — process-performance baselines, causal analysis on measured deviations, configuration-change evaluation over roles/jobs/processes/procedures, the adoption decision and its evidence (§0.5, D85–D86) | a configuration change names its instrument, held-out case and noise band; a measured deviation opens a causal analysis whose conclusion is a versioned change; adoption is a decision with before/after evidence; a change without an instrument is refused |
| **C2** | **Data governance and management (the data maturity roadmap)** — metadata management (column dictionary, glossary, annotations, declared lifecycle), data governance (ownership, classification, retention classes, quality rules and read-time measures, incidents), data lineage (an end-to-end read model and provenance query over the recorded ledgers and pinned references) and master data (register, source-of-truth matrix, cross-system identity crosswalk), over the record DB, the external service stores, `strata`, MinIO, the served record and the execution references (§0.2, §10.1, D87) | every catalogued table resolves to an owner, classification and retention class; every column has a definition; a lineage query returns the provenance path or names the missing edge; every roadmap unit is accepted through its own Gherkin scenarios |

Dependencies: T0 → T1 → T2 → T3; T4 after T3; T5 after T2 and V1's S16–S20; T6 after T5 **and T13**; T7 after T2/T4
**and T13**; T9/T10 after T1/T3; T8 after T5; T11 continuous; T12 after all; T13 after T2; T14 after T13; T15 after
T13 and T6; T16 after T2 and T13; T17 after T16 and T3. T9 and T10 may run in parallel once T1 and T3 exist.
**T18** starts after T0/T1/T2/T3; each destination's live acceptance waits on its owning slice (T4, T5, T7, T9, T10,
T11, T13, T16, T17), and T18 closes after T12. **T19** starts after T1, T2 and T3; it tests with a `job_binding` or
`app_user` convener, and the `governance_body` convener is testable because T9 is built (measured 2026-11-23). T9 and
T10 are already built; their board and cadence binding to T19's meeting types is a follow-up integration unit, not a
rebuild. **T19F** is that follow-up (measured 2026-11-24): it starts after T19 and T17, both built, and adds the
reviewed policy route and the explicit board/cadence binding while leaving the direct board path unchanged.
**T20** starts after T0, T1 and T2; T9, T10 and T19 are already built, so its board, cadence and forum bindings are
testable immediately, and T12's acceptance re-runs with the chart in place so the organisation loop names the seat
that is accountable for each benefit it claims. **W1** starts after T17 and the M1/M2 definition increment; its live
acceptance waits on the shared website harness, which is outside this repository. **C1** starts after T11 and the
S17–S21 instruments; it is a standing project (its exit is a measured loop, not a feature) and its findings feed T12's
organisation loop and every project's kata. **C2** starts after T9 and T11; it is a standing project whose plan is
`docs/plans/maturity/C2-data-governance-and-management.md`, its measured baseline is
`docs/plans/architecture/data-architecture-review.md` and its four units are #2781–#2784.

**The first three months of work are T0–T3 plus T13.** They install the organisation spine and the tool spine;
everything else is a job that uses them. T16 follows the tool spine and is the first authoring feature built on it;
T17 generalises T16 to every tenant asset. The legacy kag and w2v Rust rewrites are governed by
`docs/SPEC_LEGACY_KAG.md` — a separate spec, not a V2 slice; V2 fixes only their direction (D54). A tenant that does
not use a V2 aggregate does not ship it (AP-09).

---

## 13. What this buys

| | V1 today | V2 target |
|---|---|---|
| Work | projects/cards/runs/approvals | the same, plus programme cadence, WBS, baselines, registers; first-class portfolios of everything in flight |
| Who does the work | a person creates a project; agents run runs | a conveyor-owned catalogue of jobs; PM/coach/kata/development/operations staff the loop |
| High-level work | decisions appear as approvals, without the meeting that produced them | **meetings are the decision forum**: cross-department agendas, typed positions, quorum and decision rules, commitments and dissent on the record — and the owner in the room, live or asynchronous |
| Organisation | none | industry → department(s) → job, immutable releases, tenant-scoped bindings |
| Procedures | capability → procedure → step | + SOP/RDF/OWL/BPMN ingestion → PDDL procedures and knowledge packs, used to design capabilities, agents and jobs |
| Self-contained | concepts imported from other apps | **the conveyor owns its whole model**; the agent platform is a front end over MCP |
| Decisions | rules + agents + humans, ad hoc | **rule → laya → generation → human**, every decision recorded |
| LLM use | prompts and loops | **generation only**, behind a gate, measured |
| Process rigour | requirements, ADRs, capabilities | TOGAF ADM, SAFe cadence, PMP artefacts — executable |
| Improvement | evals/benchmark exist | coach → kata → dev → measure → adopt, one loop |
| Self-development | manual | development projects on conveyor + dependencies, under gates |
| Operations | alerts only | incident cards, runbooks, k8s/git actions, postmortems |
| Tools | 12 ad-hoc external actions | a governed estate: every cluster service a versioned toolkit, BYO tools, generated tools, every call ledgered |
| Metering | ledger + budgets | roll-ups at tenant, department, programme, project and job; drill-down to run, step and call; reconciled with billing |
| Authoring | SOP ingestion only | every tenant asset drafted from chat input and documents, behind review gates |
| Proof | run/approval/action records | + decision rows, lesson evidence, baseline/contract traceability |

The unglamorous win: **the organisation's work becomes auditable at the level of a single decision** — which option,
which confidence, which policy, which person, which evidence.

---

## 14. Risks

| # | Risk | Mitigation |
|---|---|---|
| R1 | **Over-abstraction** — the v4 lesson: four `wf_*` types "serve nothing", the generator was deleted | AP-09: no aggregate without a named procedure and a metric; T0–T3 only the spine; kill any table with zero use after one programme cycle |
| R2 | **Meta-job recursion** — coach cards about coach cards; 9/9 katas failed | closed triage/remedy sets, per-signature uniqueness, depth cap, evidence-before-kata, failed kata keeps the cord |
| R3 | **Reimplementation drift** — the conveyor duplicates concepts from the agent platform and they diverge | the conveyor owns its model (D33); the agent is a client with its own roadmap; concept parity is tested only where a channel contract depends on it; no runtime import |
| R4 | **LLM decision creep** — routing logic reappears in prompts | the decision-ladder types; generation result has no transition path; a code-review rule and a negative test per surface |
| R5 | **Governance theatre** — gates that cannot fail | every gate ships with a negative test; never-refused gates are flagged; evidence is required |
| R6 | **Self-development runaway** — agents change the system that judges them | §9.3: no changing own gates/instruments; merge and deploy are separate human decisions; auto-merge earned and revocable; rollback mandatory |
| R7 | **Cost/latency** — laya + LLM + evals at thousand-card scale | budgets per run/job/tenant; laya for choices; caching; the ledger makes spend visible; fail-closed on budget |
| R8 | **Release drift inside the conveyor** — a live binding points at a release that was superseded | immutable release; a release change is a new binding and a gate; a retired binding refuses `409 job_binding_stale`; a run records the release hash it used |
| R9 | **Scale of the catalogue** — thousands of jobs become unmanageable | derivation + curation; department/job search; publish in waves; metrics per job; retire by evidence |
| R10 | **Standards cosplay** — TOGAF/SAFe in name only | a lean profile with named artefacts and gates; no certification claims; the first architecture project is the test |
| R11 | **MCP contract break at cutover** | V1 R11 stands: the tool surface is versioned; S06b's tool-contract test; a job release pins the expected tool keys |
| R12 | **Operations blast radius** | read-first; namespace-scoped service account; dry-run; dual control; andon; no cluster-admin |
| R13 | **Tool sprawl** — dozens of unowned backends; a tool nobody calls | one toolkit owner per service; `tools.probe`; zero-use retirement after a programme cycle (AP-09); bindings reviewed with the job |
| R14 | **SSRF / credential leak** — a procedure or a tenant reaches an arbitrary URL or exfiltrates a secret | destination aliases only; sealed credential injection; redaction fields; response caps; BYO destinations reviewed at registration |
| R15 | **Tool contract drift** — a backend changes under a published schema | pinned toolkit version; scheduled probe; a drift signature unbinds and opens a kata; a changed contract is a new version, never a silent patch |
| R16 | **BYO blast radius** — a tenant tool writes or spends beyond its station | declarative-only BYO; effect ceiling per binding; tenant rate/budget limits; promotion requires platform review |
| R17 | **Authoring injection / knowledge poisoning** — an SOP, document, diagram or chat message carries instructions or false doctrine into a procedure or any tenant asset | every source is untrusted input; every derived artefact is a draft behind a human gate; provenance is recorded; no source can grant a tool, widen an effect ceiling or change a policy; the procedure, its source and its knowledge pack are reviewed and versioned |
| R18 | **Tenant-configuration sprawl** — thousands of per-case refinements and autonomy policies diverge, and nobody can explain why a decision happened | platform defaults; every refinement and policy is versioned and gated; every decision row pins the policy, refinement and laya config versions; a per-tenant configuration report; unused refinements are retired (AP-09) |
| R19 | **The AHTAPol plan rests on archived kag components** — its service documents assume the kag gateway, `karma_service`, `hirag_service` and `kag_orchestrator`, all archived and undeployed | re-home each function per `SPEC_LEGACY_KAG.md` before the AHTAPol slice that needs it; no archived component may be bound as a tool; the slice gates on the re-homed service's probe, never on the old name |
| R20 | **Meeting theatre** — the calendar grows, decisions are claimed in conversation, attendance is courtesy and the minutes do not match what was decided | every agenda item resolves a typed object and needs evidence; a closed outcome set; quorum and the decision rule are policy; commitments need an owner and a date; a minute line must match a recorded position; participant-hours are metered and decision-free forums are retired |

---

## 15. Decisions and open questions

### 15.1 V2 decisions (D28–D100; D1–D27 of V1 stand, except D14 and D22 as amended below)

**D28–D100 are this spec's decisions.** They are written as answers because a spec that only lists questions is not
reviewable; each can be accepted, amended or rejected as a unit, and the entries carrying an owner ruling are marked
with its date. D33, D41, D43 and D45 carry the first review's owner rulings of 2026-11-11; D46–D48 record the procedure/SOP model, the SOP feature and
the scope that review produced; **D49–D55 carry the second review's owner rulings of 2026-11-11** (portfolio and
programme, tenant configuration, per-case laya config, metering, procedural knowledge, the legacy-kag direction and tenant asset
authoring); **D56–D60 carry the third review's rulings of 2026-11-11** (discovery, live-estate classification and
direct MinIO storage, the tool monorepo, the permanently separate agent tool path, and the AHTAPol/w2v tenant scope);
**D61 records the independent runtime review's recommendation** — executor seam to be built in T0, external runtime deferred —
and is **accepted (owner, 2026-12-10)**. **D62–D63 carry the programme-definition and ADM rulings of 2026-11-16, accepted
(owner, 2026-12-10); D64–D65 carry the real-UI rulings of 2026-11-22; D66 records the owner's ruling of 2026-11-22** — meetings are the
decision forum.

| # | Decision | Answer |
|---|---|---|
| **D28** | Organisation model | **Industry → department(s), ordered → job** is first-class; a job is a configured position with a charter, capability binding, procedure, inference config, knowledge/memory pins, tool grants, decision options, limits and gates. Adopted from the agent platform's KH concepts (D106–D115) and **implemented by the conveyor** (D33); there is no external contract |
| **D29** | Work hierarchy | **Tenant → portfolio (first-class row) / programme (shared config + project dependency graph) → project → WBS/deliverable → work package (card) → run → step/attempt** (D49 refines the portfolio/programme definition; D78 makes the portfolio a first-class row); project types select phase templates, gate sets and job families; programme cadence carries the SAFe rhythm; a work package carries its §5.8 story, Gherkin acceptance, INVEST readiness and acceptance DoD |
| **D30** | Decision ladder | **Rule → laya → generation → human.** An LLM never selects, routes, classifies or approves; a generated output is a draft and applying it is a gated action. Options and policies are rows; every L1 decision is recorded with its answer, probabilities where the type provides them, and confidence |
| **D31** | Meta-jobs | **PM, kanban coach, kata, development and operations are ordinary jobs** in the same catalogue and use the same card/run/approval primitives; no hard-coded role logic; the authority matrix is data |
| **D32** | Executable rigour | **TOGAF ADM, SAFe cadence and PMP artefacts are executable aggregates**, not documents: phases are WBS nodes, artefacts are governed assets, gates are approvals, evidence is traceable. A lean profile, not a certification claim |
| **D33** | **Ownership — the conveyor owns everything** | **The conveyor owns the whole model**: industry, department, job, job release, knowledge layers/kinds, packs, providers, laya gate questions/options, tool grants, channels, and the work/governance/measurement it already owned. **The agent platform is a user-interaction front end over MCP — a conversation surface like Telegram — with its own autonomy configuration and its own roadmap.** It is not a catalogue, an executor or a system of record for conveyor work. The conveyor reuses the agent's ideas (and where useful its code) but is self-contained (owner, 2026-11-11) |
| **D34** | Self-development | **Development projects change conveyor and its dependency repos** through lane/PR/CI/review/merge/deploy/verify; the system cannot change its own gates or instruments; merge and deploy are separate human decisions; auto-merge is earned and revocable, and its conditions are tenant configuration (D50) |
| **D35** | Operations | **Operations is a job family** acting on k8s and git: incidents as cards, runbooks as procedures, read-first actions, the full gated write set (restart, scale, rollback, flag flip) with dry-run and the tenant's configured approvals (default human dual control), postmortems feeding kata |
| **D36** | Organisational memory | **Lessons are proposed, reviewed and promoted**: ≥2 independent evidence references and a person's review before a lesson can become a knowledge source draft; execution → memory → lesson → knowledge |
| **D37** | Metrics and maturity | Flow, quality, cost and governance metrics and C0–C5 maturity are **computed read models over rows**, never stored opinions; the C0–C5 level thresholds are calibrated from real run/approval data in T11 and stored as configuration (D50), not hard-coded; a gate that never refused is flagged |
| **D38** | Job binding | A binding pins `job_key` + `release_hash` + an immutable `release_snapshot` + capability/procedure/executor; a release change is a new binding and a gate; a run against a retired binding or a release that is not its pin refuses `409 job_binding_stale` before any model call. The check is internal — no catalogue call, no caller-declared hash |
| **D39** | Scale | Thousands of jobs are catalogue rows and bindings, not processes; runs are durable jobs bounded by per-run budgets; WIP limits, leases and `uq_run_live` are the concurrency controls |
| **D40** | Lean governance | No speculative aggregate: a table exists because a named procedure uses it and a metric reads it; the T0–T3 spine ships first; an unused aggregate is removed, not defended |
| **D41** | **Tool estate ownership** | **The conveyor owns tool access in full** — `tool`/`toolkit` versions, the release's tool grants, `tool_binding`, credential profiles, the `tool_call` ledger, and the broker that executes every call. There is no agent-side grant and no second tool path (owner, 2026-11-11). The grant names ops; the binding pins versions and credentials; both are conveyor rows |
| **D42** | **BYO tools** | A tenant may bring **OpenAPI toolkits** and **remote MCP servers**; the conveyor never executes tenant code and never accepts a caller-supplied URL at call time. Tenant tools are tenant-scoped, effect-classed and rate-limited; promotion to the platform catalogue is a development project with a platform review |
| **D43** | **Tool generation** | Development projects **generate tools** through a governed authoring pipeline: OpenAPI import, service scaffold, or a tool-request card → validation → security review → publication → binding. **Approvals are tenant-configurable and default to a human approval**; a destructive tool needs a named approver. The publishing job cannot widen its own effect ceiling. The same default applies to every approval and question (owner, 2026-11-11) |
| **D44** | **`nonagenticai_mcp_server`** | **Concepts borrowed, dependency refused.** The conveyor implements its own registry, broker, credential injection and call ledger; it never routes through `nonagenticai_mcp_server` at runtime. The mcp server remains the agent platform's gateway for its own backends; it is that platform's own roadmap, and the conveyor neither uses nor audits it |
| **D45** | **Tool effects and proof** | Every tool declares one of **read / write / destructive / spend**; a binding's ceiling narrows only; writes verify themselves with read-back checks and an idempotency key; destructive calls need a dry-run and the tenant's configured approvals **in every environment, defaulting to human dual control**; spend calls need a budget; a tool with a failing probe cannot be bound to new runs. **The kata runs as its own tenant**, so its autonomy policy never inherits the work tenant's (owner, 2026-11-11) |
| **D46** | **Procedure and prompt model** | A procedure is a sequence of prompt parts: each step is an action (PDDL), a tool call or a gate. The **internal agent** executes a PDDL action with a prompt assembled at run time from four sources — knowledge (domain/procedural), episodic memory, the PDDL request, and the curated tool list. Two **live** executor kinds: `procedure` and `internal_agent`, behind one internal `Executor` contract with an extensible kind (D61, accepted); no external executor today (V1 D22 amended) |
| **D47** | **SOP ingestion** | Procedure design and management is a first-class feature: a tenant supplies SOPs (PDF, web URL, other; single or batch); the conveyor harvests and curates the domain knowledge and converts the SOP into **procedural knowledge (the Procedural Knowledge Ontology)** and a **procedure draft with PDDL steps**. The same pipeline designs capabilities, agents and jobs. It uses the web/research tools (and `lean4_prover` where formal checking helps). Every SOP-derived artefact is a draft behind a human gate; an unreviewed SOP never binds a job |
| **D48** | **Scope** | The conveyor is a **general engine for intelligent work execution** for **project, continuous-line and line-management work**. It starts with a real **IT department — development and operations** — because it must develop and operate itself, then extends to any capability/department in any industry. **It does not do customer care**: that remains the agent platform's own product. Human-in-the-loop is configurable per tenant and may be offloaded to the agent platform over MCP with the agent's own autonomy configuration |
| **D49** | **Portfolio and programme** | A **portfolio** *was* defined as all projects and programmes in flight for a tenant — a read model over the rows with no portfolio row of its own; **superseded in part by D78 (2026-12-02): the portfolio is a first-class row holding programmes and solo projects**. A **programme** is *a set of projects with shared configuration and project-level dependencies*: its `shared_config` (knowledge pins, job families, approval-policy defaults, budget, cadence) is inherited by its projects, and `project_dependency` edges (`blocks \| needs \| supersedes \| informs`) are the dependency graph. A project may stand alone (owner, 2026-11-11) |
| **D50** | **Tenant configuration over code** | Almost everything is tenant-configurable: policies, thresholds, gate conditions, approval kinds, limits and autonomy. Every such value is a versioned tenant-scoped row with a platform default; the database model, the UI and the code accommodate it, and code implements mechanisms, never policy values (AP-10). Auto-merge is one instance: its conditions are configuration, not a hard-coded track record (owner, 2026-11-11) |
| **D51** | **Per-case decision configuration** | Laya thresholds are configured by each tenant per decision case: a platform `decision_policy` defines the case; a tenant `decision_policy_refinement` overrides the threshold/rule, fail action and optionally the laya inference config, and `laya_inference_config` pins model, params and timeout per tenant. Every decision records the policy, refinement and config versions it used (owner, 2026-11-11) |
| **D52** | **Metering** | Metering is fine-grained and shown at every organisational level: roll-ups at tenant, department/industry, programme and project; job-level cost; drill-down to run, step and individual call. Cost is derived at read time from `inference_call`/`tool_call`; `billing_service` remains the charging system and the conveyor reconciles to it (owner, 2026-11-11) |
| **D53** | **Procedural knowledge and process documents** | The **action space** (procedure steps in PDDL) and **procedural knowledge** (the published procedure itself: intent, ordered steps, actions, gates, declared outputs and failure branches) are two faces of the same procedure, never a separate relational ontology. The owner decision of 2026-11-19 removed the PKO store this decision originally specified; T16's re-scope implements RDF/OWL/Turtle as a **strata knowledge-pack import** whose job id is the procedure's `knowledge_pack_ref` — never read at runtime by the conveyor, which runs no RDF store, no graph store and no reasoner. BPMN 2.0, Visio and draw.io exports ingest on the same path into procedure drafts. Every derived artefact is a draft behind a review gate (owner, 2026-11-11; amended 2026-11-19; amended 2026-12-06: BPMN 2.0 is also a **model language** — the modelling face of the same procedure — while the procedure draft stays the single executable home, so a re-ingest supersedes the draft and a model row changes only through `models.*`) |
| **D54** | **Legacy kag and w2v** | Legacy kag is **rewritten in Rust**, not revived: every kag repo is archived and no kag/neo4j/hirag/karma deployment exists. The home of each capability — strata_ingest, strata_rag or the conveyor — is decided in `docs/SPEC_LEGACY_KAG.md`; neo4j, hirag and karma are explicitly undecided there. The w2v stage fleet **migrates into the conveyor and is rewritten in Rust**. Python sources may be re-architected rather than line-ported (owner, 2026-11-11) |
| **D55** | **Tenant asset authoring** | The platform can create **all tenant assets from tenant chat input and documents**: organisation, jobs, capabilities, procedures, knowledge packs, project templates, policies and tool requests. Every output is a draft behind a review gate; asset creation is dependency-ordered; a chat message or document can never grant a tool, widen an effect ceiling or change an approval policy. The asset matrix and first wave ship with T17 (owner, 2026-11-11) |
| **D56** | **Discovery tool** | `scientific_discovery` is not a separate service: the capability enters the catalogue as the **AHTAPol `discovery` :8807** toolkit, status `draft` until its slice deploys it and a probe passes. One name for one capability; no second discovery service is created (owner, 2026-11-11) |
| **D57** | **Live-estate classification and storage** | `video-compiler` :8200 **is a job tool**. `provisioning` :8546 stays control-plane automation used by the existing website and provisioning automation — not a conveyor tool. `modality-gateway` :8890 is generation infrastructure, folded into `mlx-api` (which may itself be rewritten in Rust) — not a job tool. `artifact_service` :8556 and `storage-api` :8391 are **not conveyor dependencies**: the conveyor writes and reads bytes directly to **MinIO** with tenant separation and shared platform use (§11.10) (owner, 2026-11-11) |
| **D58** | **Tool code in the conveyor monorepo** | The conveyor is **one large repo**: the platform plus every new or rewritten tool. A legacy Python service stays external and bindable as a toolkit until it is rewritten in Rust, at which point it joins the workspace. No tool is imported from `nonagenticai_mcp_server`; its two toolkits are reference only (owner, 2026-11-11) |
| **D59** | **Two tool paths, permanently** | The agent platform keeps its own gateway (`nonagenticai_mcp_server`) for its own backends; the conveyor broker serves conveyor jobs only. There is **no planned convergence** and the broker is not exposed to the agent. One ledger covers conveyor calls; the agent's calls are its product (owner, 2026-11-11) |
| **D60** | **AHTAPol and w2v scope** | The conveyor **covers the AHTAPol implementation and the w2v product** (owner, 2026-11-11 — "the conveyor will also cover the AHTAPol implementation"; every tool AHTAPol and w2v use is in the estate): their projects run as conveyor work and their services are estate toolkits. **AHTAPol is its own tenant, industry `health-technology-assessment`; w2v is its own tenant, industry `media`** — neither sits under `nonagentic`. The first engineering tenant remains `nonagentic`/software (owner, 2026-11-11) |
| **D61** | **Executor seam; external runtime deferred** | The conveyor keeps **one runtime**: `procedure` and `internal_agent` are two implementations of one internal `Executor` contract, and `executor_kind` is an extensible enum rather than a branch through the run path. **An external runtime is an explicit non-goal** until four conditions hold: a generic work-packet ingress returning per-step evidence the conveyor can verify (not outcome-level); governance at the boundary (a produce-only runtime, the conveyor ships); separate owners and roadmaps; and it beats the internal agent on the conveyor's own benchmark. D33/D44 stand — the agent platform is a front end, not a runtime — and D46's two live kinds stand. The product boundary is `/mcp`; only stateless infrastructure is shared (inference-router, strata, MinIO, tool backends). The seam preserves the option at near-zero cost (accepted 2026-12-10; proposed 2026-11-11, from the independent runtime review) |
| **D62** | **Programme definition and benefits realization (MSP)** | V2 adopts MSP's programme lifecycle as rows and gates. The **mandate, programme brief, blueprint, business case, refined vision and governance strategies** are `governed_asset` kinds on the programme-definition project. `benefit_profile` is the mandatory measurement record behind `project_register_item(kind='benefit')`; `benefit_link` carries the benefits map (output → capability → operational outcome → benefit → objective); `programme_tranche` carries the management/review unit, and its review is an approval with the baselines, benefit status and risk register as evidence; `benefit_transition` carries the baseline measurement, transition, post-transition measurement and legacy retirement. A benefit without baseline, target, method and owner is refused; a project does not start before the first tranche is authorised; the programme closes only with a realization plan naming post-closure measurement. The SRO, BCM, sponsoring group and programme board are positions with authority rows, not code paths (accepted 2026-12-10; proposed 2026-11-16, from the programme-architecture and benefits-realization review) |
| **D63** | **TOGAF ADM as an artefact-typed architecture capability** | The ADM is a capability before it is a project. The **Preliminary phase** establishes the architecture principles, the tailored `adm_profile`, the artefact standard and repository, the Architecture Board (`governance_body` with a charter and decision limits), governance and contracts, and the maturity and skills baseline. An `architecture` project walks phases A–H as WBS nodes; each phase's mandatory artefact set comes from the standard filtered by the profile, and each phase closes on an approved `architecture_contract` (Statement of Architecture Work, delivery contract, statement of intent, Request for Architecture Work). Every artefact is a typed row — **catalog, matrix or diagram**, with the common metadata, a phase and a plateau (PSA / HLD / SD) — whose entries and artefact-to-artefact links are rows, so the repository answers derivation, realization and reuse. The Requirements Catalog is continuous, with requirements typed `condition \| constraint \| assumption \| delta`. A compliance review records exactly one of the six standard levels, and a deviation is rejected, mitigated or waived with a named accepting owner and a reassessment date. A delivery project cannot pass design without the live contract that governs it; a phase-H review produces exactly one change request or kata candidate. Maturity (nine dimensions, 0–5) and skills (seven categories) are dated assessments, not assertions. No ArchiMate tool and no full conformance are claimed (accepted 2026-12-10; proposed 2026-11-16, from the TOGAF ADM and architecture-artefact standards review; amended 2026-12-06: the model layer carries ArchiMate 3.2, UML 2.5.1 and BPMN 2.0, validating profile legality and flow legality; official BPMN 2.0 schema validation is the CI instrument over authored sources, not a model-path claim, and a model row carries no executable semantics) |
| **D64** | **The real UI is the app; the pack is the public site and the reference** | Every V2 destination is a route in `apps/web` — Leptos CSR in the same binary on port 8930 — not a page in the design pack. The pack stays the public programme site at `/design/` and the reviewed design reference; a mock page is evidence of intent, never of implementation. Production screens read live rows and write only through registered actions; no fixture data ships. The V1 routes stand and the V2 destinations are added around them (proposed 2026-11-22, from the real-UI review) |
| **D65** | **Measure the real routes, not the mock** | The V2 coverage instrument (`scripts/build-v2-coverage.py`) resolves each §10.5 destination against `apps/web/src/app.rs` and its named Playwright spec. `exists` requires the real route **and** the spec; a V1 ancestor route may justify `extend`, never `exists`; the mock's page is cited as design reference only. A destination's verdict is therefore independent of the pack's page registry (proposed 2026-11-22, from the real-UI review) |
| **D66** | **Meetings are the decision forum** | Much of the organisation's high-level work — programme management, architecture, analysis, project management — is done in meetings between positions from different departments, and those meetings make the decisions. V2 models a meeting as a **card** (never a fifth unit and never a chat) whose agenda items resolve existing `approval` rows; `meeting_type` policy rows declare `agenda_sources[]`, required cross-department participation, quorum, the decision rule (`unanimous \| majority \| chair`), the evidence minimum, the decision window and the closed outcome set (`decision \| commitment \| action \| information \| deferred`); participants are `job_binding`s or humans with a typed position per item; each qualifying seat writes one `approval_decision` row (`via='meeting'`) on the linked approval, the item outcome derives from those rows by the type's rule, and the stricter of the meeting's rule and the approval's policy wins. Commitments become dependency edges or cards; actions become cards; minutes are a chaired `governed_asset(kind='minutes')` drafted from the rows. **The owner, and any human, holds a seat like any other** — invited, briefed, able to raise items, state positions, attach conditions, make a commitment for their seat, delegate it and record dissent, live in the meeting room or asynchronously from the web UI, Telegram or the agent front end over MCP. The LLM drafts agendas, pre-read packs and minutes; it never selects, decides, infers a position or marks attendance. Meetings are metered in participant-hours as a third D52 source, and a forum that produces no decision over a cycle is retired (owner, 2026-11-22) |
| **D67** | **The Gemba Walk is a candidate primary client** | The owner directs (2026-11-26) that a separate, game-style client may become the primary UI. It is built at `/walk/` from the same image and origin, with **all features and all functionality** — every read and every write through the existing action registry, no new table, action, event or port, and no fixture data. It is not a §10.5 destination and does not change the V2 coverage record (D65). `apps/web` remains normative until a measured parity gate — every §10.5 destination and every retained V1 route has a walk route and a Playwright spec asserting empty, error, happy and one refusal or write; every action in the frozen census is reachable and schema-rendered; the named write flows round-trip; accessibility and performance budgets are met — and the owner selects it. Primacy is then a runbook step with an old-route redirect map and a freeze/retirement path for `apps/web`; the surface is additive and the decision reverses without data loss until the app is deleted. **Supersedes in part** ADR 0013 decision 1 and D64 for this client only; the single action registry, the single decision store and the no-fixture rule are unchanged (owner, 2026-11-26) |
| **D68** | **The Gemba Walk has its own host and its own public client** | The owner directs (2026-11-27) that the game is a secondary UI that may become primary and must have its own Keycloak setup and `https://game.nonagentic.ai`. The walk is served at the game host's root (`/portfolio`, `/board/:id`), from the same image and service as the API, so the API is same-origin and no CORS is added; the operator origin's `/walk/*` returns a 308 to the game host. The game host is a router-level boundary: it serves only the walk tree, `/config.json` and the API, and refuses the operator surfaces (`/mcp`, `/design`, the operator index). A dedicated **public client `conveyor-game`** lives in the existing `conveyor` realm (not a new realm: that would duplicate users and break single sign-on), with PKCE S256, redirect `https://game.nonagentic.ai/*`, its web origin and the `conveyor` audience mapper; the API accepts an `azp` allowlist of exactly `{conveyor-web, conveyor-game}` while the configured audience remains `conveyor`. Production sign-in is part of the delivery and is proven with a real `conveyor-e2e` sign-in, not deferred. **Supersedes D67 in part** (the `/walk/` sub-site and the same-client default) and ADR 0021 decisions 1 and 4 in part; the parity goal, the action registry, the data model, the no-fixture rule and the primacy decision are unchanged (owner, 2026-11-27; ADR 0024; change request CR-WALK-001) |
| **D69** | **The delivery-item standard** | Every work package, and every run and step/attempt below it, carries a BDD user story (`As a …, I want …, so that …`), Gherkin acceptance criteria with a `@verify` per scenario, an INVEST Definition of Ready with six evidenced criteria, and an acceptance-criteria-based Definition of Done derived from the `card_done` gate's evidence. `work_package_spec` is the single home on the card; `cards.spec_get\|spec_put` read and write it; the DoR is refused at run start and the DoD at the `done` list, with typed 422 codes. The buildout's unit-issue contract is the same standard, and the public record publishes each unit's typed delivery artefacts — the story, the Gherkin scenarios, the INVEST rows and the DoD rows — never an issue body, an author or a private reference (owner, 2026-11-28; amended 2026-11-30). A meeting, coach or system card is not a work package and is outside the rule; a card type may add criteria, never remove one (owner, 2026-11-28) |

| **D70** | **One position graph, two chains** | A `position` is a seat with one command parent, in one of two chains: the **line** chain (tenant → department → job, permanent) or the **change** chain (portfolio → programme → project → work package, temporary). A parent must be in the same chain at the same or a broader scope (`422 position_scope_violation`), and a loop is `422 position_cycle`. A seat names its holder, so a decision records the seat and not only the user (owner, 2026-11-30) |
| **D71** | **The four org charts are projections, not four structures** | The whole-organisation, programme, project and work-package charts are one read of one graph filtered at its scope, with the line seats holding a RACI letter over the scope overlaid. There is one route with a scope switcher, and no chart is authored, so no chart can disagree with another (owner, 2026-11-30) |
| **D72** | **RACI names a position, with exactly one `A`** | `raci_assignment` names a position (never a user) per capability, department, programme, project and work package. Exactly one `A` per subject (`409 accountable_exists`), at least one `R` (`422 responsible_required`), and separation of duties is between seats: one seat as both is `422 dual_control_same_holder`, while a tenant with exactly one active human member may hold the `A` and the `R` on two seats that member occupies. This is the general form of D-T1's `implementer_id` rule, not a second rule, and the implementer pin carries the same sole-member exception (owner, 2026-11-30; sole-holder exception owner, 2026-12-01) |
| **D73** | **Position authority refines the meta-role default, and only downward** | `position_authority` resolves before §6.7's matrix and the compiled `Scope::granted_to`. A position may withhold what the meta-role allows and may never grant what it withholds (`409 authority_escalation_denied`) — §4.2's "lower a limit, never raise it" extended from limits to decisions (owner, 2026-11-30) |
| **D74** | **Delegation is time-boxed and never moves the seat** | `position_delegation` transfers one authority class until its `ends_at` and expires on its own; the resolver ignores a lapsed delegation, so no sweep is needed and no delegation can be forgotten into permanence (owner, 2026-11-30) |
| **D75** | **Messaging is recorded, and never decides** | A `message` is a note attached to a subject, in a thread that resolves into a card or an approval. It amends §6.6 rule 1 (the handoff is still a card) and rule 6 (escalation is the chain). A note to a vacant seat is `409 position_vacant`, a thread spends the work's run budget, and no note moves a card or creates a second decision store (owner, 2026-11-30) |
| **D76** | **The escalation path is computed, not described** | An escalation resolves to the lowest ancestor in the chain holding the decision class, or refuses `409 no_authority_in_chain`. `charter.escalation path` becomes advisory; the chain is authoritative. This replaces §6.6 rule 6's hardcoded order (owner, 2026-11-30) |
| **D77** | **The sole-holder waiver** | A tenant with exactly one active human member may record `self_approval = allowed` on a governance gate; that human may then decide the gate, and the decision records `sole_holder_waiver: true` in `via`. The waiver is inert the moment a second human joins; the quorum and §11.4's destructive-ops floor are untouched (owner, 2026-12-01) |
| **D78** | **The owner's 2026-12-02 core mechanics** | The owner re-scopes five mechanics (2026-12-02; the measured backlog is `docs/plans/inception/GEMBA-WALK/11-backend-feature-inventory.md`, U1–U16). **Portfolios:** a tenant runs one or more first-class portfolios; each holds programmes and solo projects; a programme holds projects; a project belongs to exactly one portfolio, through its programme or directly as a solo project (`portfolio_id` on `programme` and `project`; a solo project has `portfolio_id` and no `programme_id`); the in-flight set is a read over the portfolio's members. **Presence and live run interaction:** a tenant presence read and stream, stop via `runs.cancel`, and a `runs.nudge` that pauses the executor at the next step/tool boundary, injects the steering message and resumes; agent-to-agent messaging uses the collaboration layer. **Andon:** global per tenant today, with a `scope_kind`/`scope_id` model that is tenant-configurable for future floor, group, agent, portfolio, programme, project and work-package scopes. **Full stack:** kata target surfaces extend to the application, cluster and host; operations monitors the whole stack the conveyor runs on, including its deployed dependencies, with two-tier access (platform operators see the estate; tenant operations seats see a redacted health summary plus their own app and runs). **Collaboration:** the §6.6/§6.8 mechanics stand; the structured requests, message threads and three queues are completed in U14. The detail is designed in U2, U3, U8, U11, U14 and U15; this decision records the requirement, not a built state. **Supersedes D49 in part** and amends the andon scope and kata surface lists (owner, 2026-12-02) |
| **D79** | **SAFe 6.0 as the conformance target, with the Large Solution level excluded** | V2 pins the output standard's framework families to editions — **SAFe 6.0**, TOGAF 10, MSP 5th edition, PMBOK Guide 7th edition, SPEC V2 and 03-DELIVERY — and makes the SAFe claim machine-checked at three levels. **L1 rows:** every SAFe concept in §8.2 is a typed row (value stream, tranche-as-ART, team membership, epic/feature/enabler/story, PI objectives, ROAM risks, confidence votes, strategic themes, value-stream budgets, business capability, non-functional requirements and the architectural runway) or an explicit exclusion. **L2 gates:** every value-boundary gate is an enumerated `gate_kind` with its boundary, and an unknown gate auto-registers as boundary `other` rather than bypassing the vocabulary. **L3 measures:** the output standard's `standards` block declares each template's edition and a concept→implementation map; `framework_targets.rs` refuses an `implemented` claim that does not resolve to a migration table or a registered action, and asserts the required concept set is complete. The **Large Solution** level (solution trains, solution intent, supplier coordination) is excluded as correct scoping for a single-value-stream programme, and the exclusion is stated in §8.2, §8.6 and the concept map. The AI-agent `capability` aggregate keeps its name; `capability` is the one definition with two usages — the business capability catalogue (24 defined, 24 active once C-U1 (#3147) lands, `C-11` opened with M3 on 2026-12-27, seven seeded default domains) and the AI-agent run capability — and the legacy `business_capability` table remains until DU4 (#3165) drops it after one release with no reader; it is not a capability catalogue. (proposed 2026-12-05, from the SAFe 6.0 conformance review; the programme tranche is the ART and a tranche is a topic/area grouping of projects — owner model, 2026-12-05) |

| **D80** | **The scope envelope** | The conveyor is **one multi-agent framework** that carries the whole outcome chain — strategy, tactical programme and architecture management, operational project execution, operational work-package completion — and applies MSP/TOGAF/SAFe/PMP the way a human organisation does, for its own estate and for the product applications its tenants own (§0.1–§0.2). A capability is in scope when it is a registered project with a plan and an owner; the coverage record, not this decision, states whether it is built (owner, 2026-12-13) |
| **D81** | **The agent platform is a separate consumer** | The agent platform stays a **separate product and an MCP consumer** of the conveyor; it also powers the raisemytickets.com conversation. Conveyor absorbs none of its runtime, holds no runtime dependency on it and keeps no second decision store; **D59 stands**. Reaffirmed against the reading that "include the agent platform" meant runtime absorption (owner, 2026-12-13) |
| **D82** | **Product applications and the web-presence boundary** | merqi.nl, raisemytickets.com, the w2v estate and future tenant applications are **product applications** whose marketing, sales and website content the conveyor authors and publishes. Website scaffolding and hosting are a **separate shared harness** that the conveyor does not own; the web-presence project (W1) is the boundary. This amends M5C's "never deploys" to "does not own the harness; it publishes content into it" (owner, 2026-12-13) |
| **D83** | **Three interaction surfaces** | The only user surfaces are the **Leptos web UI** (`apps/web`), the **Bevy Gemba Walk** (`apps/walk`) and **MCP** (`/mcp`). Every other client, including a conversation product, is a consumer of one of them; no fourth surface is added without a decision (owner, 2026-12-13) |
| **D84** | **Content scope stands at D7** | The multimedia scope is text/documents, stills, audio and website content; **video and render production stay deferred**. "All multimedia content necessary" is read as D7's set for the pull-based marketing and sales work; a video capability needs a new owner decision (owner, 2026-12-13) |
| **D85** | **Configuration is an evaluation subject** | Roles, jobs, processes and procedures join prompts, runs and retrieval as **eval subjects** (the `eval.subject_kind` CHECK allows `completions`, `copilot`, `process`, `external`, `agent_run` and `prompt`, the sixth kind added by `migrations/0221_eval_prompt_subject.sql`; a `prompt` subject requires `eval.prompt_ref` to pin `<key>@<version>` and enters through `completions.create`; **memory as an eval subject is proposed and not wired** — no `memory` subject kind exists): a configuration change is measured with a frozen instrument, a held-out case and a noise band before adoption (AP-04), and the eval subject table in the knowledge workbench is extended by one row per subject family (owner, 2026-12-13) |
| **D86** | **CMMI-5 by design** | Telemetry → configuration improvement is a **standing programme capability**, not an occasional campaign: process-performance baselines, causal analysis on the measured deviation, a versioned configuration change, and an adoption decision recorded against the measurement. The instruments exist (evals, benchmarks, hillclimb, inference ledger, metering); C1 makes the loop a standing project measured from day 1 (owner, 2026-12-13) |
| **D87** | **Data governance and management is a standing project** | C2 — Data governance and management is registered as a standing project in the maturity track at tranche 15: the data maturity roadmap orders four data units — metadata management (#2781), data governance (#2782), data lineage (#2783) and master data management (#2784) — and the application-surface unit (#2796) over the full data scope of the measured review (`docs/plans/architecture/data-architecture-review.md`), with no second store and no shadow history (D37). Its plan is `docs/plans/maturity/C2-data-governance-and-management.md`. The owner approved the project row on 2026-12-15, answering the roadmap §8 open question (owner, 2026-12-15) |
| **D88** | **A2UI Basic Catalog is the canvas language** | The canvas renders the A2UI 1.0 surface language with the Basic Catalog (`https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json`): the four envelopes (`createSurface`, `updateComponents`, `updateDataModel`, `deleteSurface`), the 18 Basic components, `{"@path": "/json/pointer"}` bindings, a `Button`'s `action: {event: {name, context}}` and the canonical `{locale, direction}` metadata dialect. The conveyor owns the emitter, validator and Leptos renderer with no runtime dependency on another implementation, and hand-written markup outside the catalog is not accepted (§6.9; ADR 0040) (owner, 2026-12-18) |
| **D89** | **Seat-bound conversations compile from the seat's release** | A conversation may name a position seat; a seat turn compiles from that seat's binding release (recipe, model, knowledge pins) over the conversation subject's rows with no `run` row, records `prompt_ref`/`version`/`sha256` in `inference_call`, and runs tools as the seat's agent principal over the intersected surface (`agent_surface` ∩ release grants ∩ `job_authority` ∩ `position_authority`). An unauthenticated or unauthorised caller and an absent, unbound, ambiguous or non-conversational seat are refused with their distinct refusals (`seat_not_found`, `seat_not_bound`, `seat_not_conversational`, `seat_ambiguous`) and never answered by the generic copilot; a conversation with no seat keeps the generic copilot compile (owner, 2026-12-18) |
| **D90** | **The surface is a descriptor hydrated from live rows** | The turn meta carries only a pointer `SurfaceRef {surface_id, kind, subject_kind, subject_id}`; the A2UI document is never stored on the turn. The server re-emits the surface from live rows at request time, events on the subject topic make the canvas re-fetch, and a surface action is validated against the event declared on the named component of the current surface (`422 unknown_surface_action`) and dispatched through a static `(kind, event)` map; the surface never widens authority, a ceiling or an approval (§5.7) (owner, 2026-12-18) |
| **D91** | **Intake on `project_request` with one narrowing autonomy ceiling** | A request conversation carries objective, `size_estimate` (`xs\|s\|m\|l\|xl`), `complexity` (`low\|moderate\|high\|unknown`), `autonomy` (`off\|assist\|approval\|automatic`), outputs, `stage` and `scope_kind` (`programme\|project`) on `project_request`; clarification is an approval of kind `project_request.clarify`, approve requires objective, outputs, size, complexity and autonomy at stage `proposed`, and promote creates the programme or project, writes the `autonomy_ceiling` and turns a project's outputs into deliverables. The effective autonomy is the strictest of the `capability_autonomy` ceiling (when set), the programme ceiling and the project ceiling — narrow only — and is enforced at the invocation/agent-run gate: `off` refuses write effects (`403 autonomy_ceiling`, reads stay open), `assist` and `approval` require an approved approval naming the action (a proposal under `assist`, the tenant quorum floor under `approval`), and `automatic` proceeds within the seat's grants; an unset scope ceiling leaves existing behaviour unchanged (owner, 2026-12-18) |
| **D92** | **The definition meeting is board-async contribution over approval rows** | The manager selects the expert panel from the request's size, complexity and outputs, schedules a `programme_definition` or `project_definition` meeting (convener = the manager's job binding; attendees = the expert role bindings and the requesting user; the meeting is a card) and assigns each expert a contribution card through local in-transaction helpers (the same semantics as `cards.create` and `cards.assign`; board async — the bound run starts and the result lands as an artefact on the card). The manager drafts the definition as governed assets, a WBS draft and the output list, raises approval `kind='project_request.definition'` and opens the meeting with an agenda item resolving that approval; the user's feedback and position are recorded, the manager revises, `close_item` writes the decision arithmetic (`via='meeting'`) and approve + promote closes the intake. No second decision store and no in-meeting agent runtime (owner, 2026-12-18) |
| **D93** | **Agent-to-agent communication stays on the board** | Expert-to-manager contribution travels as a card handoff and its result artefact; a meeting's positions are the deliberation; an asynchronous question from the chat surface creates a card assigned to the addressed agent's binding (or an approval when a decision is needed) and the answer returns to the conversation. No new cross-seat message path is added; a test asserts the intake and definition flow creates zero `message` or `message_thread` rows between positions (owner, 2026-12-18) |
| **D94** | **Conversation and meeting stream scopes, with a closed unmapped-topic fallback** | A new `conversations:read` scope is added. SSE topic scopes map `conversation` → `conversations:read`, `meeting` → `projects:read`, `project_request` → `requests:read` and `project` → `projects:read`; a topic with no mapping requires `events:read` instead of being admitted to every authenticated caller. The chat rail subscribes to `conversation:{id}` and the subject topic, the meeting room to `meeting:{id}`, and a `403` stops the client retry and is shown as a refusal (owner, 2026-12-18) |
| **D95** | **Ask-via-board runs under the caller's authority and requires `cards:write`** | The asynchronous question route (`POST /api/copilot/conversations/{id}/ask`) creates its question card, `board_question` artefact and bound run through `cards.create` and `cards.assign` under the signed-in caller's own authority — never a seat, service or internal principal, so the chat surface never widens authority (§5.7). `cards:write` is held by admin and kata_executor, not by `member`, so a caller without it receives the action's RFC 9457 `403 action-forbidden` from `cards.create` before any card, run, link or user turn exists; when `cards.assign` refuses after the card was created, the card is left archived and the `board_question` artefact deleted best-effort, with no run, link or user turn written and the refusal returned unchanged. The rail shows that refusal (CD-5.1) |
| **D96** | **Request edits are status-guarded and clarification is idempotent** | `project_requests.update` edits only a `draft` or `rejected` request: `approved`, `promoted` or `expired` is refused `409 request_not_editable` after the row is read and before the `If-Match` version comparison (any version on a locked request is 409, not 412), while a stale version on an editable row stays 412. `project_requests.clarify` reuses an existing pending `project_request.clarify` approval when `missing_fields` and `question` match (same approval returned, no new row or event), refuses a differing pending ask `409 conflict` naming the existing approval id, and opens a fresh question only after the pending approval reaches a terminal status (CD-5.5, CD-5.6) |
| **D97** | **Definition meeting normalisation and deterministic lookup** | Meeting-type names in `binding_convenes` are compared trimmed on both sides; the canonical `meta.convener_meeting_types` list is authoritative when present, and legacy `meta.authority` meeting-type names are harvested only when the canonical list is absent (deduplicated, deterministic order). The definition lookup for a project or programme subject is deterministic across all linked requests (a request with a pending definition approval first, then the newest linked request ordered by `updated_at DESC, id DESC`), request-scoped for a `project_request` subject, and `definition_start`/`definition_synthesize` refuse a complete draft at another stage by naming the stage they need (`proposed`) and the stored stage (CD-5.7–CD-5.10) |
| **D98** | **Ask answers on chain/step failure and a bodyless success** | Every terminal run-failure transition, including the direct workflow-node failure (class `workflow_failed`, detail `a workflow node failed`) and process-step failure sites, returns the failure answer `The agent could not answer: <class>: <detail>` to the ask-linked conversation in the same transaction as the run failure (CD-6.1). When an ask-linked run finishes `succeeded` (through the executor's finish path or `runs.finish`) and its last step output carries no string `body`, the conversation still receives the fixed answer `The agent finished the run without a recorded answer.` through the run-id-keyed answer helper; a recorded body remains the answer (CD-6.2) |
| **D99** | **Programme progress surface** | The `progress` surface supports the `programme` subject: the title is the programme's name, `open_url` is `/portfolio/{id}`, and the items come from the programme's rows, falling back to a `Current phase` item carrying the programme's status when nothing richer exists (the same fallback shape as the project arm); it returns none only when the programme row is absent for the tenant (CD-6.3) |
| **D100** | **PF-1 v5 principles catalogue — AP-01…AP-33** | Adopted 2026-12-19 (owner decisions R-01/R-02; owner direction 2026-12-20: full redo of the principles catalogue in one fresh `AP-01…AP-33` sequence — 20 core principles and 13 data principles — with the repo-wide citation re-key and citation lint, #3146). The one governed architecture-principles catalogue is PF-1 v5, `architecture_artifact(type='principles_catalog')` `01a29265-dc42-7a32-9421-fda93f18518e` (artifact_version 1, live row version 2, approved 2026-12-20 by conveyor-approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, document `01a2757c-9199-7578-9358-31365340f499`), project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`, phase preliminary, plateau psa, superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` (superseded 2026-12-20); its hash-bound snapshot is `docs/architecture/principles/catalogue.v5.json` and §3 of this document is the checked projection. The retired old ids — the earlier proposed `AP-01…AP-20`, `SPEC P1…P11`, `PF-1 v4 P1…P10`, `DP-1…DP-13` — resolve through the old-to-new crosswalk recorded beside this decision at the end of §15.1 |

**D70–D76 are adopted (owner, 2026-11-30).** They record the recommendation prepared for issue #1070. The owner's
instruction in the 2026-11-30 session approved this lane on the owner's behalf, and the table rows carry the owner
date; no separate `approved_by` or approval row is written. **D77 is adopted by the owner's 2026-12-01 decision**
("we have to be able to deal with a 1 user tenant"), recorded from the session's question and answer; it extends
§5.4/AP-03 for the one-human tenant only and is built by #1197. **D78 is adopted by the owner's 2026-12-02 direction**
(the five core mechanics); it supersedes D49 in part and records the requirements the units design. **D88–D94
carry the owner's 2026-12-18 direction** on the conversation surface, the A2UI canvas, seat-bound conversations,
project-request intake and the definition meeting (ADR 0040). **D95–D97 carry the session-5 coordinator
decisions of 2026-12-18** (CD-5.1, CD-5.5–CD-5.10) on the conversation-surface lane — ask-via-board caller
authority, request edit and clarification guards, and definition-meeting normalisation and lookup — refining
D91–D93 without changing D88–D94's scope. **D98–D99 carry the session-6 coordinator decisions of
2026-12-18** (CD-6.1–CD-6.3) on the same lane — the chain/step failure and bodyless-success ask answers, and
the programme progress surface — completing D88–D97 without changing their scope.




#### D100 crosswalk — old ids to AP-01…AP-33

<!-- principles-crosswalk:start -->
Adopted 2026-12-19 with PF-1 v5 (`01a29265-dc42-7a32-9421-fda93f18518e`), approved 2026-12-20 on the live record, superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`; the old ids are retired.

| Legacy source | Old → new |
|---|---|
| Proposed v5 namespace | AP-01→AP-01, AP-02→AP-02, AP-03→AP-03, AP-04→AP-04, AP-05→AP-05, AP-06→AP-06, AP-07→AP-07, AP-08→AP-08, AP-09→AP-09, AP-10→AP-10, AP-11→AP-11, AP-12→AP-12, AP-13→AP-13, AP-14→AP-14, AP-15→AP-15, AP-16→AP-16, AP-17→AP-17, AP-18→AP-18, AP-19→AP-19, AP-20→AP-20 (re-authored in the fresh 33-entry sequence) |
| SPEC_V2 §3 | P1→AP-11, P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10 |
| PF-1 v4 | P1→AP-11, P2→AP-12, P3→AP-13, P4→AP-14, P5→AP-15, P6→AP-16, P7→AP-17, P8→AP-18, P9→AP-19, P10→AP-20 |
| Data principles (DP) | DP-1→AP-21, DP-2→AP-22, DP-3→AP-23, DP-4→AP-24, DP-5→AP-25, DP-6→AP-26, DP-7→AP-27, DP-8→AP-28, DP-9→AP-29, DP-10→AP-30, DP-11→AP-31, DP-12→AP-32, DP-13→AP-33 |
| Data architecture Phase C | P1→AP-21, P2→AP-22, P3→AP-23, P4→AP-24, P5→AP-25, P6→AP-26 |
| Data architecture review §3.1 | P7→AP-27, P8→AP-28, P9→AP-29, P10→AP-30, P11→AP-31, P12→AP-32, P13→AP-33 |
| Design fixture (docs/design/v2.js) | P-01→AP-11, P-02→AP-17, P-03→AP-10, P-04→AP-20, P-05→AP-03, P-06→AP-04 |
<!-- principles-crosswalk:end -->


### 15.2 Open questions at review

**Resolved 2026-11-11 (owner, second review):** #1 portfolio and programme (D49); #3 laya thresholds (D51); #4
auto-merge and every gate condition (D50); #7 metering (D52); #8 legacy kag (D54); #9 external-source migration
(D54); #12 n8n (closed); #13 PKO depth (direction fixed in D53). Resolved in the first review: #2 (D33), #5
(D45/D48), #10 and #11 (the agent platform's own product, D33/D44). **Resolved 2026-11-11 (owner, third review):**
the discovery tool is the AHTAPol `discovery` :8807 draft (D56); the live-estate classification and direct MinIO
storage (D57); tool code in the conveyor monorepo (D58); the two tool paths stay separate permanently, re-closing #11
under D59; AHTAPol and w2v are conveyor-covered, each its own tenant and industry (D60). **Accepted 2026-12-10 (owner)
(D61, from the independent runtime review):** the runtime split with the agent platform is
closed — one runtime, two live executor kinds behind an internal seam.

1. ~~Programme vs portfolio.~~ **Resolved (D49; amended by D78):** a **portfolio** is a first-class row holding
   programmes and solo projects; the in-flight set is a read over its members; a **programme** is a set of projects
   with shared config and project-level dependencies.
2. ~~Catalogue home.~~ **Resolved:** the conveyor owns the catalogue, the release and the binding (D33); there is no
   manifest contract.
3. ~~Laya model and thresholds.~~ **Resolved (D51):** thresholds are tenant configuration per decision case, with a
   tenant-scoped laya inference config; platform defaults apply where a tenant sets nothing.
4. ~~Auto-merge policy.~~ **Resolved (D50):** every gate condition — track record, path scope, reviewer requirement,
   expiry — is a tenant configuration row; the database model, the UI and the code read the policy. The default is
   off; there is no hard-coded track record.
5. ~~Ops write scope in v1.~~ **Resolved:** the full write set (restart, scale, rollback, flag flip) ships; autonomy
   is tenant-configured, defaulting to human approval (D45/D48).
6. **First job set.** The departments in §4.6 are the proposal; the first jobs and their charters are authored in
   T0/T3, not generated. The first real job remains conveyor maintenance; the first department set is IT development
   and operations (D48). **Decision (2026-12-10, owner): accepted** — resolved: the first job set is IT
   development and operations, with conveyor maintenance first.
7. ~~Metering.~~ **Resolved (D52):** fine-grained metering with roll-ups at tenant, department, programme, project
   and job, and drill-down to run, step and call; cost derived from the ledgers; reconciled with `billing_service`.
8. ~~Legacy kag.~~ **Resolved direction (D54):** a Rust rewrite; the home of each capability — including neo4j,
   hirag and karma — is decided in `docs/SPEC_LEGACY_KAG.md`; until that spec lands no legacy kag service is a
   conveyor tool.
9. ~~External source migration.~~ **Resolved direction (D54):** migrate or rewrite into the conveyor's estate;
   re-architecture is allowed where a line-port would not fit; external sources stay behind services until then.
10. ~~mcp_server migration.~~ **Closed:** the mcp server is the agent platform's own gateway; it is outside the
    conveyor's model (D44). There is no migration to plan.
11. ~~Agent-side tool calls.~~ **Closed:** the agent front end's own tool calls are its product; only calls through
    the conveyor broker enter the `tool_call` ledger (D41/D44).
12. ~~n8n legacy visibility.~~ **Closed:** n8n is reference only — a previous design that is superseded. No
    operations job reads its execution history; it is not a tool.
13. ~~Procedure ontology depth.~~ **Resolved direction (D53, amended 2026-11-19):** procedural knowledge is the
    published procedure itself; the action space is its PDDL steps, and RDF/OWL ingestion produces a strata
    knowledge pack the procedure pins (`knowledge_pack_ref`) — there is no relational ontology store. How deep the
    procedure/step model goes and whether `lean4_prover` checks are mandatory for a procedure class are decided by
    the first T16 pilots.
14. **Tenant asset authoring — first wave.** D55 fixes the concept; which asset types ship first, the review depth
    per asset type, and whether a dedicated setup project type is needed are decided in T17.
    **Decision (2026-12-10, owner): deferred** — trigger: T17 (tenant asset authoring first wave).
15. **w2v migration order.** D54 fixes that the stage fleet moves into the conveyor and is rewritten in Rust; which
    stage migrates first and how the live fleet and the rewrite coexist are decided in `docs/SPEC_LEGACY_KAG.md`.
    **Decision (2026-12-10, owner): deferred** — trigger: `docs/SPEC_LEGACY_KAG.md` (w2v migration order).
16. **Programme shared-config keys.** T1 authors the first key set; which keys a programme may lock and which a
    project may override is tenant policy. **Decision (2026-12-10, owner): deferred** — trigger: T1 (programme shared-config keys).
17. **`artifact_service` compatibility.** D57 removes the dependency; whether V1's `artifacts.list` callers move to
    the MinIO adapter inside T13, or a temporary shim is kept, is a T13 implementation decision.
    **Resolved (#450, 2026-11-19):** `artifacts.list` reads the conveyor's own document/object catalogue; no shim.
18. **`mlx-api` consolidation.** `modality-gateway` folds into `mlx-api`, which may be rewritten in Rust; the owning
    repo, the rewrite order and how the w2v stages call it are decided with the w2v migration (`SPEC_LEGACY_KAG.md`).
    **Decision (2026-12-10, owner): deferred** — trigger: the w2v migration / `SPEC_LEGACY_KAG.md` (mlx-api consolidation).
19. ~~AHTAPol and w2v tenant shape.~~ **Resolved (D60):** AHTAPol is its own tenant with industry
    `health-technology-assessment`; w2v is its own tenant with industry `media`. Neither sits under `nonagentic`.
    The **first AHTAPol job set** is still authored with its implementation spec. *Job set open.*
20. **`discovery` :8807 build slice.** The toolkit is `draft`; which slice builds the service (the AHTAPol
    implementation or a conveyor tool slice), and the first job bound to it, is settled when that slice opens.
    **Decision (2026-12-10, owner): deferred** — trigger: the discovery :8807 slice.
21. **Runtime split with the agent platform.** **D61's direction (from the independent runtime review):**
    the conveyor keeps one runtime; two live executor kinds sit behind one internal contract, and an external
    runtime is deferred until D61's four conditions hold. The product boundary stays `/mcp`; only stateless
    infrastructure is shared (inference-router, strata, MinIO, tool backends). **Decision (2026-12-10, owner):
    accepted** — resolved through D61's acceptance: the runtime split is closed as proposed there.

---

## Appendix A — Vocabulary

| Term | Meaning | Not to be confused with |
|---|---|---|
| **Industry / department / job** | the organisational placement of a position | a tenant, a project, a card |
| **Job** | a configured position with a charter, capability binding, procedure, inference config and authority | `capability` (an ability), `capability_agent` (a conveyor-local executor config) |
| **Capability** | what the organisation can do (design, build, test, govern, operate) | a job (who does it) |
| **Procedure** | executable documentation: ordered steps, each an action + optional gate | a job (the position), a run (one attempt) |
| **Card** | the work package; the unit of assignment | a run (one execution), a conversation turn |
| **Run** | one attempt at a card through an executor | a job (the position), a card (the assignment) |
| **Executor** | the mechanism that executes a run: `procedure` or `internal_agent` behind one contract | a job (the position), a runtime backend |
| **Approval** | a decision/gate; a question is an approval | a comment, a notification |
| **Meeting** | the decision forum: a card whose agenda items resolve approvals, with typed participants and positions | a chat, a kanban board, a single approval |
| **Position (seat)** | §4.7's row: a chain (`line`\|`change`), a scope, an optional job, one parent, a holder and an authority set; the unit every chart, RACI letter, delegation and escalation names | a meeting stance, a user account |
| **Meeting position** | a participant's recorded stance on an agenda item, with rationale, conditions and an optional commitment | a seat, a comment, a vote count |
| **Line chain** | the permanent seats: tenant → department in declared order → job | the change chain, a project's WBS |
| **Change chain** | the temporary seats: portfolio → programme → project → work package | the line chain, `project.programme_id` (a placement, not a chain) |
| **Org chart** | a projection of the position graph at one scope (whole organisation, programme, project, work package) | a stored structure, a separate table |
| **RACI** | the assignment of Responsible / Accountable / Consulted / Informed to seats per subject: exactly one `A`, at least one `R`, and no holder as both | a role, a gate, an approval |
| **Delegation** | one authority class transferred to another holder until a date, never the seat | a reassignment, a role change |
| **Chain of command** | the ancestor path from a seat to its chain's root, from which an escalation resolves | a reporting tree drawn by hand, a charter's prose |
| **Note** | a `message` attached to a subject in a thread; informs, asks, answers or notifies | a handoff (a card), a decision (an approval), a comment on a card |
| **Commitment** | a promise made by a position in a meeting — what, by whom, by when, under what condition — turned into a dependency edge or a card | an action (assigned work), an approval (a decision) |
| **Binding** | the join of a job to its immutable release, capability, procedure and executor | the release row itself |
| **Portfolio** | a first-class row holding programmes and solo projects; the in-flight set is a read over its members | its in-flight view |
| **Programme** | a set of projects with shared configuration and project-level dependencies; carries budget and cadence | a project (a temporary endeavour), the portfolio row it belongs to |
| **Kata** | a system-improvement job using the six Gets | a bug fix, a retry |
| **Coach** | the flow-protection job; triage + bounded remedies | a PM (plan and scope) |
| **Laya** | the System-1 calibrated choice/score/noul model | an LLM (generation) |
| **Tool** | one typed callable operation on a backend (`<service>.<operation>`) | a conveyor action, a capability |
| **Toolkit** | an immutable, versioned bundle of one service's tools | a package, a repo |
| **Tool binding** | tenant-scoped access to pinned toolkit versions with an effect ceiling | a tool grant (the release's op allowlist) |
| **Tool call** | one audited invocation through the broker | an `action_invocation` |
| **Storage adapter** | the conveyor's own MinIO client with tenant-separated prefixes and sealed credentials | `artifact_service`, `storage-api`, an S3 key in a prompt |
| **Effect class** | read / write / destructive / spend — the gate a call must pass | a role scope |
| **PDDL** | Planning Domain Definition Language — the notation a procedure step is written in | a prompt, a task description |
| **Action space** | the PDDL step: an action with preconditions and effects over typed facts, inside a procedure | a packed domain knowledge set (the procedure names its pack) |
| **Procedural knowledge** | the published procedure itself — intent, ordered steps, actions, gates, declared outputs and failure branches — versioned and pinned by a run | a separate ontology store (removed by the owner decision of 2026-11-19) |
| **Decision policy refinement** | a tenant's versioned override of a platform decision case (threshold/rule, fail action, laya config) | the platform `decision_policy` itself |
| **Authoring** | the job family that drafts tenant assets from chat input and documents | a chat assistant (it drafts; it never publishes) |
| **SOP** | a standard operating procedure a tenant supplies (PDF, URL, document) and the conveyor converts | the procedure itself, a prompt |
| **Continuous line** | standing, repeatable work (operations) as opposed to a temporary project | a project (a temporary endeavour) |

## Appendix B — V1 decisions: retained, amended, superseded

| V1 decision | V2 status |
|---|---|
| D1–D5, D7–D17 (build location, parity, scope, UI, data, cutover, procedures, API, identity, channels) | **Retained** |
| D6 (n8n later — in-app engine + `egui_xyflow` editor) | **Retained in V1, clarified by V2**: V1 S13 owns the in-app engine and the internal agent loop (`agent.run`) and re-authors the flows as procedures; V2 uses that engine as its procedure executor. The n8n product itself is reference only — a superseded design, not a tool (owner, 2026-11-11) |
| D18 (agent interface via `mcp_server`) | **Already superseded by V1's own D19** (2026-11-08); the surviving rule — a question is an approval — is carried into §6.6 |
| D19 (agent calls the conveyor's `/mcp`) | **Retained**; the agent platform is a user-interaction front end over MCP (D33) |
| D20 (capability/knowledge/memory) | **Extended** by D28 (organisation layer), D33 (ownership), D36 (lessons), D37 (metrics). One clarification: the conveyor owns the job release and its knowledge pins; there is no second copy in the agent platform |
| D21 (MCP tasks) / D22 (executor model) | **D21 retained. D22 amended by D46; D61 (accepted) adds the seam**: two live executor kinds (`procedure`, `internal_agent`) behind one internal `Executor` contract, with an extensible kind (D61 accepted 2026-12-10); the external agent executor is retired; an external runtime is a non-goal until D61's conditions hold; the conveyor never depends on `agent` |
| D23 (inference ledger/prompt audit) | **Retained**; D30 adds the decision ledger beside it |
| D24–D27 (benchmark, eval, hillclimb, compiled prompts) | **Retained**; they are the instruments D32/D37/AP-04 rely on. D27 governs every prompt the conveyor runs, including the internal agent's (§7.7) |
| D19's statement that `nonagenticai_mcp_server` remains the agent platform's gateway for every other backend | **Retained for the agent platform; amended for the conveyor** by D44: the conveyor implements its own broker and never routes through it |
| D14 (adjacent services — `artifacts` not absorbed) | **Amended by D57**: `artifact_service`/`storage-api` stay outside, but the conveyor does not call them for its own bytes — it uses MinIO directly under tenant prefixes |
| No V1 decision is superseded **by V2** | D18 was superseded by V1's own D19; D6 is clarified (V1's in-app engine is the executor; the n8n product is reference only); D14 is amended by D57; V2 adds D28–D100 and does not re-open the V1 build |

## Appendix C — What we carry from the old design, and what we delete

**Carried (concepts):** PM owns the project structure and is the only project writer after the request; per-phase and
per-artefact sign-offs; WIP limits on ready/doing; one coach card per interruption; the closed remedy set; the six
Gets; unique open kata signature; a failed kata keeps the andon cord until a person releases it; "no data, no
improvement"; measure live callers before deleting anything. One deliberate change: the old kata could not touch
**procedures** (measured 0 of 334 active flows); V2's procedures are first-class and kata may change them — the old
exclusion was a measurement of zero use, not a principle.

**Deleted (mechanism):** Planka as the state owner; 280 generated card-type × list flows; the flow generator; four
`wf_*` types; the open-ended coach LLM rung; kata pausing the whole conveyor for 30–45 minutes; duplicate card birth
(non-idempotent plumbing); 35 uncovered error exits; the Python substrate.

**Measured evidence:** E32 duplicate card birth; 35 uncovered error exits E1–E35; the kata record showed no kata
closed (the source records a moving count — 9, then 10, then 11 the same day — and warns against quoting it); the
generator deleted because "the live flow is the truth" (`n8n-designs/design/choices/v4`, `kata_v1.html`).

---

*End of SPEC V2. The V1 build record remains `docs/SPEC.md`; the slice plans remain `docs/plans/`. On approval, this
file is registered in `~/.claude/plans/program/INDEX.md`, the ownership matrix is signed, and T0 opens.*
