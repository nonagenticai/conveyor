# The core-app feature inventory for the nine-floor game and the Leptos UI

Status: Complete · Date: 2026-12-02 · Baseline: `main@46685b3bff25d6a2d5d534aef350f06f81190346`
Owner direction: 2026-12-01 (the nine-floor building; two permanent clients), re-scoped 2026-12-02
(the five core mechanics below) · Issues: #1223 (the merged backend inventory), #1246 (this
extension) · Record: `docs/plans/GEMBA-WALK.md` §9 · `docs/design/GEMBA-WALK-SPEC.md` §2–§5

The nine-floor game is a client of the existing contract, and the Leptos UI is the primary one. This
inventory tests both claims: for each capability the vision names, it records the surface the
capability needs, whether the server already serves it, what the primary UI and the game already
carry, and — where the server does not — the owning unit. The registry is the 658-name
`docs/design/data/actions.json` at the baseline; a literal `GET` counts the same as an action, and
the plan's honest gate is the fallback for anything absent.

## 1. How this was measured

- The registry: `docs/design/data/actions.json` (`.actions`, 658 names) at the baseline. Every
  present row cites its action names; every ABSENT row carries the scan that returned no name.
- The source of each family: the module header and the `#[crate::action]` attributes under
  `crates/actions/src/**`; the effect, kind, scope and tenancy quoted here are the attribute's.
- The primary UI: `apps/web/src/app.rs` (the route list) and its screen modules; a capability that
  has no route is a Leptos gap even when the action exists.
- The protocol already written down: `docs/SPEC_V2.md` §5.1 (D49, superseded here), §6.6
  (collaboration: handoffs are cards, structured requests, message threads) and §6.8 (meetings: the
  decision forum, human and seat participants, typed positions).
- A capability is PRESENT only when the server serves it today; PARTIAL names both the present
  surface and the missing piece; NO NEW SURFACE means the client derives it from an existing read
  or the frozen census.

## 2. Capability matrix

| Capability | Required surface | Verdict | Registry citations | Evidence |
|---|---|---|---|---|
| Strategy (BMC/OM/GTM) | artefacts (documents or architecture artefacts) plus reads and writes | ABSENT | — | a case-insensitive match for strateg, business, market, canvas, operating over the 658 names returns 0 of 658; generic documents and architecture artefacts exist, but the 79-category output standard has no BMC, OM or GTM category and refuses unknown categories; no slice plan owns it |
| Cluster intelligence (B-2) | cluster runtime reads | PRESENT | `ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`, `ops.ci_status` | the T7 read family table at `crates/actions/src/ops/mod.rs`; the four gated writes (`ops.restart`, `ops.scale`, `ops.rollback`, `ops.flag_flip`) are the same family |
| Hardware and OS intelligence (B-3) | host and OS status, logs and metric reads | PARTIAL | `ops.host_status`, `ops.host_logs`, `ops.host_restart_unit` | `crates/actions/src/ops/host.rs` (T7, #172) reaches a bare-metal host through its fixed-verb agent; no CPU, memory, disk or OS-metric read is in the registry |
| Andon | engage and release writes, a state read and an event stream | PARTIAL | `andon.engage`, `andon.release` | both writes exist, scope andon:write, tenancy tenant, and the tenant-wide events `andon.engaged`/`andon.released` fire on transition (`crates/actions/src/control/andon.rs:24-26`); enforcement covers `runs.create`, `workflow_runs.start`, `process_runs.start`, `cards.assign` and worker claims; there is no state/history read, so a fresh client cannot hydrate from the event stream alone, and the scope is the tenant singleton |
| Roles and hiring | catalog reads, role definition, seat creation and hire | PARTIAL | `departments.list`, `departments.create`, `job_catalogue.list`, `job_catalogue.create`, `job_releases.publish`, `job_bindings.list`, `job_bindings.create`, `positions.list`, `positions.create`, `positions.update`, `positions.chart`, `roles.policy_get`, `members.set_role` | T20 U1–U2 (`crates/actions/src/positions.rs`); a human holder change exists as `positions.update.holder_user_id` (line 153); the agent executor binding is set only at `positions.create` and has no update field, so a post-create agent re-binding (the hire flow) has no action |
| Presence | a stream, a read and live run control | ABSENT | — | a match for presence over the 658 names returns 0 of 658; no presence read, store or topic exists; `runs.cancel` is the only stop and there is no `runs.nudge`/steer action or executor hook |
| Building graph | none — derived from the frozen census | NO NEW SURFACE | — | a match for floor, building, room, world over the 658 names returns 0; the client's source is the 56-route census the mock already embeds, and SPEC §4.1 fixes one home room per route |
| Agent figures and inspection | the position graph, live state and the record sheets | PARTIAL | `positions.chart`, `positions.list`, `capability_agents.list`, `runs.list`, `agent.run` | `positions.chart` returns the command graph and each seat's scope and holder, but its RACI overlay is empty (use `raci.matrix`); `agent.run` refuses direct invocation (`crates/actions/src/workflow/agent.rs:235`) and the only live conversation is the S10 copilot, so no per-agent conversation or live roster exists |
| Application intelligence (B-1) | runtime and tenant-state reads | PARTIAL | `runs.list`, `runs.get`, `workers.list`, `jobs.list`, `audit.list`, `licences.get`, `tenants.get`, `billing.summary`, `metrics.flow`, `metrics.usage`, `ops.pods`, `ops.logs` | the run, metric, worker and tenant families observe the app; `workers.list` already returns tenant queue counts by kind/status plus hosts and is used by `/settings/admin`; what is missing is lease, live-run and deployed-revision detail plus a build-identity action |

## 3. The plan's §9 reconciliation

The plan's building matrix (2026-12-01) marked both basement-intelligence rows absent. The registry
contradicts that for the cluster and qualifies it for hardware:

- **Cluster intelligence is present.** The T7 family serves pods, deployments, events, logs, Flux
  status and CI status, and the four gated writes act on the same objects. Basement −2 can be built
  on it without a new surface.
- **Hardware and OS intelligence is partial.** Host status, host logs and the destructive
  host-restart action exist through the fixed-verb agent; what is missing is a metric read (CPU,
  memory, disk, OS), so the floor can show state but not load.
- **Andon is partial, not present.** The two writes and the two events exist, but there is no state
  read and the events fire only on transition; the scope is the tenant singleton.
- **Agent figures are partial, not present.** The static chart exists; direct interaction does not.
- The other rows stand: strategy is absent (0 of 658), the role reads are present with define/hire
  partial, and presence is absent.

The plan's matrix is updated to point at this inventory and to the owner's 2026-12-02 re-scope.

## 4. The floors

Each row names the backend state, the verdict, the registry citations, the primary-UI surface and the
game surface. The last two columns are what the capability means for each client; the game's room
names are the mock's own (`docs/design/game.html`).

### Strategic 2

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Strategy artefacts (BMC, Operating Model, GTM) | no action or artefact type; the output standard refuses the categories | absent | — | absent | the three strategy rooms; honest gates |
| C-level seats and authority | positions, authority and RACI actions exist; the seat set is tenant configuration | present | `positions.chart`, `authority.list`, `raci.matrix` | `/organisation` lists departments and jobs; no chart or RACI UI | executive council and director figures |
| Company organisation template | the model can create the seats; the seed carries five software departments and engineering jobs, not the nine staff departments or fixed roles | partial | `departments.list`, `job_catalogue.list`, `positions.list` | the catalogue is managed manually; no template or import | the nine director desks and the role dialog |

### Strategic 1

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Enterprise architecture and the Architecture Board | architecture artefacts, contracts and reviews exist | present | `architecture.artifacts_list` | `/design/adm` and the artefact tab | EA desk and the Board |
| Senior operations leadership and staff groups | nested departments, organisation layers and positions exist | present | `departments.list`, `positions.chart` | `/organisation` list only | leadership and staff desks |

### Tactical 2

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Portfolio hierarchy (multiple portfolios, programmes, solo projects) | the in-flight read is computed; no portfolio row; `programme` has no portfolio; `project.programme_id` is nullable; D49's single computed portfolio is superseded by the owner's 2026-12-02 direction; the decision is `portfolio_id` on programme and project, with a solo project carrying `portfolio_id` and a null `programme_id` | partial | `portfolio.in_flight` | `/portfolio` is a roll-up | the portfolio offices |
| Programme organisation (programme management and its office) | programme actions and positions at programme scope exist | present | `programmes.list`, `positions.chart` | the programme screen | the programme offices |
| Central change office, the portfolio offices and the Kata Office | positions exist; the Kata reads exist; no central office entity beyond the seat graph | partial | `positions.chart`, `kata.list`, `coach.interrupt` | `/improve` for kata; no office view | the Central CMO, the PMOs and the Kata Office |
| Department directors | departments and positions exist | present | `departments.list`, `positions.chart` | `/organisation` list | the nine director desks |

### Tactical 1 (Staff)

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Staff department groups | nested departments and positions exist | present | `departments.list`, `positions.chart` | `/organisation` list | the five staff desks |
| Programme management and the programme office | programme actions and programme-scoped positions exist | present | `programmes.list`, `positions.chart` | the programme screen | the programme offices |
| Kata management | kata and lesson actions exist; no coach queue read and no kata topic | partial | `kata.list`, `lessons.propose` | `/improve` | the Kata Management desk |

### Operations 2

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| IT operations groups (security, incidents, requests, monitoring, standards, architecture) | the ops reads, the T13 standards and the architecture family exist; the grouping is department configuration | present | `ops.pods`, `ops.host_status`, `positions.chart` | `/operations`, `/evals`, `/design/adm` | the group desks |
| Incidents | five incident writes exist; incidents are cards of type incident; `cards.list` requires a `board_id`, so there is no tenant incident list; runbooks are published procedures with no runbook marker; on-call and security reads are absent | partial | `ops.incident`, `ops.triage`, `ops.mitigate`, `ops.postmortem`, `ops.resolve` | `/operations` names the absence in its module doc | the Incidents desk needs a queue |
| Requests, monitoring, standards and architecture | project and card intake, approvals, metrics, standards and architecture artefacts exist | present | `approvals.list`, `metrics.flow`, `architecture.artifacts_list` | `/approvals`, `/operations`, `/evals` | the Requests, Monitoring, Standards and Architecture desks |
| Kanban project organisations | cards, boards, projects and the coach writes exist; the team queue is T20 U4 | partial | `cards.list`, `coach.interrupt`, `positions.chart` | the board and cockpit | the project desks and the flow-inspection desk |

### Operations 1

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Processing groups and the agent roster | positions, capability agents and the worker queue exist; no live working set | partial | `positions.list`, `capability_agents.list`, `workers.list` | `/agents`, `/settings/admin` | the processing desks and figures |
| Work packages and multi-agent teams | card specs, the WBS package and positions at work-package scope exist; `cards.assign` binds one job binding and one live root run; the team queue is T20 U4, unbuilt | partial | `cards.spec_get`, `cards.spec_put`, `cards.assign` | the board and cockpit | the package desks |
| Lobby and service | the entrance and the read contract exist | present | — | `/` and the destination reads | the lobby |

### Basement −1

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Application intelligence | the run, worker, metric and schedule reads exist; the build sha is only in the design snapshot; no lease, live-run or deployed-revision read | partial | `runs.list`, `runs.get`, `workers.list`, `metrics.flow`, `schedules.list`, `events.list` | `/settings/admin` workers tab | the run inspector, application services and dispatch queue |
| Kata workbench (application) | kata actions exist; the target surfaces do not include the application | partial | `kata.list`, `kata.open`, `kata.measure` | `/improve` | the application workbench |

### Basement −2

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Cluster intelligence | pods, deployments, events, logs, Flux status and CI status exist with four gated writes | present | `ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`, `ops.ci_status` | `/operations` cluster tabs | the pod inspector and the cluster room |
| Kata workbench (cluster) | kata actions exist; the target surfaces do not include the cluster | partial | `kata.list`, `kata.open`, `kata.measure` | `/improve` | the cluster workbench |

### Basement −3

| Capability | Backend today | Verdict | Registry citations | Primary UI (Leptos) | Game surface |
|---|---|---|---|---|---|
| Hardware and OS | host status, host logs and host restart exist; no CPU, memory, disk or OS metrics | partial | `ops.host_status`, `ops.host_logs`, `ops.host_restart_unit` | `/operations` host tab | the physical host, OS and storage |
| Kata workbench (hardware) | kata actions exist; the target surfaces do not include the host or OS | partial | `kata.list`, `kata.open`, `kata.measure` | `/improve` | the hardware workbench |

## 5. The owner's five core mechanics (2026-12-02)

| Capability | Backend today | Verdict | Registry citations | Both client surfaces | Unit |
|---|---|---|---|---|---|
| Agent collaboration, meetings and agent-to-agent tasking | 14 `meetings.*` actions are present (the meeting is a card with attendance, agenda and typed positions; participants are `job_binding` or `app_user`); `messages.send` exists; the structured `collaboration.request`, `messages.open_thread` and `queues.*` layer is specified but unbuilt (T20 U4, #1169, migration 0122 reserved); SPEC_V2 §6.6 and §6.8 define the protocol and the bound on agent-to-agent loops | partial | `meetings.schedule`, `meetings.open`, `meetings.invite`, `meetings.position`, `meetings.close_item`, `meetings.list`, `messages.send` | `/meetings` and `/copilot`; the game's meeting rooms and HR/PM desks | U14 |
| Portfolio hierarchy and solo projects | `portfolio.in_flight` is a computed read and no portfolio row exists (`crates/actions/src/spine/mod.rs:2570`); `programme` has no portfolio column; `project.programme_id` is nullable; D49's computed portfolio is superseded by the owner's 2026-12-02 direction; the decision is `portfolio_id` on programme and project, with a solo project carrying `portfolio_id` and a null `programme_id` | partial | `portfolio.in_flight` | `/portfolio` is a roll-up; the game's portfolio offices | U8 |
| Full-stack operations monitoring and kata control | the ops reads and host reads exist; there is no CPU, memory, disk or OS metric and no health read for its deployed dependencies (Postgres, MinIO, Keycloak, registry, inference and external endpoints); kata target surfaces are procedure, prompt, knowledge, tool, job_config and code only (`crates/domain/src/kata.rs:24-31`) while the ops writes exist; the decision is two-tier access (platform operators see the full estate, tenant operations seats see a redacted health summary plus their own app and runs) | partial | `ops.pods`, `ops.host_status`, `ops.host_restart_unit`, `ops.restart`, `ops.scale`, `ops.rollback`, `ops.flag_flip`, `kata.open`, `kata.measure` | `/operations` and `/improve`; the game's Basements −1, −2 and −3 | U3 and U11 |
| Presence and live run interaction | absent from the registry (0 of 658): no presence store, read or topic, no nudge/steer action and no executor hook; stop is `runs.cancel`; agent-to-agent messaging is the unbuilt T20 U4 layer; the decision is a `runs.nudge` action that lets the executor pause at the next step/tool boundary, inject the steering message and resume | absent | `runs.cancel` | the HUD in both UIs; the game's players, figures and long-running runs | U2 |
| Andon scope model | `andon.engage` and `andon.release` exist with `andon_state` (a tenant singleton), the tenant events and the enforcement at the named entry points; there is no state/history read and the events fire only on transition; the decision adds `scope_kind` and `scope_id` now, tenant-configurable, with the tenant-global cord as today's only enabled scope and local scopes later | partial | `andon.engage`, `andon.release` | `/operations` andon tab; the game's cord on every floor | U15 |

## 6. The primary UI (Leptos) surfaces

This table is the primary client's half of the inventory: the backend exists in several rows, but the
route or screen does not, so the feature is not usable in `apps/web` yet.

| Capability | Backend today | Primary UI today | Required surface and unit |
|---|---|---|---|
| Org chart, positions, RACI and authority | `positions.chart`, `raci.matrix` and `authority.list` exist | `/organisation` lists departments and jobs; no chart and no RACI | the chart, RACI and authority screens; U12 (T20 U5) |
| Documents and artefacts | `documents.list`, `documents.get` and `architecture.artifacts_list` exist | no `/documents` route; the artefact tab lives inside ADM | a documents and artefact browser; U13 |
| Strategy artefacts | absent | absent | U1 |
| Presence and live interaction | absent | none | the HUD and the nudge control; U2 |
| Incidents queue | five incident writes exist; no tenant list | `/operations` names the gap | a tenant incident queue, runbooks and on-call; U9 |
| Coach queue and lessons | coach writes exist; no queue read | `/improve` | the coach queue and lesson reads; U10 |
| Basements and operations | the ops reads and host reads exist; metrics and dependency health absent | `/operations` cluster and host tabs | host metrics, dependency health and the whole-stack read; U3 |
| Andon inspect | engage and release exist; no state read | `/operations` andon tab | the state/history read; U15 |
| Hire and seat re-binding | `positions.update.holder_user_id` exists; no executor binding | no hire screen | the hire flow and agent re-binding; U4 |
| Portfolio hierarchy | `portfolio.in_flight` only | `/portfolio` is a roll-up | first-class portfolios; U8 |
| Agent collaboration | meetings exist; collaboration, threads and queues unbuilt | `/meetings`, `/copilot` | the collaboration layer; U14 |
| Company organisation template | the seed carries five software departments | the catalogue is manual | the nine-department and fixed-role template; U16 |

## 7. The proposed units

| Unit | Surface | Owner | Order |
|---|---|---|---|
| U1 | Strategy artefacts (BMC, OM, GTM): the document or artefact family, reads and writes, both UIs | the owner's separate strategy plans; the rooms stay gated until they land | 1 |
| U2 | Presence and live run interaction: design first, then the presence store, read and stream, who-is-working, stop, the pause-inject-resume `runs.nudge` and agent-to-agent messaging; both UIs | API, the walk P7 B5 and the executor | 2 |
| U3 | Full-stack operations monitoring: host and OS metrics, deployed-dependency health and the whole-stack read; two-tier access | operations (T7) | 3 |
| U4 | Hire and seat re-binding: the human holder update exists; add the agent executor re-binding, the HR research-to-define-to-hire flow and both UIs | T20 | 4 |
| U5 | Application runtime: lease, live-run and deployed-revision detail plus a build-identity read; `workers.list` already covers queue counts | operations | 5 |
| U6 | Building and figure derivation: no backend; the census and `positions.chart` | the walk P7 B1–B2 | 6 |
| U7 | The andon subscription: no backend; the events exist | the walk P7 B3 | 7 |
| U8 | Portfolio hierarchy: the portfolio table, `portfolio_id` on programme and project, solo projects, the actions, read models and both UIs; supersedes D49 | programme office and programme-architect | 8 |
| U9 | Incident, runbook and on-call reads: the tenant incident queue, the runbook marker and the on-call read | operations (T7) | 9 |
| U10 | Coach queue, lesson reads and the kata topic | kata and improve | 10 |
| U11 | Kata full-stack control: application, cluster and host target surfaces and instruments over the existing ops writes | kata and operations | 11 |
| U12 | The primary-UI org chart, positions, RACI and authority screens and the walk rooms | T20 U5 | 12 |
| U13 | The primary-UI documents and artefact browser; the backend exists | web UI and documents | 13 |
| U14 | Agent collaboration and tasking: the T20 U4 collaboration requests, message threads, seat addresses and three queues, plus multi-agent task assignment on work packages; meetings are already present | T20 (#1169) | 14 |
| U15 | Andon scope model and state read: `scope_kind` and `scope_id` now, tenant-configurable; tenant-global today and local scopes later | control plane | 15 |
| U16 | Company organisation template: the nine staff departments, C-level, staff, change, Kanban and Kata seats and the fixed role set as seed data | programme office and HR configuration | 16 |

No follow-on issues are created here; the inventory proposes and a review step schedules. U2, U8 and
U15 are design-first units. The review is `12-unit-rework-and-schedule.md` (2026-12-02, #1251): it
maps every unit above to its existing work and schedules them in tranches T1–T5.

## 8. What needs no new backend

- **The andon subscription** — the two writes and the two events exist; the client subscribes (P7
  B3). The *state* read still needs U15.
- **Role assumption** — view-only by design (SPEC §3); the HUD composes `departments.list`,
  `job_catalogue.list`, `positions.list` and `roles.policy_get`, and assumption emits no call. It
  depends on the template in U16.
- **The building graph** — the frozen census is the client's source; no floor, room or link read is
  needed, and the mock already embeds the census.
- **Meetings** — `meetings.schedule`, `open`, `invite`, `position`, `close_item` and `list` are the
  live multi-party decision mechanic; the game rooms and the Leptos `/meetings` screen read it.
- **The record sheets** — the game's work surface is the existing read contract; no second backend,
  decision store or read model is proposed anywhere in this inventory.

## 9. Decisions taken (owner, 2026-12-02)

- **Portfolio membership**: `portfolio_id` columns on `programme` and `project`; a solo project has
  a `portfolio_id` and a null `programme_id`; existing rows backfill to a default portfolio.
- **Nudge protocol**: a `runs.nudge` action; the executor pauses at the next step or tool boundary,
  injects the steering message into the agent context and resumes.
- **Andon scope**: `scope_kind` and `scope_id` on `andon_state` now, tenant-configurable; the
  tenant-global cord is the only enabled scope today and local scopes arrive later through tenant
  configuration.
- **Operations access**: two-tier — platform operators see the full estate; tenant operations seats
  see a redacted health summary plus their own app and runs.

## 10. Links

- Vision and rationale: `docs/plans/inception/GEMBA-WALK/10-change-request-002-nine-floor-building.md`
- Experience model and building map: `docs/design/GEMBA-WALK-SPEC.md` §2–§4.2
- World model: `docs/design/GEMBA-WALK-ECS.md` §3–§7
- Plan and stages: `docs/plans/GEMBA-WALK.md` §7 (P7), §9 (the building matrix)
- Collaboration and meetings: `docs/SPEC_V2.md` §6.6, §6.8; `docs/plans/T20-org-charts-and-chain-of-command.md` U4 (#1169)
- Portfolio definition: `docs/SPEC_V2.md` §5.1 (D49, superseded 2026-12-02)
- Registry and action contract: `docs/design/data/actions.json`, `docs/SPEC_V2.md` §10.4
- The primary UI routes: `apps/web/src/app.rs`; the operations screen: `apps/web/src/screens/operations.rs`
- The organisation template seed: `seed/organisation.json`
- The ops family: `crates/actions/src/ops/mod.rs` · the andon: `crates/actions/src/control/andon.rs` ·
  the position family: `crates/actions/src/positions.rs` · the kata surfaces: `crates/domain/src/kata.rs`
