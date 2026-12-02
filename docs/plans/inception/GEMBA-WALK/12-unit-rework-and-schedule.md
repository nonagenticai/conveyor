# The U1–U16 rework review and schedule

Status: Complete · Date: 2026-12-02 · Baseline: `main@f072d0ecf` plus D78 and the inventory at
`issue/1246@85ea5aa00` (PR #1248) · Owner direction: 2026-12-02 · Unit: #1251 · Record:
`docs/plans/GEMBA-WALK.md` §9 · Inventory: `11-backend-feature-inventory.md` §7

The inventory proposes U1–U16 and says a review step schedules them. This is that review. It maps
each unit to the work already delivered or in flight, names the rework D78 forces on built code,
and orders the units in tranches. It builds nothing: every unit below keeps its own issue and PR.

## 1. Method and baseline

- **Sources.** The inventory's U1–U16 (`11-backend-feature-inventory.md` §7), D78 (`docs/SPEC_V2.md`),
  the T20 plan's U1–U7, the registry (`docs/design/data/actions.json`, 658 names), the migrations
  (tail `0121`), the seeds, and GitHub (issues and PRs in every state; branch heads from
  `git ls-remote`).
- **States.** `delivered` — the actions and screens exist and the owning issue closed; `in-flight` —
  a claimed issue or a pushed branch carries the work; `partial` — a surface exists but the unit's
  requirement is not met; `absent` — nothing exists.
- **Baseline.** Code `main@f072d0ecf7becccaef02c258a2a5c3fffdba08bf`; the D78 and inventory content
  at `issue/1246@85ea5aa005889a9e8cec4fc0859383074073d3e3` (PR #1248, which lands before this
  unit). Measured 2026-12-02.

## 2. The review

| Unit | Required surface | Existing work | Verdict | Rework | Remaining |
|---|---|---|---|---|---|
| U1 | A document or artefact family for the Business Model Canvas, Operating Model and Go-To-Market; reads, writes and both clients | No registry action: a strategy/BMC/market/canvas match is 0 of 658; the 79-category output standard has no BMC, OM or GTM category and refuses unknown categories; no slice plan or issue owns it (the owner's strategy plans are separate) | absent | None built; the output standard must gain the three categories, or a new artefact kind, before a room can render them | The whole unit; the three Strategic 2 rooms stay gated until the owner's strategy plans land |
| U2 | A presence store, read and stream; who-is-working; stop; the pause-inject-resume `runs.nudge`; agent-to-agent messaging; the HUD in both clients | No presence action (0 of 658); `runs.*` (create/start/finish/cancel/get/list) makes `runs.cancel` the stop; no nudge action and no executor step-boundary hook; agent-to-agent messaging is the unbuilt #1169 collaboration layer; the walk's P7 B5 is gated | absent | None built; the nudge needs an executor change at the step or tool boundary and presence needs a store, a read and a topic | Design first, then the store/read/stream, `runs.nudge`, the executor hook, agent-to-agent messaging and both HUDs |
| U3 | Host and OS metrics (CPU, memory, disk), deployed-dependency health (Postgres, MinIO, Keycloak, registry, inference and external endpoints), a whole-stack read and two-tier access | The ops reads (`ops.pods`, `ops.deployments`, `ops.events`, `ops.logs`, `ops.flux_status`, `ops.ci_status`) and the host reads (`ops.host_status`, `ops.host_logs`, `ops.host_restart_unit`) exist with four gated writes; T7 (#170–#172, #434) built the cluster and host tabs | partial | None of the reads conflicts; no CPU, memory, disk or OS metric read exists and no dependency-health read exists | The metric family, the dependency-health read, the whole-stack read, the two-tier access and both clients |
| U4 | A human holder update (exists), agent executor re-binding, the HR research-to-define-to-hire flow and both clients | `positions.update` carries `holder_user_id` (`crates/actions/src/positions.rs:153`) but `PositionUpdateIn` has no `binding_id`, so the executor binding is create-only; `job_catalogue.create/update/retire`, `job_releases.publish`, `job_bindings.create/retire` and `positions.create` exist; T20 U1–U3 are closed (#1130/#1136/#1141); no hire screen | partial | `positions.update` must accept the agent executor binding; the hire flow composes the existing catalogue and position actions | The re-binding field, the research/define/hire flow and both clients |
| U5 | Lease, live-run and deployed-revision detail plus a build-identity read | `runs.*`, `workers.list` (queue counts and hosts), `jobs.list`, `audit.list`, `licences.get`, `tenants.get`, `billing.summary`, `schedules.*`, `events.list` and `metrics.*` exist; `/health` and `/metrics`; the build sha is only in the design snapshot; `/settings/admin` reads `workers.list` | partial | None conflicts; the lease, live-run and deployed-revision read and the build-identity action are absent | The new read and action, the Basement −1 room and the admin screen |
| U6 | No backend; the frozen census and `positions.chart`; the walk P7 B1–B2 | The walk client, `apps/walk/src/world/*` (canvas-2D and the `crates/walk-world` ECS), the 56-route registry and the P6 gate exist; the nine-floor building graph, stairs, lifts and per-floor load/unload are not built; no P7 issue exists | partial | The world is a single-floor canvas; the nine-floor graph (floors, rooms, stairs, lifts and the Kata tower) is new | P7 B1 (the nine-floor world) and B2 (roles and figures); the renderer target is ADR 0026's |
| U7 | No backend; the walk subscribes to the andon events and shows the cord on every floor | `andon.engage` and `andon.release` and the tenant-topic `andon.engaged`/`andon.released` events exist; `apps/walk/src` has no andon subscription or cord; the state read is U15 | partial | None; P7 B3 is new client work | The subscription and the cord; hydration waits on U15 |
| U8 | A portfolio row, `portfolio_id` on programme and project, solo projects, actions, read models and both clients; supersedes D49 | `portfolio.in_flight` is a computed read with no portfolio row (`crates/actions/src/spine/mod.rs:2570`); `programme` has no portfolio column; `project.programme_id` is nullable; the position `scope_kind` enum has no portfolio (`migrations/0119_organisation_position.sql:40`); `/portfolio` is a roll-up; D78 decides the model and lands with #1248 | partial | The in-flight read becomes a read over first-class portfolios; add the portfolio table, the `portfolio_id` columns and the portfolio position scope; the programme and project reads follow | Design first, then the migration, the actions, the read models and both clients |
| U9 | A tenant incident queue, a runbook marker and an on-call read | The five `ops.incident*` writes exist; incidents are cards; `cards.list` requires a `board_id`, so there is no tenant list; runbooks are published procedures with no marker; on-call and security reads are 0 of 658; `/operations` names the gap (`apps/web/src/screens/operations.rs:8-10`) | partial | None conflicts; the three reads are absent | The tenant incident list, the runbook marker, the on-call read and both clients |
| U10 | A coach queue read, lesson reads and the kata SSE topic | Four `coach.*` writes, three `lessons.*` (promote/propose/review) and fourteen `kata.*` actions exist; no coach get or list, no lesson list or get and no kata topic; `/improve` renders the writes it has | partial | None conflicts; the reads and the topic are absent | The coach queue, the lesson reads, the topic and both clients |
| U11 | Kata application, cluster and host target surfaces and instruments over the ops writes | Fourteen `kata.*` actions exist; `Surface` is procedure, prompt, knowledge, tool, job_config and code (`crates/domain/src/kata.rs:24-31`); the ops writes (`ops.restart`, `ops.scale`, `ops.rollback`, `ops.flag_flip`, `ops.host_restart_unit`) exist but are not kata-addressable; no infrastructure instrument | partial | Extend `Surface` and the kata target and instrument model; wire the existing ops writes | The three target surfaces, the instruments, the adoption gate and both clients |
| U12 | The chart, RACI and authority screens and the walk rooms (T20 U5) | #1182 is blocked by #1169 (collaboration) and #1194 (one human, every seat); #1194 is blocked by #1169 and #1175, whose PR #1176 merged; `positions.chart`, `raci.matrix` and `authority.list` exist; T20 U1–U3 are closed (#1130/#1136/#1141); `/organisation` is a list with no chart or RACI screen | in-flight | None; #1182's plan is written; #1194's #1175 blocker is stale, but #1169 is real | #1194 and #1182 after #1169; then #1183 closes T20 |
| U13 | A documents and artefact browser (the backend exists) | `documents.*` (16 actions), `artifacts.list` and `architecture.artifacts_*` exist; `apps/web/src/app.rs` has no `/documents` route; the artefact tab lives inside ADM | partial | None | The route and screen, the walk destination and its spec |
| U14 | Collaboration requests, message threads, seat addressing and the three queues, plus multi-agent task assignment on work packages; meetings are present | #1169 is claimed; branch `issue/1169-collaboration-layer` is ahead 6 / behind 6 with no PR; it adds migration `0122` and ten actions (668) in five parts; `meetings.*` (14) and `messages.send` are live; `cards.assign` binds one `job_binding` and one live root run | in-flight | #1169 must be rebased on main and its registry and census mirrors re-run; its five parts cover the collaboration layer but not the multi-agent assignment on work packages, which is this unit's remainder | Finish #1169 (P1–P5); then the multi-agent assignment on work packages and the agent-to-agent loop bound; both clients |
| U15 | `scope_kind` and `scope_id` on the andon state, tenant-configurable, and a state/history read so a fresh client hydrates | `andon_state` is a tenant singleton (`migrations/0002_domain.sql:362`); `andon.engage` and `andon.release` and the tenant-topic events exist; enforcement covers `runs.create`, `workflow_runs.start`, `process_runs.start`, `cards.assign` and worker claims; no state or history read; `/operations` has the andon tab | partial | The singleton becomes a scoped model; the actions and events carry the scope; the enforcement applies per scope | Design first, then the migration, the actions, the state/history read and both clients |
| U16 | The nine staff departments, the C-level, staff, change, Kanban and Kata seats and the fixed role set as seed data | `seed/organisation.json` carries five software departments (delivery, verification, operations, project office, improvement) and engineering jobs; `departments.create`, `job_catalogue.create` and `positions.create` can create the model; the chart is #1182 | partial | The seed's five departments are not the vision's nine; the fixed role set and the template/import are absent | The template data, the import and both clients |

## 3. The rework register

Every row below is built code or data that the owner's 2026-12-02 direction changes. A unit that
touches the row must carry the rework; none is done here.

| # | Built surface | Conflict | Rework | Unit |
|---|---|---|---|---|
| R1 | `portfolio.in_flight` (`crates/actions/src/spine/mod.rs:2570`) | It computes the in-flight set from every project and programme; D78 makes the portfolio a first-class row and the in-flight set a read over its members | Add the `portfolio` table and `portfolio_id`; rewrite the read; backfill a default portfolio | U8 |
| R2 | `andon_state` (`migrations/0002_domain.sql:362`) | Its primary key is `tenant_id`: one cord per tenant, with no scope and no history | Add `scope_kind` and `scope_id`, the tenant-configurable scope set, the state/history read and the events' scope | U15 |
| R3 | Position `scope_kind` (`migrations/0119_organisation_position.sql:40`, `docs/plans/T20-org-charts-and-chain-of-command.md:73`) | The enum is tenant, department, programme, project, work_package and capability; a portfolio is not a seat scope | Add the portfolio scope and its columns and constraints | U8, U12 |
| R4 | Kata `Surface` (`crates/domain/src/kata.rs:24-31`) | Six surfaces: procedure, prompt, knowledge, tool, job_config and code; D78 extends them to the application, cluster and host | Extend the enum, the target model, the instruments and the adoption gate | U11 |
| R5 | `seed/organisation.json` | Five software departments and engineering jobs; the vision is nine staff departments and a fixed role set | Author the nine-department template and the fixed roles; import it | U16 |
| R6 | Branch `issue/1169-collaboration-layer` | Ahead 6 / behind 6, no PR; ten actions (668) and migration `0122` reserved; the branch predates D78 and #1248 | Rebase on main, re-run the registry invariants and the census freeze, finish P1–P5 | U14 |
| R7 | T20 blockers #1182 and #1194 | #1194 names #1169 and #1175; #1175's PR #1176 merged, so only #1169 remains; #1182 names #1169 and #1194 | Re-measure the blocks after #1169; #1194 is claimable, then #1182; #1183 closes T20 | U12 |

## 4. The schedule

| Tranche | Units | Design-first | Gate | Unblocks |
|---|---|---|---|---|
| T1 | U14, U8, U15, U2 | yes — U8, U15, U2 | The unit's PR is green with its spec; a registry-changing unit re-freezes the census in its own PR | The portfolio model behind the portfolio offices; the andon state for U7; the presence HUD; #1194 and #1182 (U12) after U14 |
| T2 | U3, U9, U10, U5 | no | The read exists and both clients render it; the refusal path is shown verbatim | The operations and basement rooms (U11) and the incident desk |
| T3 | U12, U13, U4, U11, U16 | no | The screens and destinations are green; the chart feeds U16's seats | The org chart and RACI; the documents browser; the hire flow; the kata full stack; the organisation template |
| T4 | U6, U7 | no | The walk P7 B1–B3 lands behind its own spec; U7 waits on U15's state read | The nine-floor world and the cord on every floor |
| T5 | U1 | yes — the owner's strategy plans | The owner's strategy plans land the artefact family | The three Strategic 2 rooms |

The order is the evidence's: T1 finishes the one in-flight unit and takes the three model decisions
that everything else reads (portfolio, andon scope, presence); T2 adds the independent operations
reads; T3 extends the clients and the model; T4 is the walk's own building; U1 waits for surface
that does not exist in the repository.

## 5. The issue map

| Unit | Issue | State |
|---|---|---|
| U1 | — (the owner's separate strategy plans) | external |
| U2 | #1259 | created by this unit |
| U3 | to create at T2 | — |
| U4 | to create at T3 | — |
| U5 | to create at T2 | — |
| U6 | to create at T4 | — |
| U7 | to create at T4 | — |
| U8 | #1257 | created by this unit |
| U9 | to create at T2 | — |
| U10 | to create at T2 | — |
| U11 | to create at T3 | — |
| U12 | #1182 (blocked by #1169 and #1194) | existing |
| U13 | to create at T3 | — |
| U14 | #1169 | existing, claimed |
| U15 | #1258 | created by this unit |
| U16 | to create at T3 | — |

The three new T1 issues are created by #1251 and cite this document. U12's #1182 and U14's #1169
already exist; the review does not duplicate or adopt them.

## 6. Links

- The inventory: `11-backend-feature-inventory.md` §7 (U1–U16), §9 (the owner's decisions).
- The decision: `docs/SPEC_V2.md` D78 (the owner's 2026-12-02 mechanics; D49 superseded in part).
- The plan: `docs/plans/GEMBA-WALK.md` §9 (the building matrix) and §7 P7.
- The in-flight chain: `docs/plans/T20-org-charts-and-chain-of-command.md` §8 U4–U7.
- The registry: `docs/design/data/actions.json`; the migrations tail `0121`.
- The walk: `docs/design/GEMBA-WALK-SPEC.md` §4.1; `docs/design/GEMBA-WALK-ECS.md`.
