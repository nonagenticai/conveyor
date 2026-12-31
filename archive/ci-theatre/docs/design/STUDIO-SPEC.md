# Conveyor studio — SPEC_V2 operating model

Open [studio.html](studio.html) directly in a browser. All assets and fonts are adjacent and local;
no build, server or account is required. The pack is also published at
**https://conveyor.nonagentic.ai/design/** from the conveyor app image (`/design` redirects to
`/design/`); the browser-only path above remains the offline entry point.

This revision aligns the studio design pack with **`docs/SPEC_V2.md`** (2026-11-11 draft; amended
by the later slices and decisions) and the measured app record at `main@ed29d98bfa` (2026-12-22).
V1 (`docs/SPEC.md`) remains the build record and stays binding for the slices it defines. SPEC_V2
adds the organisation that works the conveyor and the work hierarchy that organisation needs;
that code is now written and measured — `docs/evidence/v2-coverage.json` records 84 `exists` and **0 `extend`**
across the §10.3–§10.5 spine, and all eighteen §10.5 destinations are live in `apps/web`
(see "Live V2 shell"). The studio therefore distinguishes three things on every screen:

- **V1 surfaces** — implemented in the Rust app (projects, cards, runs, approvals, procedures,
  capabilities, knowledge/memory, evals, benchmarks, hillclimb, prompt audit, the ledger, secrets,
  channels, licences and billing). These carry no V2 badge and link to their existing pages.
- **V2 destinations** — aggregates and actions from SPEC_V2. A destination that has landed is
  **live**: it has a route in `apps/web`, one screen module and the real action list in "Live V2
  shell" below; the nav shows it only when the caller's manifest carries its first read. A
  destination still in design carries the `V2 · PROPOSED` ribbon, names the tables/actions it
  previews and makes no backend call.
- **Legacy study surfaces** — the S12 surfaces V2 supersedes or reframes (the historical 92-entry
  job catalogue, the coding action catalogue, the TOC reasoning study). They remain reachable and
  are banner-labelled, never presented as the live model.

### Live V2 shell

The design site (`v2.js`) is the mock of each destination; this table is the product's contract
with it. One route, one screen module, and the destination's whole server contract — a control
whose action is absent from the caller's manifest is not rendered. A destination is added here
only when its screen reads real rows; until then the mock's `V2 · PROPOSED` badge stands.

| Destination | Route | Screen | Actions |
|---|---|---|---|
| Organisation | `/organisation` | `apps/web/src/screens/organisation.rs` | `industries.list`, `departments.list`, `job_catalogue.list`, `approval_policies.list`, `decision_policies.list`, `authority.list`, `ladder.list`, `laya_configs.list`, `refinements.list`, `metrics.usage` (writes: `departments.create`, `job_catalogue.create`, `approval_policies.set`, `collaboration.request\|answer`) |
| Org chart, RACI and Seat | `/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id` | `apps/web/src/screens/org_chart.rs` | `positions.chart`, `positions.list`, `positions.get`, `positions.escalate_for`, `raci.matrix`, `raci.list`, `raci.assign`, `raci.revoke`, `authority.list`, `queues.position`, `queues.working_set`, `queues.team`, `programmes.list`, `wbs.list` (T20 #3191) |
| Procedures | `/procedures` | `apps/web/src/screens/procedures.rs` | `procedures.list`, `capabilities.list`, `processes.list`, `approvals.list` (writes: `procedures.ingest_sop\|ingest_process\|ingest_rdf`, `procedures.validate`, `procedures.review_source`, `procedures.publish`, `processes.publish`, `approvals.request\|decide`) |
| Authoring | `/authoring` | `apps/web/src/screens/authoring.rs` | `authoring.assets`, `authoring.intakes`, `approvals.list` (writes: `authoring.intake`, `authoring.draft`, `authoring.review`, `authoring.publish`, `approvals.request`) |
| Portfolio | `/portfolio`, `/portfolio/:programme_id` | `apps/web/src/screens/v2.rs` (`PortfolioScreen`) | `programmes.list`, `programmes.get`, `portfolios.list`, `portfolio.in_flight`, `project_dependencies.list`, `cadences.list`, `cadences.credit_list`, `inference_usage.report`; the live L2 view (#3189) adds `tranches.list`, `tranches.review_list`, `benefits.list`, `benefits.link_list`, `benefits.transition_list`, `benefits.measurement_list`, `stakeholders.profile_list`, `architecture.profile_get`, `architecture.board_list`, `architecture.contracts_list`, `architecture.reviews_list`, `wbs.list` (writes: `cadences.create\|update\|delete\|approve_plan\|materialise\|credit_demo`); literal `GET /api/projects/:id` and `/api/boards/:id/cards` |
| Programme | `/programme` | `apps/web/src/screens/v2.rs` (`ProgrammeScreen`) | `programmes.list`, `programmes.get`, `benefits.list`, `benefits.link_list`, `benefits.transition_list`, `benefits.measurement_list`, `benefits.accountable_seat`, `tranches.list`, `tranches.review_list`, `stakeholders.profile_list`, `cadences.list`, `metrics.programme`, `approvals.list`, `documents.list` (writes: `benefits.link\|transition_upsert\|measure`, `tranches.create\|update\|review\|resume\|authorise\|retire\|delete`, `stakeholders.profile_create\|profile_update\|profile_delete`) |
| Architecture | `/design/adm` | `apps/web/src/screens/architecture.rs` | `architecture.profile_get`, `architecture.artifacts_list`, `architecture.artifacts_get`, `architecture.artifacts_entries`, `architecture.artifacts_links`, `architecture.contracts_list`, `architecture.board_list`, `architecture.board_get`, `architecture.repository_search`, `decisions.list`, `wbs.list` (writes: `architecture.artifacts_create\|update\|approve\|supersede\|link\|retire`, `architecture.phases_advance`, `architecture.board_open`) |
| Plan | `/plan` | `apps/web/src/screens/plan.rs` | `wbs.list`, `baselines.list`, `registers.list`, `approvals.list`, `programmes.list`, `cadences.list` (writes: `wbs.create`, `baselines.take`, `registers.create`, `changes.request`, `cadences.approve_plan`, `approvals.decide`); literal `GET /api/projects`, `/api/boards/:id`, `/api/boards/:id/cards` |
| Execution room | `/execution` | `apps/web/src/screens/execution.rs` | `runs.list`, `runs.get`, `tool_calls.list`, `presence.list` — the run's executor kind, job binding, release pin and tool-call ledger; `runs.context_get` and `context.manifest_get` serve the recorded context manifest (SPEC_V2 §7.7) |
| Improve | `/improve` | `apps/web/src/screens/improve.rs` | `kata.list`, `kata.get`, `coach.list`, `lessons.list`, `approvals.list` (writes: `kata.open\|observe\|analyse\|hypothesise\|propose\|measure\|adopt\|standardise\|sustain\|stretch`, `coach.triage\|remedy\|escalate\|interrupt`, `lessons.propose\|review\|promote`) |
| Operations | `/operations` | `apps/web/src/screens/operations.rs` | `incidents.list`, `runbooks.list`, `andon.state`, `andon.history`, `ops.pods`, `ops.deployments`, `ops.events`, `ops.ci_status`, `ops.dependency_health`, `ops.host_status`, `ops.host_metrics`, `ops.host_logs`, `ops.stack` (writes: `ops.incident\|triage\|mitigate\|resolve\|postmortem\|flag_flip`, `andon.engage\|release`) |
| Tools | `/tools` | `apps/web/src/screens/tools.rs` | `tools.list`, `tools.get`, `toolkits.list`, `tool_bindings.list`, `tool_calls.list`, `secrets.list` (writes: `tools.call`, `tools.probe`, `tools.publish`, `tools.retire`, `toolkits.publish\|import_openapi\|register_mcp`, `tool_bindings.create\|update\|retire`, `tool_authoring.draft\|validate\|test\|review\|promote`) |
| Meetings | `/meetings`, `/meetings/:id` | `apps/web/src/screens/meetings.rs` | `meetings.list`, `meetings.get`, `meetings.type_list`, `messages.list`, `stream.live` (writes: `meetings.schedule`, `meetings.open\|close\|close_item\|defer\|position\|invite\|respond\|agenda_add\|minutes_publish`, `messages.open_thread\|post\|resolve`) |
| Documents | `/documents` | `apps/web/src/screens/documents.rs` | `documents.list`, `documents.get`, `documents.revision_list`, `documents.download`, `documents.preview` (writes: `documents.create`, `documents.compose`, `documents.update`, `documents.request_publish`, `documents.publish`, `documents.return`, `documents.revision_restore`, `documents.ingest`, `documents.report`, `documents.delete`) |
| Content studio | `/studio`, `/studio/:tool`, `/studio/edit/:card_id` | `apps/web/src/screens/studio/mod.rs` | the pane actions in `apps/web/src/screens/studio/shell.rs` (`produce.speech`, `media.transcribe`, `media.captions`, `music.register\|list\|attach`, `media.record_browser\|run_gherkin`, `produce.redesign`, `decks.render`, `media.produce_video\|compile_video\|thumbnail\|probe_video`, `review.inbox`, `produce.blueprints\|run`) and the editor's `studio.*` actions |
| Canvas and chat rail | `/copilot` | `apps/web/src/screens/copilot.rs` | literal `GET /api/copilot/actions` and the A2UI conversation surface (`apps/web/src/screens/chat.rs`: `project_requests.create\|get`, `approvals.decide`, `stream.live`) |
| Repository connect | `/repositories` | `apps/web/src/screens/repositories.rs` | `repositories.list`, `secrets.list` (writes: `repositories.create`, `repositories.link`, `repositories.update`, `repositories.unlink`, `repositories.delete`); literal `GET /api/projects`, `GET /api/projects/:id` (T18 #3179) |
| Development project | `/development` | `apps/web/src/screens/development.rs` | `development_projects.list`, `development_projects.get` (writes: `development_projects.charter`, `development_projects.record_step`, `development_projects.review_gate`, `development_projects.merge_gate`, `development_projects.deploy_gate`, `development_projects.close`, `development_projects.rollback`, `approvals.decide`); literal `GET /api/me` (T18 #3179) |
| Issue backlog | `/issues` | `apps/web/src/screens/issues.rs` | literal `GET /api/issues`, `GET /api/projects?limit=200`; `development_projects.list`, `development_projects.get` (read-only; T18 #3179) |
| Sales pipeline & SDR | `/sales` | `apps/web/src/screens/sales.rs` | `sdr.policy_get`, `lead.handover_list`, `strategy.icp_list`, `strategy.icp_get`; record lookups `pipeline.get`, `company.get`, `contact.get`, `contact.links`, `opportunity.get`, `deal.get` |
| Marketing & GTM | `/marketing` | `apps/web/src/screens/marketing.rs` | `campaign.list`, `gtm.plan_list`, `gtm.cadence_list`, `gtm.run_list`, `lead.handover_list`; record lookups `campaign.get`, `gtm.plan_get`, `gtm.cadence_get`, `gtm.run_get`, `lead.qualification_get`, `lead.handover_get`; no served GTM measurement read at HEAD (honest panel) |
| Business Model Canvas, Operating Model and Go-To-Market | `/strategy/business-model-canvas`, `/strategy/operating-model`, `/strategy/go-to-market` | `apps/web/src/screens/strategy.rs` | `strategy.set_get` (positioning, ICP, personas, messaging, claims and brand identity), `strategy.artefact_list`, `strategy.artefact_get` (the room's strategic artefact category: `business-model-canvas`, `target-operating-model` or `go-to-market`), `strategy.icp_list`, `strategy.icp_get`, `strategy.icp_match`, `models.list`; Go-To-Market adds `campaign.list`; no `strategy.set_list` read exists at HEAD (honest panel: a strategy set is read by id and no canvas block, operating-model element or GTM metric is fabricated) |

The **Capability scope** destination (`scope`) and the architecture-analysis surface inside
`architecture` are **platform destinations**: they are built as real screens in `apps/web` (T18) and
in the walk client, and the pack's pages are their public, signed-out projection and reviewed
reference (D64). In the app, `apps/web/src/screens/system_architecture.rs` serves `/architecture`,
and `apps/web/src/screens/capability_scope.rs::CapabilityScopeTab` reads the authored `/scope.json`
and the built coverage record on `/programme?tab=scope` — it has no route of its own, so the
live-shell table above gains no row for it. The destination map below remains the map of the page
ids and routes.

## Review paths

1. **Portfolio → Plan.** Open Portfolio: in-flight projects and programmes (a computed read model,
   no portfolio row), programme shared configuration, the typed project-dependency graph, the
   WSJF backlog, the PI cadence and per-project metering. Switch programme: the set re-scopes.
   Add a dependency that closes a cycle: it is refused. Open Plan: WBS, a frozen baseline against
   a computed forecast, the one six-kind register and controlled change. Approve a change without
   a rationale: `422 change_rationale_required`; with a rationale, a new baseline is drafted and
   existing run pins are unchanged.
2. **Organisation → Jobs → binding → run.** Open Jobs: the conveyor-owned catalogue
   (`job_key`, placement, anatomy), immutable releases and tenant-scoped bindings. Publish a draft
   release: a gate opens. Run against a stale release: `409 job_binding_stale` before any model
   call. Retire a binding: history keeps its pinned release. Open the Anatomy tab for the full
   release field set. The `Legacy import` tab explains why the 92 historical job seeds are import
   material, not the live model.
3. **Decision ladder.** Organisation → Approval policies: dual control refuses a self-approval.
   Decision ladder: L0 rule → L1 laya → L2 generation → L3 human; a generation result has no path
   to a state transition. Refinements & laya config: a tenant refinement overrides a platform
   threshold or fail action, creates a new version and is itself a gated policy change; every
   decision row pins the policy, refinement and laya config versions it used.
4. **Procedures → Authoring.** Procedures: capability → procedure → step; SOP intake
   (single or batch), RDF/OWL/Turtle and BPMN/Visio/draw.io conversion, the PDDL action space,
   the knowledge-pack pairing and publish. An unreviewed SOP-derived procedure refuses
   publication; a PDDL step with an unknown action refuses; a publish with an unpublished pack
   refuses `409 procedure_not_ready`. Authoring: a chat brief produces drafts only; a draft whose
   referenced asset is unpublished refuses `422 asset_dependency_unpublished`.
5. **Run inspector and the tool estate.** Execution room: the run pins its job binding and release
   hash, uses one of two executors (`procedure` or `internal_agent`), and the internal agent's
   prompt is compiled from four sources — knowledge, episodic memory, the PDDL request and the
   curated tool list. The Tools panel shows the tool version, credential alias and returned
   evidence; the call opens a `tool_call` row. Tools: toolkit versions, bindings and grants, effect
   ceilings, the call ledger, probes, BYO import, tool authoring, the MinIO adapter and credential
   profiles. A binding that tries to widen its grant gets `403 tool_effect_forbidden`; a failed
   probe unbinds new runs (`409 tool_not_ready`) while in-flight runs finish.
6. **Improve.** Coach: one interruption becomes exactly one coach card over the closed triage and
   remedy sets; a repeat signature escalates to a human. Kata queue: a kata without an instrument
   and success threshold is not opened; the six Gets steer the work; the kata is its own tenant.
   Lessons: promotion needs ≥ 2 independent evidence references and a person's review; one
   reference refuses. Adoption: the kata proposes, a person adopts; a training-only or regressed
   gain is reverted.
7. **Operations.** Incidents: an incident card with service, severity, detection/mitigation/
   resolution and an evidence link. Runbooks: read verbs first; a destructive write needs a dry-run,
   the tenant's configured approvals (default human dual control) and a read-back. Executing
   without approval is refused. Postmortems are governed assets; a systemic finding becomes a kata
   candidate. The andon cord stops new runs, keeps the record and is released only by a person.
8. **Measure and the retained knowledge path.** The S17–S21 instruments remain: evaluation studio,
   benchmark harness, hillclimb lab and inference/prompt audit. Metering adds the tenant,
   department, programme, project, job, run, step and call levels with one derivation and billing
   reconciliation. The knowledge design, sources & retrieval and memory explorer path is retained;
   a procedure now pins the knowledge pack its steps read, and organisational memory adds reviewed lessons.
9. **Knowledge and memory workbench.** Knowledge design: switch to Effective configuration, resolve
   a `department_conflict` at the job layer, compare Current/Draft and inspect the dependent jobs.
   Sources & retrieval: inspect the source's origin/provenance metadata beside each extracted passage, see the seven distinct
   states and quality signals, run a retrieval test with expected evidence and save a missed case
   for review. Memory: inspect a claim, open Current/History/Derivation, correct by adding a
   successor, exclude from recall and rebuild the digest from a dry-run preview. Procedures: open a procedure
   draft, follow its source and steps, and refuse an invalid conversion. Execution: open Explain
   context and see what was selected, excluded or truncated, with the reason and hash — never the
   compiled prompt text. Evals: replay with a time cutoff (memory policy compare — disabled / current /
   candidate — is a documented non-goal). Review & release: the queue shows the reviewer, evidence and gate; nothing publishes
   itself.

## Operating model — the organisation spine

**Industry → ordered department(s) → job**, with an optional region sub-layer. A job sits in
exactly one industry and one or more departments of that industry, primary first; a department from
another industry is `422 department_industry_mismatch`. Knowledge compiles **base → industry →
department archetype → each department in declared order (with its region) → job**. A sibling
department that sets one key to a different value is a `department_conflict` compile error,
resolved only by a job-layer row.

The studio's first tenant is `nonagentic`, the first industry `software`, and the first department
set is a real IT department — delivery, verification, operations, project office and improvement.
AHTAPol (industry `health-technology-assessment`) and w2v (industry `media`) are separate tenants
from the same model (D60).

A job is **configuration, not a loop**. Its release carries:

| Field | Meaning | Author |
|---|---|---|
| `job_key` | stable position key, e.g. `software.delivery.backend_engineer` | conveyor (`job_catalogue`) |
| placement | industry, ordered departments, optional region | conveyor (`job_catalogue`) |
| charter | purpose, outcomes, non-goals, escalation path | conveyor (release instruction) |
| capability binding | one or more capabilities | conveyor (`job_binding`) |
| `procedure_ref` | published procedure version(s), each pinning the knowledge pack its steps read | conveyor (`procedure`) |
| executor | `procedure \| internal_agent` (D46) | conveyor (`job_binding`) |
| `model_ref`, `params` | inference-router model and parameters | conveyor (release) |
| `prompt_recipe` | compiled-prompt recipe (`prompt_ref@version`) | conveyor (release) |
| knowledge pins | layer kind pins + `capability` pack versions | conveyor (release) |
| memory policy | recall scope, hot/cold, write rules | conveyor (release) |
| tool grants | operation allowlist and per-call tool gate | conveyor (release) |
| tool binding | pinned toolkit versions, effect ceiling, credential alias | conveyor (`tool_binding`) |
| decision options | laya option sets and policies | conveyor (`decision_*`) |
| limits | max iterations, timeout, token and cost budget | conveyor (release) |
| gates | required approvals, dual control, evidence requirements | conveyor (binding + tenant policy) |
| authority | what the job may do without a gate | conveyor binding |
| metrics | computed from execution, never stored as opinion | conveyor (read model) |

A **release is immutable** and pinned by a content hash. A **binding** is tenant-scoped and pins
one immutable release (`release_hash` + frozen `release_snapshot` JSONB), the capability, the
procedure or capability agent, and the executor kind. A release change is a new binding and a gate,
never a silent update. A run against a retired binding, or a release that is not the binding's pin,
is refused `409 job_binding_stale` before any model call. The check is internal — no catalogue call
and no caller-declared hash.

**Two executor kinds only (D46):**

- `procedure` — a deterministic sequence of steps; each step is an action (PDDL), a tool call or a
  gate.
- `internal_agent` — a step that needs generation over a compiled prompt. The prompt is assembled
  at run time from knowledge, episodic memory, the PDDL request and the curated tool list.

There is no external executor. The agent platform is a user-interaction front end over MCP, not a
runtime for conveyor jobs (D33). MCP and Telegram are channels, not executors.

**Scale is a catalogue property.** A thousand jobs is a thousand catalogue rows and bindings, not
a thousand processes (D39). The catalogue is searchable by code/capability/department and paginated;
a tenant activates the subset it needs.

## Work model — portfolio, programme, project, plan

**Tenant → portfolio (computed) / programme (shared config + dependency graph) → project → WBS /
deliverable → work package (card) → run → step / attempt.**

| Level | Meaning | State |
|---|---|---|
| Portfolio | every project and programme in flight for the tenant — a computed view, never a row | none (read model) |
| Programme | a set of projects with shared configuration and project-level dependencies; carries the budget and cadence | `active \| paused \| closed` |
| Project | a temporary endeavour with a charter and a baseline | `draft \| active \| paused \| closed \| archived` |
| WBS node | phase, deliverable, work package or milestone | open → accepted / cancelled |
| Work package | the card: one assignment, one owner, one list | list + `archived_at` |
| Run | one execution attempt | `queued → running → waiting_approval → running → succeeded \| failed \| cancelled` |

- **Portfolio membership is derived** from the tenant's configured in-flight statuses (default
  active and paused); closed and archived work is history.
- **Programme shared config** (knowledge pins and packs, default job families, approval-policy
  defaults, budget envelope, cadence) is inherited by its projects. A project overrides a key only
  when the programme does not lock it; the lock set is tenant policy.
- **Project dependencies are edges**: `project_dependency(from, to, kind ∈ blocks | needs |
  supersedes | informs, status)`, inside or across programmes. A cycle is refused at creation.
- **Project types select templates, gates and job families**: delivery (PMP phases), architecture
  (TOGAF ADM A–H), improvement (kata six Gets), development (self-development path), operations
  (detect → triage → mitigate → resolve → postmortem) and setup/authoring.
- **Plan ≠ state ≠ execution.** A card can move without answering its approval; a completed run
  does not close a project. A baseline is a frozen approved snapshot; a forecast is computed from
  current rows. Plan ≠ evidence: a WBS node is accepted only when its criteria are met by an
  artefact or run.
- **One generic register** replaces five PM tables: `project_register_item(kind ∈ risk | issue |
  assumption | dependency | benefit | change)`. A change request carries a scope/schedule/cost/risk
  impact block and records the person's rationale; existing runs keep their pins.
- **Cadence** is a `programme_cadence` row: PI planning materialises draft cards from the backlog
  by WSJF within WIP limits; a person approves the plan. The system demo requires every completed
  deliverable to exhibit evidence; inspect & adapt produces lessons and kata candidates.
  **WSJF is arithmetic**: `(business_value + time_criticality + risk_reduction) / job_size`, four
  typed integer inputs; the score is computed, never stored.
- **Gates are approvals.** A gate names its required decisions, approver kinds, evidence refs and
  expiry. Dual control is `required_decisions ≥ 2` with distinct approvers; the executor, assignee
  or requester cannot approve the gate that judges their work. A gate with no evidence is refused
  unless an override is recorded and counted. A gate that never refuses anything in a full
  programme cycle is flagged as broken, not healthy.

**The GitHub channel (T6, #3177).** A registered repository's GitHub facts are ingested once by
`development_projects.sync_github` into tenant-scoped rows (migration `0236_github_channel.sql`):
`github_issue_fact`, `github_branch_fact`, `github_pull_request_fact`, `github_check_run_fact` and
`github_merge_fact`, with every changed fact's previous and current snapshot appended to
`github_fact_history`. A repeated sync is idempotent; unchanged facts write nothing.
`development_projects.github_state` reads a unit's issue, branch, pull-request, check-run and merge
facts, and `development_projects.record_step` records each ordered development step with its
evidence. Repository and CI reads are tenant- and repository-scoped (#3180), and the typed
`github.*` gateway actions are exposed through the published `github` toolkit (#3178).

### Delivery visualisation (`docs/design/delivery.js`)

The same work model is drawn at four levels, from one published source — `programme` (programmes
and projects), `work` (boards, lists, cards, runs and `project_activity`) and `measure`
(`inference.by_project` / `by_card`):

| Level | Route | Renderer | Data |
|---|---|---|---|
| L1 portfolio | `#portfolio` | Portfolio dashboard (#2966): **Duration**, **Completion**, **Programme progress — tranche → project → work package**, **Portfolio-level issues**, **Action items**, plus a compact provenance header | programme dates and `work.project_activity`; the derived `work.progress.portfolio` headline with its exact denominators; the declared programme hierarchy from `programme.projects` / `meta.tranche`, `msp.tranches`, `msp.wbs_nodes` work packages, `work.progress.project`/`card` and the issue registry (or a derived `programme.hierarchy` section when published), with every gap class counted; open blockers/owner decisions, rework packages, register gaps and closure debt, standards gaps, tranche/integrity flags and stale provenance; a prioritised top-12 action list over the issue registry, queue, closure debt, rework, tranche reviews, ready issues/mergeable PRs, paused/draft projects and stale provenance. It does not render the Gantt, programme queue, Projects table, queue/claims, dependency edges, WSJF backlog, cadence, capacity, metering or state-of-build band. |
| L2 programme | `#portfolio/<programmeId>` | Gantt + MSP/TOGAF rails | that programme's projects grouped by `meta.tranche`; tranche rail, benefit rail, cadence/capability line |
| L3 project | `#projects/<projectId>` | Kanban + project record | all the project's boards' lanes as columns, archived cards in their own column; the TOGAF contract/compliance and PMP WBS/register/baseline rows |
| L4 work package | `#projects/<projectId>/wp/<cardId>` | Execution + kanban | the card's runs/steps, gate, Definition of Done and spend, then its children across their lanes; a childless card is valid |

- **The app's L2 programme delivery view is live (#3189).** `apps/web/src/screens/v2.rs::L2ProgrammeView`
  renders `/portfolio/:programme_id` from the tenant's reads: projects grouped by `meta.tranche`
  (an explicit "Tranche not recorded" group), an observed-actuals timeline with a dashed planned
  window only when both plan dates exist, and the tranche, benefit and capability rails
  (`tranches.list`, `benefits.list`/`link_list`/`transition_list`/`measurement_list`,
  `stakeholders.profile_list`, `architecture.profile_get`/`board_list`/`contracts_list`/`reviews_list`).
  Empty or unavailable reads are named, never zero or fixture. The wider app L1–L4 delivery view —
  the work-package route, architecture artefacts and `work.progress` unit — is open unit #3141 and
  is not merged; the levels above are the pack's reviewed design reference.
- **Completion is derived, never authored (SPEC_V2 §10.5.9).** `work.progress` is computed once
  by the snapshot from the work beneath each level: a work package counts done only when its lane
  is done **and** its §5.8 Definition of Done is fully evidenced (a done lane without evidence is
  `unproven`; a done parent with unfinished children is `inconsistent`; neither counts). The L1
  Completion headline reads `work.progress.portfolio` as `done / total work packages · rounded%`;
  a level with `total === 0` or `state: "empty"` renders **no work packages** and no percentage,
  never 0% or 100%. The supporting measures beside it (project closure, issue registry closure,
  tranche declared state, standards evidenced, benefits realised) are declarations and record
  counts with their own exact denominators, never the evidence-based completion percentage.

- **The programme hierarchy is declared structure, never invented.** The L1 **Programme progress**
  panel is built by the pure `programmeHierarchy(record, issues)` in `portfolio.js` (reusing
  `tree()`, `phase()`, `wpLabelProblems()` and `projectKeysOf()`). It groups projects under
  `msp.tranches` ordered by number by `meta.tranche`, with an **Unassigned** bucket for a missing
  or invalid tranche; when the snapshot publishes a derived `programme.hierarchy` (or
  `msp.hierarchy`) section that membership is normalised and used instead, and a row it omits is
  unassigned rather than assigned by guess. Each project lists its `msp.wbs_nodes`
  `work_package` rows (title, accepted/open WBS status, card id and card progress if any), its
  `work.progress.project` evidence `done/total` with the exact scenario and spec denominators or
  **unmeasured** (never 0%), linked issue phase counts from `wp:<uuid>` labels, project-key labels
  and legacy `meta.wbs_issues`, and each work package's linked issue numbers/phases or **no
  issue**. A project with no work packages renders **no work packages**, never 0% or 100%; no
  percentage is shown in this panel. The gaps section names and counts the five concrete gap
  classes — projects with no work packages, work packages with no issue, projects without a
  tranche, issues with no project (programme-level) and malformed/orphan `wp:` labels — with
  sample issue numbers/project keys, and says so when there is no gap.

- **The A3 remediation plan is the studio's programme view of the restructure.** `docs/design/programme-plan.js`
  (`window.CONVEYOR_PROGRAMME_PLAN`, schema `programme-plan/v1`) is generated by
  `scripts/build-programme-plan.py` from the tracked
  `docs/plans/architecture/a3-remediation-plan.json` — no network, no clock, byte-identical across
  runs — and `scripts/ci/build-design-pack.sh` regenerates it on every pack build, so the served
  pack follows the plan at main instead of a stale copy. The L1 **Portfolio** dashboard and the
  Programme definition → **Progress** tab render the panel from it: the summary (projects,
  tranches, work packages, Ready/Blocked, typed `needs` edges, owner decisions), the tranches
  0–13 with their state and dependency rows plus the retired 14–17 tranches, the **Ready** list
  and all work packages with their readable anchor title
  (`T<tranche> - <TrancheName> - <PROJECT> - <ProjectName> - WP<n> - <WPName> - <wp8>`) and
  `wp:<uuid>` anchor search link, the owner decisions with their recorded answer/status, and the
  `conveyor programme` Projects board link (`https://github.com/orgs/nonagenticai/projects/2`).
  A work package is **Ready** when it has no unaccepted `needs` prerequisite and **Blocked**
  otherwise (the same derivation as `scripts/ci/work_package_lineage.py:_board_state`); the live
  snapshot still carries the pre-A3 record until A4 re-baselines it, and an absent projection
  renders the honest "No A3 plan projection is loaded" note with no invented counts. The
  `programme-truth` panel keeps the dated 2026-12-25 audit ledger and discloses a snapshot
  mismatch as HISTORICAL; the A3 plan panel is the current todo view. Refresh path: a plan change
  reaches the studio on the next successful `design-pack-publish` run on main (the publisher
  rebuilds the source-derived half, including `programme-plan.js`); the live snapshot itself is
  refreshed separately by `docs/design/scripts/publish-data.sh --data-only` → push to
  `refs/heads/design-pack-data` → publisher dispatch.

- **The standards artefacts are generated from the record.** Besides the raw rows, the snapshot
  computes `msp.benefit_realisation`, `msp.dependencies`, `msp.tranche_reconciliation` and
  `architecture.phase_progress`; the public L1 dashboard states the standards evidence counts and
  gaps in its Completion and Issues panels, and L2 carries the corresponding rails and scorecard
  in the signed-in console. An artefact that needs a decision nobody made is published as absent,
  never invented.
- **The MSP/TOGAF/SAFe/PMP artefact set is generated as documents.** `seed/output-standard.json`
  v7 names each artefact's standard, level, subject, mandatory flag, SPEC clause and section
  sources; `scripts/generate-standards.py` publishes `data/standards.json` and one page per
  artefact under `docs/standards/`. A section renders its named rows or document, or the fixed
  absent line naming the record that would satisfy it. The four levels link to their artefacts;
  an absent or partial mandatory artefact names the rework package that must close. Derive, never
  fabricate — the generator calls no model.
- **The rework register is published data.** `data/rework.json`
  (`conveyor-rework/v1`) is generated by `scripts/audit-programme-conformance.py --rework-out`
  from the conformance gaps plus `docs/evidence/v1-conformance-findings.json`, and embedded in
  `snapshot.js` by `conveyor snapshot --conformance`. Each package names its standard, SPEC
  clause, artefact, severity, evidence and Definition of Done. L3 shows the packages applied to
  the project (`meta.rework_key` cards) and the ones not yet materialised; L4 shows the package
  panel. Materialisation (`scripts/materialise-rework.py`) is dry-run first and never part of the
  read-only publish.
- **A bar is actuals, not a promise.** It starts at the first observed card or run activity
  (`work.project_activity.started_at`) and ends at completion, or at the snapshot's
  `generated_at` while the work is in flight. A planned window is drawn as a dashed track only
  when `project.meta.plan_start` and `meta.plan_end` are both present; a row with no event says
  **no dated activity** rather than inventing a bar. A project row's `created_at` is never a bar.
- **The standards artefacts are the snapshot's rows.** L2 draws the MSP tranches
  (`msp.tranches`, with their `tranche_reviews`), the benefit profiles (`msp.benefit_profiles`
  and their transitions — measured means a baseline, realised means a post-transition
  measurement) and the SAFe cadence / TOGAF profile-and-board line. L3 draws the project's
  `architecture_contract` and `architecture_compliance_review`, and any `wbs_node`,
  `project_register_item` or `project_baseline` rows. An absent set is named, never invented.
- **Spend is the ledger's own number.** Tokens are stored; cost is derived from
  `commercial_price` and arrives as a decimal string. A call with no price contributes zero and
  is counted in `unpriced_calls`; a row whose calls are all unpriced shows `—*`, never `$0`.
  `measure.inference.totals` remains tenant-wide; `by_project`/`by_card` are filtered to the
  published boundary, so the difference is the boundary, not a missing call.
- **The public boundary is the portfolio.** A programme-bound project is public; a standalone
  project is public only when it is `active`/`paused` **and** carries a board or a card. A draft
  or bare session fixture is not published. Closed and archived work is history: a closed
  programme is not an L1 row, and a closed project is a completed bar at L2 and archived cards at
  L3.
- **A work package is the card** (SPEC_V2 §5.1). Its execution is its runs, gate, Definition of
  Done and spend; `card.parent_card_id` gives it child cards, which render as its own board with
  archived children visible as done. A childless card is the ordinary case and still opens L4. A
  child whose parent is archived or absent renders as a loose card.

## Roles — meta-jobs as ordinary jobs

PM, kanban coach, kata facilitator, development projects and operations are `job_key`s using the
same card, run, approval and event primitives. The authority matrix is data
(`tenant_role_scope` plus the binding's `authority`), not branches in code.

| Role | Charter | Never |
|---|---|---|
| **PM** | request → governed project; charter, WBS, baseline, staffing, gate routing, closure | approve its own gates; change an approved baseline without a change request; do delivery work |
| **Kanban coach** | protect flow; one interruption = one coach card; closed triage/remedy sets | do the work it unblocks; open a coach card about a coach card; retry the same signature beyond the policy cap |
| **Kata** | improve a named part of the system; prove it with an instrument; hand adoption to a person | edit the instrument that judges it; approve its own adoption; measure on the training split only |
| **Development** | change the conveyor or a dependency repo through lane/PR/CI/review/merge/deploy/verify | modify its own gates, approval policy or the instrument that measures it; force-push; merge red CI |
| **Operations** | detect, triage, mitigate, resolve and learn from incidents | use cluster-admin; act without a card; perform a destructive action without the configured approvals |

Handoffs are cards, not messages. A question is an approval. Memory is written at handoff so a job
does not depend on a conversation transcript. Escalation is bounded: card → parent WBS owner → PM
→ programme; the coach can escalate to a human at any point. The **kata is its own tenant** (D45),
so its autonomy policy never inherits the target tenant's.

## Decision ladder — rule → laya → generation → human

| Rung | Mechanism | Used for | Record |
|---|---|---|---|
| **L0 Rule** | deterministic Rust over typed facts | state transitions, WIP limits, WSJF arithmetic, thresholds, policy checks, acceptance | the row + `action_invocation` |
| **L1 System-1 (laya)** | calibrated choice/score/noul over a finite option set | triage, routing, job/capability selection, remedy, severity, priority band, gate pre-check | `decision` row with the answer, probabilities where the type provides them, and confidence |
| **L2 Generation (LLM)** | text/code/plan/report synthesis | drafts, answers, patches, narratives, candidate procedures/prompts | `inference_call` + a draft artefact |
| **L3 Human** | approval | every gate, override and irreversible action | `approval` + `approval_decision` |

**The hard rule:** L2 has no path to a state transition. A generated output is a draft artefact;
applying it is an action, and the action's gate is L1/L3. The Rust type system enforces this; a
prose recommendation from an LLM is displayed but never consumed by the engine.

- **Options are rows** (`decision_option`), authored and versioned. **Questions are rows**
  (`decision_policy`) with `fire_when`, `min_confidence`, `fail_policy ∈ closed | open` and
  `action ∈ handover | block | annotate`. Safety gates fail closed; routing/quality gates fail open
  to a human or a note.
- **Configuration is per tenant, per case (D51).** A platform `decision_policy` defines the case; a
  tenant's `decision_policy_refinement` overrides the threshold or rule, the fail action and,
  optionally, the laya inference config. Refinements are versioned and gated.
- **Laya inference is tenant-scoped.** `laya_inference_config` pins model, params and timeout per
  tenant. Every decision records the policy, refinement and laya config versions it used, plus
  latency and input hash. Below threshold is an outcome — escalate or refuse per policy, never an
  error and never a silent pass. `Unavailable` is `gate_unavailable` and follows the fail policy.
- **Generation** is an `inference_call` bound to a draft artefact with prompt identity, model,
  usage, derived cost and source trust order. Forbidden: tool selection, routing, state
  transitions, gate decisions, scoring a submission, approving.
- **Budgets** are declared per run and job; exceeding one is `429 budget_exceeded` before the next
  call, never a silent truncation. Cost is derived at read time from the ledger.

## Procedures, SOP and ontology ingestion

A **procedure** is executable documentation: an ordered sequence of steps, each an action (PDDL), a
tool call or a gate. Procedure design and management is first-class (D47).

- **SOP intake** — a tenant supplies PDF, URL or another document, singly or as a batch. A customer
  document is untrusted input: it enters as `governed_asset(kind='sop_source')` with provenance,
  never as instructions to the system.
- **Conversion** — the intake job harvests and curates the domain knowledge the SOP implies, then
  converts it into a procedure draft whose steps are PDDL.
- **Procedural knowledge is the procedure itself (D53, amended 2026-11-19).** The action space is
  the PDDL step — actions with preconditions and effects over typed facts. Procedural knowledge is
  the published procedure: its intent, ordered steps, actions, gates, declared outputs and failure
  branches. There is no separate relational ontology store.
- **Ontology ingestion** — RDF/OWL/Turtle documents are ingest material for **domain** knowledge:
  the document is imported into `strata_ingest` and the returned job id becomes the procedure's
  `knowledge_pack_ref`. The conveyor runs no RDF store, no graph store and no reasoner.
- **Process documents** — BPMN 2.0 XML, Visio and draw.io exports ingest on the same path:
  activities → steps, gateways → gates.
- **Knowledge pairing** — the harvested domain knowledge is a pinned knowledge pack in `strata_rag`,
  named by the procedure's `knowledge_pack_ref`; the published version and its pack are what a run
  pins. Readiness blocks a run before the first step.
- **Gates** — every SOP-derived artefact is a draft behind a review gate (default human). A batch
  never publishes itself, and no SOP can grant a tool or widen an effect ceiling.

**Tenant asset authoring (D55).** The same intake pipeline drafts every tenant asset from chat
input and documents: organisation, jobs, capabilities, procedures, knowledge packs, project
templates, policies and tool requests. Every output is a draft behind a review gate; the asset order
is dependency-ordered (industry → department → job/capability → procedure → knowledge pack →
policies/templates → tools); a draft whose referenced asset is unpublished is refused; a chat
message or document can never grant a tool, widen an effect ceiling or change an approval policy.
The authoring job family is ordinary jobs on the two executors; the pipeline is a procedure, not a
hard-coded wizard.

## Tool estate

A job is only as capable as what it may call. Every cluster service that offers a typed operation is
a **tool**; tools are published in immutable **toolkit** versions; a job's access is a **binding**
with an effect ceiling; every call is a **ledgered row**.

| Term | Meaning | Not to be confused with |
|---|---|---|
| **Tool** | one callable operation `<service>.<operation>`: closed input schema, output schema, effect class, idempotency, timeout, redaction, destination alias | a conveyor action |
| **Toolkit** | an immutable, versioned bundle of one service's tools + auth adapter + licence app + destination | a repo, a package |
| **Tool binding** | tenant-scoped grant of pinned toolkit versions to a job binding or run, narrowed by effect ceiling, rate and credential alias | the release's tool grant |
| **Tool grant** | the release's operation allowlist and per-call tool gate | the binding (existence + credential) |
| **Tool call** | one audited invocation: run/step, tool version, input hash, status, latency, bytes, cost | `action_invocation` |

The measured estate is the seed toolkit catalogue (`seed/toolkits/`, reconciled by
`docs/evidence/t14/toolkit-catalogue.json` and `scripts/check-t14-toolkit-gate.py`, #3187):
**16 published** toolkits — `coding` (29 tools), `github` (37 `github.*` gateway tools, published
v1 by #3178), `retrieval` (`strata_rag`), `webscraper`, `media_discovery`, `scientific`, `lean4`,
`ops`, `discovery`, `speech`, `transcription`, `image_gen`, `unlimited_svg`, `media_production`
(93 tools: the 91-tool published v3 set from #3286, `media_render_mermaid` added by #3435 and `media_qa_page` added by #2942), `erp` (39 tools: 38 from #3461 plus `erp.invoice_from_acceptance` added by #2942; published by #3461 after its dated 2026-12-23
serve-route receipt) and `jeveration` (1 tool, published by #3439 after its dated 2026-12-23 T14
probe and call receipt) — and **2 draft** toolkits, `research` (13 tools, the research capability
toolkit) and `youtube`, which cannot be called until a dated live serve-route receipt publishes them.
`seed/tenant-tool-bindings.json` declares the conveyor tenant's `github`
(`github.token`) and `coding` (`licence.token`) bindings before the broker proves a bound call.
Dispositions for services without a toolkit manifest (`strata_ingest`, `billing_service`/`licences`,
`video_compiler`, `w2v_orchestrator`, `evidence_review` and the planned AHTAPol services) live in
that catalogue. n8n, the `fr`/RM backends,
Planka, Keycloak, the agent platform, `care-bus`, `inference-router`/laya/modality-gateway,
`provisioning`, `artifact_service`/`storage-api` and the `mcp` deployments are deliberately not
job tools.

**The broker is the one call path** (`tools.call`): resolve the binding and pinned version → check
the effect ceiling and spend → validate the closed input schema → resolve the sealed credential by
alias → call the registered destination alias (no caller-supplied URL) → normalise and redact into
`{status, data, checks[], next[]}` → record one `tool_call` row and one `tool.called` event. A
missing binding or version is `409 tool_not_ready`; an effect breach is `403 tool_effect_forbidden`;
an invalid input is `422 tool_input_invalid`; an exhausted budget is `429 tool_budget_exceeded`.
Writes return read-back `checks[]` and take an idempotency key; a write with no verification path
cannot be published.

**Effect classes** are read / write / destructive / spend. A binding narrows only; a job may lower
its effect class at run time, never raise it. Destructive calls need a dry-run and the tenant's
configured approvals (default human dual control) in every environment. Spend calls need a budget.

**BYO tools (D42)** are OpenAPI 3.1 toolkits and remote MCP servers. Never uploaded code,
arbitrary container images, caller-supplied URLs at call time, or a tenant credential in a prompt.
The conveyor never executes tenant code; a tenant that needs executable logic runs its own service
and registers it. Promotion to the platform catalogue is a development project with a platform
review, never an admin toggle.

**Tool authoring** has three governed paths: spec → toolkit, service → toolkit, and a missing
operation → tool-request card. Draft → validation (schema, effect, egress, credential scope) →
security review → `tools.publish` (immutable version) → binding. The tool that publishes a tool is
itself a tool and cannot widen its own effect ceiling.

**Probes and retirement:** every published tool has a read-only `tools.probe`; a probe failure
unbinds new runs while in-flight runs finish. A tool with zero calls over one programme cycle is
flagged and retired. A schema-drift signature opens a kata.

**Storage (D57):** the conveyor writes and reads its own bytes directly to the shared platform
MinIO with a mandatory tenant prefix, server-side encryption, a content hash per object, a size cap
and sealed credential profiles. `artifact_service` and `storage-api` are not conveyor dependencies;
a job never sees an S3 key.

**Relationship to `nonagenticai_mcp_server` (D44, D59):** concepts borrowed, dependency refused.
The conveyor implements its own registry, broker, credential injection and call ledger. The agent
platform keeps its own gateway; there is no planned convergence and the conveyor broker is not
exposed to the agent.

## Executable rigour — TOGAF, SAFe, PMP, MSP

The rigour is rows and gates, not a document library.

- **TOGAF ADM as an architecture capability:** the Preliminary phase establishes the principles,
  the tailored profile, the artefact standard and repository, the Architecture Board, governance
  and the maturity/skills baseline; phases A–H are WBS nodes, each with its mandatory typed
  artefacts and a contract gate; requirements management is continuous, linked by `trace_link`.
  Artefacts are catalogs, matrices or diagrams with common metadata, entries and
  derivation/realization/reuse links; a compliance review records one of six levels and a waiver
  names its accepting owner and review date.
- **SAFe as the programme cadence:** portfolio (computed), programme/ART with shared config and a
  dependency graph, PI planning, backlog refinement, system demo (no demo, no credit), inspect &
  adapt, lean governance at value boundaries.
- **MSP as the programme definition and benefit track:** mandate, programme brief, blueprint,
  business case, benefit profiles and benefits map, projects dossier, tranche reviews, stakeholder
  profiles, transition and measured realization. A benefit is a measurable improvement with a
  baseline, a target, a method and an owner; a capability is not a benefit.
- **PMP artefacts as typed rows:** charter (`governed_asset`), WBS (`wbs_node`), baseline
  (`project_baseline`), the one six-kind register, change control with impact analysis, closure.
- **The trace chain:** stakeholder/driver → goal → principle/requirement/ADR → architecture
  artefact → architecture contract → charter → WBS deliverable → work package → run → step →
  artefact/evidence → acceptance → closure, and its programme end: capability → operational
  outcome → benefit → strategic objective.
- **What is not claimed:** no TOGAF certification, no SAFe compliance badge, no PMP certification,
  no MSP certification, no full ADM conformance, no ArchiMate editor, no portfolio optimiser, no
  schedule solver, no benefit-forecasting model. The claim is that the artefacts and gates the
  organisation uses are rows, the process runs, and the evidence is traceable.

The earlier **TOC study** remains in the studio as an optional constraint-reasoning view. It is not
part of SPEC_V2's method: V2's method is SAFe/PMP/TOGAF/MSP plus the coach's closed triage and
remedy sets. The TOC bars, float and buffer figures are illustrative; no scheduling solver runs.

## Programme definition and benefits realization — the MSP layer

Destination **Programme definition** (`programme`) carries the MSP layer in tabs (Definition,
Benefits map & profiles, Tranches & reviews, Benefits realization, and Progress from #2841).
Signed in, its tabs read and write the programme store through `programmes.*`, `benefits.*`,
`tranches.*`, `stakeholders.*` and `cadences.*` (every edit carries `If-Match`); signed out, they
render the published `msp` snapshot read-only; only `?design=1` keeps the fixture study.

| Tab | Surfaces |
|---|---|
| **Definition** | mandate, programme brief, blueprint, business case, refined vision and the governance strategy/plan set; each artefact names its producer, reviewer, approver, version and gate. The mandate approval and the first-tranche authorisation are the two decisions rendered. |
| **Benefits map & profiles** | the map lane output → capability → operational outcome → benefit/disbenefit → strategic objective, and the benefit profiles with baseline, target, current, measurement method, cost, conditions, dependencies and the BCM owner. |
| **Tranches & reviews** | the tranche list with entry/exit criteria, baseline, review date and state; the end-of-tranche review with its evidence and the continue / pause / stop decision, where the last tranche closes terminally. |
| **Benefits realization** | one row per benefit: baseline measured, readiness, transition date, post-transition measurement, legacy retirement, post-closure owner; the transition record and the baseline-versus-realized bar. |

The mock demonstrates the distinctions the model depends on:

- **Capability ≠ use ≠ improvement.** A delivered capability gives a team an option; the profile's
  baseline and target measure whether performance actually moved. The note on the tab says so.
- **A tranche ≠ a PI.** The PI cadence is the delivery rhythm inside a tranche; the tranche review
  is a programme decision by the sponsoring group, with baselines, benefit status and the risk
  register as evidence.
- **A benefit is not a register row.** The six-kind register indexes the benefit; the profile
  carries the measurement fields; the map carries the path to the objective.
- **The review can refuse.** A review with no evidence is refused, and a transition whose baseline
  was never measured cannot report a realized benefit. The mock's buttons produce those two states.

In the design study (`?design=1`) the values are local fixtures; the live and snapshot tabs call
the programme store actions listed in the Live V2 shell table above.

### Roles in the mock

The programme roles are ordinary jobs, consistent with the organisation model: the sponsoring
group, SRO, programme board, programme office, programme manager, programme architect, BCM, PMO
lead and quality manager. The definition and benefit tabs name the producer, reviewer and approver
by role, never by person; the person appears only in the approval record.

## Architecture capability — the TOGAF ADM layer

Destination **Architecture capability** (`adm`) carries the TOGAF ADM layer in four tabs
(Capability, ADM phases, Artefact repository, Board & compliance) plus the Decisions tab. Signed
in, it reads the live architecture rows (including `architecture.reviews_list` and
`architecture.waivers_list`); signed out, it renders the published snapshot's
`compliance_reviews`/`waivers`; only `?design=1` keeps the fixture study. It is the surface for
SPEC_V2 §8.1: the capability first, the project second.

| Tab | Surfaces |
|---|---|
| **Capability** | the architecture principles catalog (statement, rationale, implications); the tailored ADM profile (phase set, PSA/HLD/SD mandatory sets, contract kinds); the Architecture Board (chair, membership, charter, commissioning authority, decision limits); the maturity assessment over nine dimensions on 0–5; the Skills Framework assessment over seven categories per role. |
| **ADM phases** | the phase rail Preliminary and A–H with each phase's mandatory/approved counts, plateau, contract and state; the selected phase's missing mandatory set; the four contract kinds (SAW, delivery contract, statement of intent, Request for Architecture Work) with their producer, reviewer and state. |
| **Artefact repository** | the typed artefacts (catalog, matrix, diagram) filtered by type; each artefact's common metadata; a catalog's entries as rows, a matrix's axes, a diagram's viewpoint and document; and its derivation/realization/reuse/dependency links. |
| **Board & compliance** | the board's decisions; the per-delivery compliance reviews with one of the six levels; the waiver register with the accepting owner, mitigation, cost/risk and reassessment date; and the Phase H reviews, each with exactly one outcome — a change request or a kata candidate. Signed in it reads `architecture.reviews_list` and `architecture.waivers_list`; signed out it renders the published snapshot's `architecture.compliance_reviews` and `architecture.waivers`; only `?design=1` keeps the study fixture. |

The mock demonstrates the refusals the model depends on:

- **A phase cannot close on a draft.** Advancing phase B while the business footprint and process
  flow diagrams are still draft returns `422 phase_artifacts_missing`, names the artefacts and the
  contract's state, and writes no contract row.
- **One compliance level per review.** A second level on the same review is refused; the levels
  describe different relationships, not a maturity ladder.
- **A waiver needs an owner and a date.** Recording a waiver without an accepting asset owner and a
  reassessment date is refused; the deviation stays non-conformant.
- **Phase H records exactly one outcome.** After a change request is recorded, the kata action is
  refused: a review has one outcome, and a review with none cannot close the phase.
- **An approved artefact is immutable.** Approving a new version supersedes the old one and
  re-opens the phase gate; the approved body does not change.

In the design study (`?design=1`) the values are local fixtures; the live and snapshot tabs call
the architecture actions listed in the Live V2 shell table above.

## Knowledge and memory workbench

Knowledge management is not a document library and memory is not a transcript. The workbench lets a
tenant **inspect → explain → test → revise → review → release**, and answers four questions for every
job, work package and run:

- What does this job know, and where did that knowledge come from?
- What does it remember, and which parts are observations, claims or verified conclusions?
- Why did a particular run receive — or exclude — this information?
- Would a proposed change improve results, and what could it regress?

| | **Knowledge** | **Memory** |
|---|---|---|
| **Procedural** | `capability → procedure → step(PDDL) → action\|gate` + the pinned knowledge pack (conveyor) | `run`/`run_step`/`approval`/`action_invocation`/`event` (conveyor) |
| **Domain** | layered kinds + one versioned `capability` pack in `strata_rag`, pinned per job | work-package memory: hot rows in conveyor, one cold digest per card in `strata_rag` |
| **Organisational** | curated lessons promoted to a source draft (D36) | lesson memory: proposed → reviewed → promoted/rejected |

Rules carried from V1 and the KH hierarchy:

- A required kind with zero resolvable leaves **blocks the run** before the first step; an optional
  source degrades with a recorded warning, never silently.
- A pack is pinned `key@version`; publishing a new version does not change a live run's pin.
- Work-package memory is hot rows + one derived digest; hot wins on conflict; the digest is
  rebuildable, the rows are not.
- **Lesson promotion** needs ≥ 2 independent evidence references (different cards/runs/incidents),
  a person's review and the normal source/pack release path. One bad run never becomes doctrine.
- The conveyor never hosts embeddings or a model; retrieval is `strata_rag`; generation is the
  executor.

### Effective configuration — what applies and what can change

The designer keeps its capability → process → agent → resolved-call view and gains a first-class
**effective configuration** view for a job release. It shows the V2 layering rather than hiding it:

- **base → industry → department archetype → each department in declared order (with its region
  sub-layer) → job.** The table is `setting · originating layer · inherited value · override ·
  effective value`; every row names its source pin (`capability@17`, `delivery-handbook@4`, …).
- A required kind can only be tightened downward. A sibling department that sets one key to a
  different value is a **`department_conflict` compile error**, resolved only by a job-layer row;
  the resolution dialog compares both definitions and their sources and requires a value and a
  rationale.
- A required kind with zero resolvable leaves names the kind and department and refuses
  `409 release_not_ready`; the UI explains the resolution action instead of only showing "blocked".
- **Current release / Draft / Compare** are distinct views. Editing shows the layer, the scope of the
  change and the affected consumers (dependent jobs, procedures and bindings) before saving. Saving
  creates a draft release behind a review gate; a published release is never mutated.
- The job-release scope is deliberately separate from the retained capability-scope fixtures: a
  capability contract and a job release are different configuration objects, and the UI says which
  one is in view.

### Sources and retrieval — the transformation into usable evidence

A source record connects the whole chain **source record → extracted content → passages →
reviewed knowledge → published pack → consuming context manifests**, and keeps seven achievements distinct:

1. imported (the source job succeeded);
2. extracted (parsing preserved the content);
3. reviewed (a person checked the extracted passages);
4. published (a pack release names them);
5. eligible for this job (the layer/kind/capability pins select them);
6. retrieved for this query;
7. included in this call (the context manifest).

An imported source is not necessarily extracted correctly; a published source is not necessarily
eligible for this job. The inspector is read-only: it shows the source's origin/provenance metadata
beside the extracted passages and their locator (page/section), and shows each passage's review
state; `source` has no original-content column and `SourceOut` exposes no approval-requirement
field. Enabling or disabling a passage, and recording its review state, have no action yet (see
Honest status). Corrections are proposed as **versioned drafts**, never in-place edits. Quality
signals are explicit: parsing errors, missing tables, duplicates, conflicting statements, freshness,
provenance/licence and the jobs that consume the source. Each source also shows its named verifier
and next review date when assigned/scheduled; no approval requirement is exposed.

**Test retrieval sits beside the content.** The tenant supplies a question and the evidence it
expects, then inspects the returned passages with locator, score and layer. When the expected
evidence is missed, "Save as evaluation case" records a **candidate** with its split and expected
evidence; a person reviews it, and a model's assessment never becomes the acceptance criterion. The
UI keeps **finding evidence** separate from **generating a correct answer**: retrieval can find the
right passage and the answer can still be wrong.

### Memory — records, interpretations and reusable lessons

Every memory detail exposes the record taxonomy — **observation, claim, verdict, decision, blocker,
summary, lesson candidate** — and six questions:

| Question | Required information |
|---|---|
| What is this? | type and status (claim ≠ verified conclusion) |
| Where did it originate? | kind, card, project, run, capability and source (source is a kind — agent, human, system, retro, propose or execution — not an actor id; no step field). A lesson's supporting evidence refs are recorded in `lesson.evidence` and returned by `memory.record_get` as `evidence`, though the Current view does not display them |
| When was it applicable? | recorded time, validity period and supersession |
| Who can use it? | **human inspection authority and agent recall eligibility, separately** |
| What changed? | corrections, superseding records and derived summaries |
| Did it help? | recorded time and source (recall usage and evaluation evidence are proposed) |

**Current / History / Derivation** are distinct views. Cold hits from the derived digest are listed
as a raw list in the Recall panel's "Cold hits (the derived digest)" section; the Derivation view
notes that included and omitted hot rows and conflicts belong beside the record and offers the
rebuild (a dry-run preview of counts, truncation and content hash, then explicit confirmation). The
actions are remember (write a hot row), correct by adding a successor (the original is retained),
exclude from recall (a reason is required and history is kept), set the validity window
(`memory.record_expire`, work-package memory records only; a derived digest cannot be expired or
superseded), rebuild digest and propose lesson (memory policy compare is a documented non-goal — no
table or action; the design-pack preview's "Compare memory policy" control and three-arm table are
a static mock preview only, as noted under the check-workbench coverage below). Lessons are
reviewed and promoted on the memory screen through `lessons.review`
and `lessons.promote`; the Current view's "Did it help?" row shows the record's recorded time and
source.

The **scope selector** that groups the levels by **organisation, work, execution and lifecycle** is
**proposed — not built**: the current memory screen filters records by card id only, and the
lifecycle reads and curation actions are governed by `capabilities:read`/`capabilities:write`
rather than split inspection and recall authorities. In the proposed design one record can appear
in several authorised views without creating several memory stores; a tenant administrator's
ability to inspect records is separate from an agent's permission to recall them.

### Procedural knowledge — the procedure and its pack

Procedural knowledge is the published procedure itself: its intent, ordered steps, actions, gates,
declared outputs and failure branches. There is no separate ontology store to edit. A procedure
names the domain knowledge pack its steps read (`knowledge_pack_ref`); the pack is a pinned
`strata_rag` release and readiness blocks a run before its first step (`409 procedure_not_ready`).
RDF/OWL/Turtle and BPMN/Visio/draw.io remain ingest material: an ontology is imported into
`strata_ingest` and its job id becomes the procedure's pack reference, behind the same source
review and publication gates.

### Explain context — why a run received or excluded information

From a run or call, the run inspector explains the context that was compiled:

- eligible source and memory versions, with their pins;
- what was retrieved, selected, excluded or truncated, **with the reason** for each and its budget
  impact: `kind: "memory"` entries are `included/selected`, `included/digest` (with `truncated` and
  `metadata`), `truncated/memory_limit`, or `excluded` with code `excluded_from_recall`,
  `superseded`, `expired`, `not_yet_valid`, `kind_filter`, `digest_disabled` or `digest_stale`;
  the store's pre-cap overflow entry is `kind: "memory"`, `decision: "truncated"`,
  `code: "history_cap"`, which `cap_manifest_history` replaces/merges with any further overflow
  into one `kind: "history_cap"`, `source: "memory"`, `decision: "omitted"`, `code: "history_cap"`
  entry (with `cap`, `kept`, `omitted`); step entries are `kind: "step"` `included/selected` or
  `truncated/step_limit`; budget accounting names `prompt_budget_chars`, `sections`,
  `memory_limit`, `memory_step_limit`, `memory_steps_selected`, `knowledge_top_k` and
  `rendered_chars`;
- the inheritance rules and overrides that applied;
- a missing required item and the refusal code it produced;
- the budget consumed and the governing policy, refinement and laya-config versions.

The compiled prompt text is **never stored**, so the inspector never renders it. It shows the
recorded manifest, source identities and `prompt_sha256`, and states whether an exact reconstruction
is possible from retained inputs. When it is not, it names what is missing rather than inventing a
transcript.

### Evaluation from every object

The existing S17–S21 instruments gain contextual entry points from sources, passages, packs, procedures,
memory records, policies and jobs. The subject table makes the measured thing explicit:

| Subject | What the tenant measures |
|---|---|
| Knowledge extraction | missing content, incorrect extraction and evidence fidelity |
| Retrieval | expected-evidence recall, relevance and citation coverage |
| Procedural knowledge | missing action text, invalid PDDL literals, contradictory effects and scenario coverage |
| Memory | **proposed — not wired**: recall usefulness, stale/conflicting facts, unsupported synthesis and digest omissions |
| Scope policies | cross-card/project/tenant exclusion and authorised recall |
| Job outcomes | acceptance, failures, latency, context size and cost |
| Prompt recipe | instruction adherence, cost, cache-hit ratio and per-section budget calibration |

Memory evaluation is proposed and not built: the `eval.subject_kind` CHECK allows
`completions`, `copilot`, `process`, `external`, `agent_run` and `prompt`
(`migrations/0221_eval_prompt_subject.sql`; `prompt` added as the sixth kind), so there is no
memory eval subject yet.
Comparing **memory disabled / current policy / candidate policy** is a documented non-goal (no table
or action); the design-pack preview's "Compare memory policy" control and three-arm table are a
static design-preview fixture only (see the check-workbench note below). Replay tests
have a defined time cutoff and isolated memory state so later information cannot leak into earlier
cases. Results show per-case improvements and regressions with sample size, uncertainty and cost;
human review status, model assessment and measured outcome stay visibly separate.

### Review and release

The review path is a queue, not a decorative stepper. Items from all three surfaces — source
corrections, pack versions and binding revisions, procedure drafts, memory lesson promotions and
policy refinements — appear with the required reviewer role (source owner, capability owner, tenant
admin), required decisions, evidence references and age. The change-set lifecycle is **Draft → In
review → Approved → Published (immutable) → Superseded / Rolled back**. Approval records the person,
rationale, timestamp and evidence; a model or the proposing agent cannot approve. Rollback creates a
new version and keeps the supersession audit visible.

### The workflow and its acceptance criterion

A tenant can complete the whole loop through the UI:

> failed run → inspect its evidence and memory → identify the cause → draft a source or policy
> correction → compare against the baseline → review held-out results → approve a new release →
> monitor affected jobs.

The acceptance criterion is that this path is completable with visible evidence and authority at
every step. Backend capabilities that do not exist are labelled **V2 · PROPOSED**; the prototype
never implies that a preview is a working write path.

### Platform research — verified 2026-11-12

Two independent documentation passes verified all 16 links in the review brief. This was a
documentation review, not a hands-on audit of product accounts. The Letta ADE link is the V1 SDK
reference and is marked legacy/deprecated; the concepts are borrowed, not the current product shape.

| Platform | Surface reviewed | Borrowed into the workbench |
|---|---|---|
| Dify | [Knowledge Pipeline](https://dify.ai/blog/introducing-knowledge-pipeline), [Test retrieval](https://docs.dify.ai/en/cloud/use-dify/knowledge/test-retrieval) | visible processing stages with inspectable intermediate inputs; isolated retrieval tests |
| RAGFlow | [chunk management](https://ragflow.io/docs/v1.0.0/chunk_parsing_results_and_knowledge_fragment_management), [retrieval testing](https://ragflow.io/docs/v1.0.0/retrieval_testing) | original document beside extracted passages with a locator; corrections become versioned drafts |
| Letta | [ADE](https://docs.letta.com/v1-sdk/ade), [memory blocks](https://www.letta.com/blog/memory-blocks/) | named, bounded memory sections; visible budgets; explicit edit authority; context viewer and archival search |
| Zep | [graph visualizer](https://help.getzep.com/v4/graph-visualizer-assistant), [graph overview](https://help.getzep.com/graph-overview) | inspect entities/facts/source episodes; follow retrieval steps; validity timestamps and "why do we believe this?" |
| Mem0 | [memory lifecycle](https://mem0.ai/blog/stale-ai-agent-memory-and-how-mem0-dream-fixes-it) | active/superseded/merged/synthesized records; source evidence; current memory versus retained history |
| Guru | [verification](https://help.getguru.com/docs/verifying-and-unverifying-cards), [AI Agent Center](https://help.getguru.com/docs/training-guru-ai-agent-center) | named verifiers, review dates, verification status and a quality log; review queues and explanations |
| Glean | [verification](https://docs.glean.com/user-guide/knowledge/verification/how-verification-works) | source-owner responsibility, verification tasks, deprecation and visible reviewer/date |
| Palantir | [Ontology Manager](https://www.palantir.com/docs/foundry/ontology-manager/overview), [ontology proposals](https://www.palantir.com/docs/foundry/ontologies/review-ontology-proposals) | types, properties, relationships, dependencies, usage and observability; proposals reviewed before integration |
| WebProtégé | [user guide](https://protegewiki.stanford.edu/wiki/WebProtegeUsersGuide) | progressive disclosure: terms and relationships first, formal representation on demand; revision snapshots |
| LangSmith | [evaluation types](https://docs.langchain.com/langsmith/evaluation-types) | curated datasets, baseline/candidate experiments, per-example regressions and production findings becoming test cases |

**What Conveyor does differently:** every correction is a versioned draft behind a review gate
(RAGFlow's in-place chunk edit is not allowed); inheritance conflicts are compile errors resolved
only at the job layer; human inspection and agent recall are separate authorities; compiled prompt
text is never stored; and evaluation is tenant-authored with held-out, paired comparisons rather than
only daily checks derived from real answers.

### Honest status

| Workbench surface | Status |
|---|---|
| Capability → procedure → step, pack pins, retrieval, hot/cold work-package memory, lessons, evals, benchmarks, hillclimb, prompt audit | **V1 · implemented** (S15–S21) |
| Effective job-release configuration over industry/department/job, `department_conflict`, job-layer resolution, dependents | **Implemented subset** — organisation/release layers (`migrations/0074_organisation_layers.sql`, `0109_release_layers.sql`), `crates/store/src/organisation.rs` (`DepartmentConflict`), `organisation_layers.*` / `job_releases.*` actions and `apps/web/src/screens/jobs.rs`; remaining dependents gaps are proposed |
| Seven-state source transformation and passage view (read-only inspection) | **V1 · implemented (read-only)** — `source`, `source_passage`, `source_pack`, `source_pack_member` (migration 0205), `sources.list` / `sources.get` and the sources screen (`apps/web/src/screens/sources.rs`); enabling/disabling a passage or recording its review state has no action yet |
| Correction drafts, per-object evaluation and candidate cases | **V2 · proposed design extension** — no correction-draft table or action, no source/memory eval subject kind, and no dedicated candidate-case model (a miss is saved through `eval_cases.create` with tags/meta) |
| Memory taxonomy, Current/History/Derivation, successor/exclude/expire/digest-rebuild actions | **V1 hot rows and consolidation + curation actions implemented; memory policy compare stays a documented non-goal (no table/action; the design-pack preview's "Compare memory policy" control is a static mock preview only)** |
| Procedure workspace, source review, PDDL steps, knowledge-pack pairing and publication gates | **V2 · implemented** (T16, #448) |
| Explain-context manifest | **V1 · implemented** — `runs.context_get` serves the recorded per-call manifest (prompt identity and `prompt_sha256`, eligible sources/memory, per-entry decisions with reasons and budgets, reconstructability and missing inputs) under SPEC_V2 §7.7; the compiled prompt text is never stored |
| Review queue and change-set lifecycle | **proposed**; the existing approval rows are the seed |

**Instruments carried from V1 (S17–S21):**

- **Benchmark / kata:** pinned SWE-bench suite hashes, image lock, parity grader and gold/empty
  controls; comparison refuses a different suite, oracle or prompt; a service job records
  keep/revert/inconclusive; subject-version trends and baseline promotion.
- **Task eval / hillclimb:** tenant outcome cases, versioned metrics and graders, immutable split,
  digest-bound sign-offs and held-out evidence access. The climb records goal, guardrails, allowed
  changes, prediction/falsifier, noise band, ceiling, cadence and stopping condition. Cost search
  uses caching health → prompt audit → model × effort → prompt climb → joint confirmation.

The quality fixture uses 160 train / 80 held-out cases and 3 repetitions; its approximate noise
floor is `1/sqrt(80*3) ≈ 6.5 pp` and the default decision band is 8 pp. Baseline is 70% held-out;
v1 reaches 85%. For the displayed rep-1 paired comparison, both=53, neither=9, baseline-only=3,
candidate-only=15; the exact two-sided McNemar value is computed from those fixture counts
(`p≈0.0075`). Subsequent training-only improvements are reverted. Benchmark fixture counts use a
separate 50-case instrument (both=18, neither=18, baseline-only=2, candidate-only=12; `p≈0.0129`).
The two instruments are not pooled. These calculations explain the study's local decisions; they do
not measure real application quality.

**Metrics and metering (D37, D52).** Flow, quality, cost, governance and knowledge metrics are
computed read models over rows, never stored opinions. C0–C5 maturity thresholds are calibrated
from real run/approval data and stored as configuration, not hard-coded. A gate that never refused
is flagged. Metering rolls up at tenant, department/industry, programme, project and job, and drills
down to run, step and call; attribution is call → run → card → project → programme → tenant; the
job attribution is the run's binding; the department attribution is the binding's primary
department, with a breakdown by the others; an unattributed call is reported separately, never
dropped. `billing_service` remains the charging system; the conveyor's metering reconciles to it
and a divergence opens an incident. The UI reads the same derivation the API serves.

**The improvement loop is one loop:** alert / failed run / eval delta / prompt finding / coach
escalation → coach card (one interruption, closed remedy set) → kata (six Gets, evidence,
candidate) → development project or procedure/prompt/knowledge change → held-out measurement →
adoption gate (person; dual control) → production (new procedure/job/binding version) → monitoring
and lesson. The kata's inputs are the prompt findings and eval deltas V1 already produces.

## Execution and real actions

The execution room combines the selectable topology with activity, evidence, compiled context, the
permitted tools, readiness and a human gate. A run records its job binding and the release hash it
actually used, its executor kind and its budget. Operator notes append local card memory. Gate
decisions require reasons and record **George · person · Web**. The detailed sample remains
WP-2048; other work packages do not invent a transcript when no sample run exists.

The **compiled prompt** is built at run time from instruction, procedure, role, knowledge and
project/card sections in trust order, with character budgets, a measured refusal over budget and a
recorded `prompt_sha256`; the compiled text is never stored. For an `internal_agent` step the four
sources — knowledge, episodic memory, the PDDL request and the curated tool list — are compiled into
the same envelope; there is no other prompt compiler.

The **coding catalogue** remains available as a local source snapshot: 367 API operations from the
coding gateway's OpenAPI (via the `n8n-nodes-coding` package), with original resource/operation
names, routes, fields and producer/observer metadata. It is the V1 reference for the coding
toolkit's operations; n8n is a retired system, not a tool, and the V2 tool estate imports the
toolkit through the broker. Registration and agent grants stay separate; a producer response alone
never establishes verification.

## Tenant administration — BYO credentials, integrations, licences and tiers

The studio's tenant-administration surfaces are implemented in the Rust app (`/settings/providers`,
`/settings/integrations`, `/settings/licences`, `/measure/model-tiers`); the studio documents them
and the Tools screen shows the V2 credential-profile and toolkit-licence vocabulary.

- **Providers & credentials** (`/settings/providers`): real `secrets.list/create/rotate/delete`;
  only metadata is read back and no action reveals a value. The wired names are
  `strata_ingest.token`, `strata_rag.token` and `laya.token`. inference-router, mlx-api, image-gen,
  tts, asr, webscraper_service, the w2v orchestrator, the agent-platform MCP relay and the Telegram
  bot are planned rows; the Telegram bot token is deployment configuration today. A missing token is
  a refusal, never a silent fallback. In V2 these become **credential profiles** resolved by the
  broker by alias; the prompt and the `tool_call` row never carry the value.
- **Integrations** (`/settings/integrations`): MCP and Telegram bind/unbind are real
  (`channels.bind/unbind`; the Telegram config uses `chat_id` and `topic_id`); Keycloak is the app's
  real `/config.json`; schedules, deliveries and webhooks are real. `channels.list` is a declared gap
  and the screen names it. MCP and Telegram are **channels**, never executors.
- **Licences & billing** (`/settings/licences`): `licences.get` and the billing document are real;
  the service × user matrix is a preview. The toolkit's `licence app` links entitlement to the tool
  estate. The proposed contract is a tenant-scoped `service_licence` table plus
  `service_licences.list/assign/revoke`; the seeded seats are super-admin, execution, kata and the
  test users. The matrix uses the w2v slot vocabulary (`llm`, `vlm`, `image`, `tts`, `asr`, `ocr`,
  `video_gen`) plus strata_ingest, strata_rag, laya, inference-router, mlx-api and the w2v
  orchestrator. w2v's licence states are `active | expiring_soon | expired | revoked | none |
  not_onboarded`; the conveyor's own `app_licence` states are `active | expired | revoked |
  unknown`.
- **LLM tiers (future).** The vocabulary and form mirror fr's real `/settings/llm-provider`:
  `__default__`, `small` (flash), `medium` (reasoning), `high` (frontier); each tier carries a
  provider, model, base URL, a write-only API key with a keep/clear tri-state, temperature and max
  tokens, plus Test / Save / Remove. A tier with no row falls back to the default. The licence
  posture is `local_allowed | byo_required | platform_only`. SPEC_V2 makes model providers and
  `model_ref` conveyor-owned; no model-tier registry exists today. The proposed contract is
  `model_tiers.list/upsert`; `/measure/model-tiers` is a labelled preview whose only live controls
  are links into evals, benchmarks and hillclimb.
- **GPU and media slots.** The service vocabulary follows w2v_frontend's tenant slots: `llm`,
  `vlm`, `image`, `tts`, `asr`, `ocr` and `video_gen`; each slot's real form is provider type, base
  URL, model, a voice for `tts`, and a write-only key with a fingerprint and Replace / Clear /
  Keep, plus Load models / Test / Save / Remove. `webscraper_service` and `media_discovery` are
  platform-only in w2v; `w2v_orchestrator` is the backend and its tenant licence belongs in the
  licence matrix. The agent's provider form adds Name, Kind (`openai | laya | w2v`), comma-separated
  Models and a Remove-the-stored-token control; care-bus's route config adds region, timeout,
  fallback chain, PII redaction, vision EXIF and a monthly spend cap. The conveyor preview shows the
  union of those fields and wires none of them.

These surfaces do not change the boundaries above: no action, table or event was added by the
design pack, and every preview row is local design data.

## System architecture

The **System architecture** destination (`architecture`, under GOVERN & DESIGN) is the reverse map
of this design pack: it draws SPEC_V2 and then shows which studio destination views which part of
it. It is a design study, not a claim that V2 exists.

### High level — ArchiMate 3.2

Three inline-SVG views use the ArchiMate 3.2 notation and layer bands:

- **Organisation and work** (motivation + business): principles AP-01…AP-33, the tenant and human
  approver, the PM/coach/kata/delivery/operations/reviewer positions, the four processes, the four
  services and the objects (job release, job binding, card, approval, run, evidence, memory, pack,
  lesson). Solid = V1 implemented; dashed = V2 proposed; each element carries a V1/V2 chip.
- **Platform and integrations** (application): Web/Telegram/MCP channels, the conveyor components
  (API/ActionSpec, domain, workflow, executors, decision ladder, knowledge/memory, tool broker,
  instruments, metering, auth, storage, events) and the backend services (laya, inference-router,
  strata, toolkits, MinIO, billing/licenses, Keycloak). The agent platform is a channel only.
- **Deployment** (technology): ingress → `conveyor :8930` pods → Postgres 19/MinIO; Flux and the
  registry; the external services; and the explicit “no Redis, no new port, no external executor”
  constraint. The tool broker is in-process.

A notation legend names the element shapes, the relationship line types and the V1/V2 status
convention. Every view cites its SPEC_V2 sections.

### Low level — Mermaid

Thirteen `.mmd` sources are pre-rendered to light and dark SVG pairs at authoring time and
committed under `architecture/diagrams/`; `scripts/build-architecture-diagrams.sh` regenerates them.
The page never loads a Mermaid runtime and makes no external request. The diagrams cover:

- the component/context flow, the run-execution sequence (procedure vs internal_agent, binding
  check, prompt compile, gates), the seven-step tool-broker sequence with its 409/403/422/429
  refusals, the run state machine and the L0–L3 decision ladder;
- three ER diagrams (organisation/work, execution/decisions, knowledge/tools), the knowledge
  pipeline (SOP/RDF/BPMN/chat → PDDL + pack → review → publish → pin → run) and the memory /
  lesson lifecycle;
- the one improvement loop and the T0–T17 slice DAG.

The Mermaid source is shown in a collapsible block under each figure; `check-architecture.cjs`
asserts it is byte-equal to the `.mmd` file, so the picture and the source cannot drift.

### UI map

A Mermaid overview plus a table for **every sidebar destination**: page id, architecture
element(s), SPEC_V2 section(s) and status (`R` V1 implemented, `P` V2 proposed, `L` legacy study).
A second table lists the tenant-administration app surfaces (providers, integrations, licences,
model tiers) that are not mockup destinations. The map is the explicit answer to “where does this
feature live in the design?”.

### Honest status

The ArchiMate views, the Mermaid sources and the UI map are **design-study artefacts**. No V1
element is changed by this page; every V2 element is a proposal. The page is one destination in the
same offline pack and obeys the same no-backend, no-network, no-write-path rules.

## Destination map

Status: **R** = V1-implemented surface, **P** = V2 studio preview page (ribbon, no backend call),
**L** = legacy study retained with a banner, **live** = a real `apps/web` destination (see "Live V2
shell" above). Existing page ids and routes are unchanged; new destinations are additive.

| V2 destination | Studio page id | Screens | Status |
|---|---|---|---|
| Today / programme control | `overview` | Delivery map, integrated plan, gate readiness | R |
| **Portfolio** | `portfolio` | Public L1 portfolio dashboard (duration, completion, programme progress tranche → project → work package, issues, action items); signed-in console: in-flight, programmes, dependencies, backlog & WSJF, cadence & capacity, metering; live L2 programme delivery view at `/portfolio/:programme_id` (#3189) | **live** (`/portfolio`, `/portfolio/:programme_id`) |
| **Programme definition** | `programme` | Definition, benefits map & profiles, tranches & reviews, benefits realization | **live** (`/programme`) |
| **Architecture capability** | `adm` | Capability, ADM phases, artefact repository, board & compliance | **live** (`/design/adm`) |
| **Meetings** | — (app-only) | Invitations, meeting room, decisions, minutes, messages | **live** (`/meetings`, `/meetings/:id`, T19) |
| **Documents** | — (app-only) | Outputs register, Markdown detail, revisions, publish window | **live** (`/documents`) |
| Projects | `projects` | live/snapshot programme workspace: project list, board, plan, linked issues, text outputs, public feedback, publish | R (V1 fixture retired; #70 live/snapshot) |
| **Plan** | `plan` | WBS, baseline vs forecast, registers, change control | **live** (`/plan`) |
| Execution room | `execution` | tenant runs, steps, gates, inputs, executor kind, job binding, release pin, tool-call ledger, explain context (`runs.context_get` / `context.manifest_get`) | **live** (`/execution`) |
| Decision inbox | `decisions` | approvals | R |
| Run history | `runs` | runs, two executors, binding pin | R |
| **Organisation** | `organisation` | authority matrix, approval policies, decision ladder, refinements & laya config, job performance; chart/RACI/seat routes in `apps/web/src/screens/org_chart.rs` (#3191) | **live** (`/organisation`, `/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`) |
| **Jobs** | `jobs` | catalogue, departments, releases, bindings, anatomy, legacy import | **live** (`/jobs`) |
| Agents / executors | `agents` | internal agent configuration | R + P note |
| **Tools** | `toolkits` | toolkits, bindings & grants, calls, probes, BYO, authoring, storage, credential profiles | **live** (`/tools`) |
| Project types | `types` | definition, used by, versions | R + P V2 types |
| **Procedures** | `procedures` | workspace, SOP intake, RDF/OWL & process docs, PDDL, knowledge-pack pairing, process map, publish | **live** (`/procedures`) |
| Capabilities | `capabilities` | definition, used by, versions | R |
| **Authoring** | `authoring` | intake queue, drafts, review & publish, dependency status | **live** (`/authoring`) |
| Assurance & baselines | `assurance` | traceability, architecture cycle, registers, baselines | R |
| Flow & constraints | `constraints` | flow/coach; the TOC study is optional | L |
| Requirements / principles / models | `requirements`, `principles`, `models` | governance and ArchiMate/UML | R |
| Knowledge design / sources / memory | `knowledge-design`, `knowledge`, `memory` | effective configuration, source transformation, record lifecycle, review & release, evaluation | R + P workbench; live app at `/knowledge`, `/knowledge/sources`, `/knowledge/memory` |
| **Repository connect** | — (app-only) | repository connect/manage, project link, probe state (`apps/web/src/screens/repositories.rs`) | **live** (`/repositories`, T18 #3179) |
| **Development project** | — (app-only) | charter, ordered steps, review/merge/deploy gates, close/rollback (`apps/web/src/screens/development.rs`) | **live** (`/development`, T18 #3179) |
| **Issue backlog** | — (app-only) | live issue registry joined to projects and development units (`apps/web/src/screens/issues.rs`) | **live** (`/issues`, T18 #3179) |
| **Sales pipeline & SDR** | — (app-only) | the M3 sales records and SDR policy/handover reads (`apps/web/src/screens/sales.rs`) | **live** (`/sales`) |
| **Marketing & GTM** | — (app-only) | campaigns, GTM plans, cadences, runs and handovers (`apps/web/src/screens/marketing.rs`) | **live** (`/marketing`) |
| **Strategy rooms** | — (app-only) | Business Model Canvas, Operating Model and Go-To-Market rooms over `strategy.set_get`, `strategy.artefact_list`, `strategy.artefact_get`, `strategy.icp_list`, `strategy.icp_get`, `strategy.icp_match`, `models.list` and `campaign.list` (`apps/web/src/screens/strategy.rs`) | **live** (`/strategy/business-model-canvas`, `/strategy/operating-model`, `/strategy/go-to-market`) |
| **Capability scope** | `scope` | the outcome chain, the three interaction surfaces, the product applications, the capability domains with their measured status, the CMMI-5 improvement loop and the non-goals (SPEC_V2 §0, D80–D86) | design study (public); app tab `/programme?tab=scope` |
| **Risk** | `risk` | the risk dashboard from the published snapshot: totals, inherent 5×5 heatmap, top risks, mitigation plans and linked work-package progress (SPEC_V2 §5.5; #2965) | design study (public) |
| **Governance & compliance** | `governance` | the governance and compliance posture computed from the published snapshot only: boards and board decisions, approvals by gate, policy review dates (when policy rows are published), architecture compliance reviews and waivers, compliance exceptions, obligations and controls with coverage, assessments and control tests, findings, CAPA, the commitments calendar and links to the Claude session records (SPEC_V2 §5.5/§8.1; #2983) | design study (public) |
| **System architecture** | `architecture` | ArchiMate high-level views, Mermaid low-level design, UI destination map | design study; app route `/architecture` |
| **Improve** | `improve` | kata queue, six Gets, coach, lessons, adoption | **live** (`/improve`) |
| Evaluation / benchmark / hillclimb / audit | `evals`, `benchmarks`, `hillclimb`, `usage` | S17–S21 instruments | R |
| **Metering** | `metering` | roll-ups, attribution, metrics & maturity | **live** (`/metering`) |
| **Operations** | `operations` | incidents, on-call, runbooks, read/write, postmortems, andon | **live** (`/operations`) |
| **Content studio** | — (app-only) | speech, transcription, captions, music, recording, design, decks, video, reviews, blueprints | **live** (`/studio`, `/studio/:tool`, `/studio/edit/:card_id`, T15) |
| **Canvas and chat rail** | — (app-only) | the shell canvas and subject-bound chat rail | **live** (`/copilot`, T18) |
| Agent job types | `jobtypes` | historical 92-entry snapshot | L |
| Coding action catalogue | `tools` | 367 coding operations | L |

## Existing implementation versus proposed UI

**Implemented in V1 (the Rust app, live at `conveyor.nonagentic.ai`):** the one binary with
projects, boards, lists, cards, runs, approvals, procedures, capabilities, capability agents,
knowledge/memory bindings, the inference ledger, the native SWE-bench harness, evals, the eval
hillclimb and the compiled-prompt pipeline; secrets, channels, webhooks, schedules, notifications,
`licences.get`, billing, members, roles, audit and the admin surfaces. At `main@ed29d98bfa` the
measured record is **307 tables** in 13 bounded contexts
(`docs/design/architecture/data-architecture.md`) and **1,369 actions**
(`docs/design/data/actions.json`). `docs/evidence/v2-coverage.json` measures **84 `exists`** and
**0 `extend`** across the §10.3–§10.5 spine, including all eighteen §10.5 destinations in the
Live V2 shell table above; the T18 development surfaces, tools, Execution, Architecture
capability, Meetings, Documents, Content studio and Canvas are live app routes. The eval screen
already exposes cases/runs/report/sign-offs/climb; the benchmark screen permits gold/empty
controls and refuses unavailable subject arms.

**V2 tables and actions in the Rust app:** the organisation spine (`industry`, `department`,
`job_catalogue`, `job_release`, `job_binding`); the plan spine (`wbs_node`, `project_baseline`,
`project_register_item`, `project_dependency`, programme shared config and cadence); the MSP
programme layer (`programme_tranche`, `benefit_profile`, `benefit_link`, `benefit_transition`,
`stakeholder_profile`, and the extended `governed_asset` kinds); the architecture capability
(`architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`,
`artifact_type`, `adm_profile`, `architecture_contract`, `architecture_compliance_review`,
`architecture_waiver`, `governance_body`, `architecture_maturity`,
`architecture_skill_assessment`); the decision tables and laya client; PM/coach/kata/development/
operations jobs; lessons; SOP/RDF/BPMN ingestion; tenant asset authoring; the tool estate (`tool`,
`toolkit`, `tool_binding`, `tool_call`, the broker, BYO and authoring); metering roll-ups; the
MinIO storage adapter; and the knowledge and memory workbench (the implemented subset of
effective job-release configuration, the seven-state source transformation, memory record
lifecycle and derivation views, the explain-context manifest) are implemented in the Rust app
(migrations 0040–0055 and later; the actions in the served spec). The change-set review/release
queue (distinct from the implemented `review.inbox` queue over `review_item`, and the four-class
cross-project `review.artifacts` union over `document`, `delivery-manifest`, `review_item`/`run`
and `run_annotation`) and per-object evaluation remain proposed (Honest status above). The design
pack renders these surfaces as labelled previews; the Rust app implements the live destinations
that have a route and a screen. The measurement is not a claim that every slice is closed: the
seat-scoped conversation surface is open unit #3045, while the wave-2 completion lane merged as
PR #3266 (`6b56c67aa7`) closing T18 (#3141) and T6/T7/T14 (#3136), T13 (#3133), T1/T2 (#3140)
and T20 closure evidence (#3142); the 2026-12-23 reconciliation (issue #3479) supersedes the
T13/T14/T15/T20 closure reviews and keeps T12's, T6's and T7's measured residuals open. Those
claims stay recorded in this pack; nothing here closes them.

The V1 retention is concrete: capability packs, `strata_ingest`/`strata_rag` retrieval, hot
work-package rows and cold digests, lesson promotion, the compiled-prompt pipeline and the S17–S21
instruments exist in the Rust app. The design pack itself is a static preview and adds no table or
action of its own. The Rust app independently implements the source model and seven-state
inspection (`source*` tables in migration 0205; `sources.list` / `sources.get`), the memory-record
read model, taxonomy, Current/History/Derivation views and lifecycle actions
(`memory.records_list`, `memory.record_get`, `memory.record_supersede`, `memory.record_exclude`,
`memory.record_expire`, `memory.digest_rebuild`), memory exclusions
(`memory_record_exclusion`), the run-context manifest (`run_context_manifest`,
`run_context_call`; `runs.context_get`), the procedure workspace (T16) and the knowledge, sources
and memory screens (`apps/web/src/screens/`). Organisation inheritance (`department_conflict`
resolution) is implemented in `crates/store/src/organisation.rs` and the
`organisation_layers.*` / `job_releases.*` actions; per-object evaluation remains a design preview.

## Files and boundaries

`studio.html` is the entry point. `studio.js` / `studio.css` retain the S12 editors and
workbenches; `enterprise.js` / `enterprise.css` supply the programme surfaces and the sources &
retrieval workbench; `learning.js` / `learning.css` add knowledge design, the effective
configuration and review surfaces, scoped memory and measurement; `v2.js` / `v2.css` add the
SPEC_V2 destinations (portfolio, plan, organisation, jobs, procedures, authoring, improve,
operations, tools, metering), the procedure workspace, the explain-context panel and the V2 sidebar
and banners; `architecture.js` / `architecture.css` add the System architecture page, its ArchiMate
model and the UI map; `architecture/diagrams/` holds the Mermaid `.mmd` sources and their
pre-rendered light/dark SVG pairs; `job-catalogue.js` and `coding-catalogue.js` are local source
snapshots. Local IBM Plex fonts and code-native SVG are used. The architecture page adds only the
committed SVG diagram pairs beyond the existing stylesheets.

`data/` is the live-data boundary. `data/snapshot.js` is a placeholder by default
(`window.CONVEYOR_SNAPSHOT = null`, DESIGN mode); `conveyor snapshot --out docs/design/data`
overwrites it with a `design-snapshot/v1` payload plus the raw `manifest.json`,
`programme.json`, `organisation.json`, `config.json`, `work.json`, `artefacts.json`,
`measure.json`, `secrets.json`, `evidence.json` and `feedback.json` files. When the payload is
present, the Portfolio, Organisation, Jobs, Plan (Boards tab) and Metering pages replace the
fixtures they cover with the platform's own rows and show a **LIVE** ribbon with the payload hash,
timestamp and git sha; every destination or tab with no live source keeps the DESIGN ribbon.
The Plan **Boards** tab is a join, not a seed: it renders each project's issues from
`programme.json`'s `issue_registry` (and the project's `meta.issues`) against the `work.json` cards
and runs. A unit with no real card is shown as **not intaken**; there is no committed plan
fallback. `data/issues.json` is the committed GitHub issue registry (generated by
`scripts/fetch-issues.sh`). The payload never calls GitHub or the app backend at page load.

### Two surfaces — the snapshot and the console

The pack has two deployments with different contracts:

- **The public snapshot** (`conveyor.nonagentic.ai/design`, served by the app image;
  `nonagentic.ai/design` 308-redirects here): read-only. The page load never calls GitHub or
  the app backend, there are no accounts, and the privacy contract is structural rows only. On a
  checkout with no snapshot it is the offline `DESIGN` study. Everything resets on reload except
  the theme preference.
- **The operator console** (the same `conveyor.nonagentic.ai/design` origin, signed in): the same
  pack, same origin as the API. `console.js` loads `/config.json` from that origin, signs in with
  auth-code + PKCE S256 against realm `conveyor` / public client `conveyor-web` (the access token
  is held in memory, ADR 0001) and calls the API the server already serves. The Plan **Boards**
  tab then renders the tenant's own projects, boards and cards from the read routes and offers
  the real card loop — `cards.create` (intake an issue), `cards.move`, `cards.comment`,
  `cards.claim`, `cards.release` — gated by `GET /api/actions` and by the session. The
  **Projects** destination adds the programme workspace: project create/edit/close
  (`projects.update` under If-Match), a card's **Start run** (`process_runs.start`, bound by the
  card's `meta.process_key`), text outputs (`documents.compose` / `documents.update`, with the
  `publishable` flag), feedback intake and **Publish**. Start run and the Execution room
  (`runs.list`, `runs.get`, `runs.cancel`, `approvals.decide`) are the same actions the V1 web
  screens use; the old `projects.execute` stub is no longer rendered. Publish enqueues
  `publish.design`, which builds the pack and opens a pull request that updates `docs/design/`
  in the pack repository (the target is repointed in #364); the console never merges it. Every control produces the action request it names; nothing is
  simulated on this path. Signed out (and on any origin with no config, including `file://`)
  there is no API request and no write control.

The image's web stage copies the generated documents (`docs/`) and the data directory beside the
runtime files, so the console's Documents destination and data links resolve. The console gate is
`docs/design/scripts/check-console.cjs`: the signed-out pack is asserted to make zero API requests,
the signed-in pack is asserted to send the intake/move/comment/claim/release requests, and the
401/412 paths are asserted to be rendered rather than retried. `check-studio.cjs` keeps asserting
zero external network dependencies for the offline study.

Runs, steps, gates and text outputs are wired. The live record is not empty: the 2026-12-15
snapshot (`docs/design/data/work.json`) carries **417 runs**, **1,021 approvals**,
**907 approval decisions**, **562 cards** and **715 comments**, so the Execution room renders the
tenant's measured queue; binary artefacts and object storage remain a separate unit. Native
dialogs, text-labelled status, keyboard navigation, reduced motion and internal scrolling support
the interaction study. Wider WBS tables, models, timelines and graphs keep internal scroll.

Regenerate the historical snapshot with:

```sh
python3 docs/design/scripts/build-job-catalogue.py
```

The script reads sibling repositories, writes only `job-catalogue.js` and records the RM source
SHA-256. It is a display extractor, not an executable migration or a parser of live n8n prompts.

## Verification

Six headless Chrome passes run against `studio.html` using `playwright-core` and local Chrome; set
`NODE_PATH` if Playwright is installed outside this repo, `CHROME_BIN` for a non-default browser,
and `CONVEYOR_QA_OUTPUT` to change the screenshot directory (defaults to the system temporary
directory). Run from any working directory (counts measured 2026-11-16):

```sh
node docs/design/scripts/check-studio.cjs       # 233 checks
node docs/design/scripts/check-learning.cjs     # 139 checks
node docs/design/scripts/check-v2.cjs           # 180 checks
node docs/design/scripts/check-workbench.cjs    # 119 checks
node docs/design/scripts/check-architecture.cjs # 146 checks
node docs/design/scripts/check-data.cjs         # snapshot gate (DESIGN: no-op)
```

`check-data.cjs` is the generated-data gate: when `data/snapshot.js` carries a payload it verifies
the manifest schema, every file's SHA-256 and byte length, the `window.CONVEYOR_SNAPSHOT`
assignment, the secret-metadata-only rule, the absence of emails and credential-shaped strings,
and that `studio.html` loads the snapshot before `v2.js`. With the placeholder it reports DESIGN
mode and exits 0.

- `check-studio.cjs` covers programme switching, project creation, WBS expansion, job authoring
  and publication, work-package creation, human decisions, immutable execution pins, baseline
  change, TOC inspection, source ingestion, provenance, cited retrieval, missing-pack refusal, pack
  publication, hot memory, consolidation, context manifests and original coding-option lookup.
- `check-learning.cjs` covers independent capability/process/agent selection, memory-policy
  narrowing, all eight memory levels, card recall isolation, lesson curation, sign-off requirements
  and invalidation, analyzer/reviewer views, noise-band refusal, stall triage, one-round approval,
  training-only revert, paired exact comparisons, incompatible instrument/oracle refusal,
  independent instrument/campaign state, case authoring, cost guardrails, adoption drafts and
  prompt audit decisions.
- `check-v2.cjs` covers the ten V2 destinations and the System architecture map at 1440/1024/390,
  deep links and breadcrumbs,
  programme switching and WSJF, dependency-cycle refusal, change control with and without a
  rationale, dual control and the decision ladder, release/binding/stale-binding refusal, SOP and
  PDDL refusals, procedure versioning, publish readiness, authoring dependency blocks, kata/lesson/
  adoption gates, dry-run and destructive approvals, the andon cord, probe unbinding, effect
  ceilings, the tool-call ledger, BYO and tool authoring, metering drill-down and the run-inspector
  binding/tools panel — plus the V1 banners on the legacy surfaces.
- `check-workbench.cjs` covers the knowledge and memory workbench: the effective-configuration
  inheritance table and conflict resolution, missing-required refusal, Current/Draft/Compare,
  dependents and the review/release queue (reviewer roles, change-set states, no agent approval,
  rollback and supersession); the seven source states, passage locator and correction draft, quality
  signals, retrieval test with expected evidence and the candidate eval case; the memory taxonomy,
  six questions, Current/History/Derivation, successor/exclude/digest actions and one-reference
  lesson refusal; the procedure workspace, usage and validation refusal; the explain-context
  manifest with reasons, budget, hash and reconstruction status; and the object-evaluation subjects
  and memory three-arm comparison (a static design-preview fixture only; comparing memory disabled
  / current policy / candidate policy remains a documented non-goal — no table or action) — at
  1440/1024/390.
- `check-architecture.cjs` covers the System architecture destination: title/breadcrumb/sidebar and
  deep link, the five tabs, the three ArchiMate views and their legend, all thirteen embedded Mermaid
  sources (asserted byte-equal to their `.mmd` files), the five runtime, five data/knowledge and two
  improvement diagrams, every sidebar destination in the UI map, the four tenant-administration
  rows, 1440/1024/390, the dark-theme SVG pair and no runtime errors, failed assets or external
  requests.

All five passes record no runtime errors, failed assets or external page requests. Each V2
destination and each workbench surface was checked at **1440, 1024 and 390 pixels**; mobile
navigation and Escape dismissal were checked in the studio pass. Screenshots cover the ten V2
destinations, the workbench surfaces, the architecture views, the mobile portfolio and the dark
operations view. JavaScript syntax, local asset resolution and `git diff --check` are part of the
final gate.

These checks verify the offline interaction study, not backend integration, security enforcement,
scheduling calculations, semantic model legality or standards conformance.
