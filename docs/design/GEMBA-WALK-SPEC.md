# The Gemba Walk — client and architecture specification

Status: Proposed · Date: 2026-11-26 · Amended: 2026-12-01 · Owner direction: 2026-11-26; amended
2026-12-01 (two permanent clients; the nine-floor building) · ADR: 0021, superseded in part by 0025
and 0026
Normative siblings: SPEC_V2 §10.5, §10.5.11, §15.1 D64/D66/D67 · Plan: `docs/plans/GEMBA-WALK.md`

This document specifies the conveyor's second client — a game-style, spatial interface — which the
owner fixed on 2026-12-01 as a permanent UI beside the Leptos app, for a different audience and with
the same core feature set (ADR 0025). It is written so a future session can build it without reading
the local single-file mock, and so a reviewer can tell a real state from a designed one. It is a
specification, not an implementation claim: every destination starts `absent` and is credited only
by a route, a spec and the parity instrument.

## 1. Status and relationship to `apps/web`

- **Two permanent clients, one contract.** `apps/web` is the Leptos operator UI; the walk is the
  game UI. They serve different audiences with the same core feature set, the same server contract
  and the same read models (ADR 0025, owner direction 2026-12-01). There is no primacy decision and
  no retirement: neither client replaces the other.
- The walk is a **separate client** served at `https://game.nonagentic.ai/`, at the root, from the
  same image and service (ADR 0024). `/walk/` survives only as the no-host development/CI shape. It
  adds no port, no table, no action and no event.
- A V2 destination is measured, for D65, from `apps/web`'s route table and its Playwright spec; the
  walk is measured by its own instrument (§11). The completeness gate (§13) proves the walk reaches
  every destination and action — it does not make the walk primary.
- The design pack at `/design/` keeps its role as the public programme site and reviewed reference.
  The walk is not a pack page and never ships inside `/design/`.

## 2. Experience model

**The game UI is Bevy-only; the Leptos app is the normal web UI.** The Bevy application renders the
building, the figures and the state, and it also renders the work: the record sheets, lists,
tables, schema forms, confirmations, refusals, the HUD, the palette and the floor directory (ADR
0027). The Leptos operator app (`apps/web`) is the normal web UI and the accessible product path.
There is no DOM game client or fallback; the JS walk client is the porting source and is retired at
parity. No capability exists only in the world.

- **The building** — the world is a nine-level building; the strategic → operational levels of the
  conveyor map top-down (§4.1). Strategic 2 holds the C-level and the strategy artefacts (Business
  Model Canvas, Operating Model, Go-To-Market); Strategic 1 the senior operations leadership and
  enterprise architecture; Tactical 2 the senior staff management and the central change machinery
  (the PMOs and the Kata Office); Tactical 1 the staff groups, programme management and Kata
  Management; Operations 2 the IT operations groups and the Kanban project organisations;
  Operations 1 the working groups and the work packages; Basements −1/−2/−3 the conveyor
  application, cluster and hardware intelligence. Every level below the top is split into an
  **Operations side** and a **Change Management side**; the Kata tower runs from the Tactical 2 Kata
  Office down to the basements, where Kata projects act.
- **Entrance** — `/` on the game host is the arrival surface and the lobby on Operations 1: the
  floor directory, the assumed role, the queues that need a decision, and a fast path to every
  floor. It is usable with no pointer and no walk. (The no-host development shape serves the same
  tree at `/walk/`.)
- **Wings become floors and rooms.** The seven navigation groups of SPEC_V2 §10.5.1 keep their
  routes; each destination has one home room on a floor (§4.1). A room is a destination; a desk
  inside a room is a tab or a sub-screen; a sheet is a record or a task. The nine-floor mock at
  `docs/design/game.html` is the visual reference, never the client.
- **Vertical circulation** — stairs connect adjacent levels and are walked; lifts stop at all nine
  levels and are ridden (a tick-based transit, never a wall-clock teleport). The Kata tower has its
  own lift. First/third person is the only camera; there is no building or floor overview mode. The
  accessible map is the DOM floor directory (§8), never a camera.
- **Andon** — a red cord hangs on the Change Management side of every floor. Any agent or player can
  pull it (`andon.engage`); the cord stops the change machinery tenant-wide (`runs.create` refuses,
  and the worker claims nothing except the exemptions). A Kanban Coach inspects the interruption and
  a Kata addresses a systemic cause; only a person may release it (`andon.release`, §5).
- **Players and roles** — the walk is multi-player: several principals of the tenant work the same
  building and the same server truth. A player assumes any role configured in the tenant; the role
  changes the avatar, the default floor and the HUD emphasis, never a permission (§3).
- **HUD** — the principal, the active tenant, connection/stream state, the approval and meeting
  queues, the command palette, the floor directory, the camera control and help. The HUD is always
  reachable by keyboard; it is the shortest path to any deep link.
- **Movement** — pointer-drag or arrow keys to look, `WASD`/arrows to move, first/third person
  toggle with a labelled button and `V`, wheel zoom, stairs walked and lifts ridden, and a boom that
  shortens near walls rather than clipping. The camera is a preference, never a requirement.
- **Fast travel** — the floor directory and the palette move focus to any floor, room or record. A
  user can complete an entire task through links, the palette and sheets without ever moving the
  avatar.

## 3. Roles and authority

- The principal and memberships come from `GET /api/me`; the active tenant is sent as
  `X-Active-Tenant` on every call.
- **A player assumes a role; a role is a view preset, not a privilege.** The catalogue is the
  tenant's own configuration of departments and roles (`departments.list`, `positions.*`,
  `roles.policy_get` where the manifest exposes them). The fixed core roles are the strategic
  (C-level), staff (Finance, HR, Marketing, IT Operations, Sales, Procurement, R&D Management,
  Product Management, Legal), change-management (portfolio, programme, project), Kanban Coach and
  Kata roles; every other role is researched, defined and hired through the staff roles (HR) with
  the owning slice's actions. Assuming a role selects the avatar's title, default floor and
  emphasis. It never changes a permission: the server's manifest, scopes and refusal are the only
  authority. A control whose action is absent from the manifest is not rendered.
- The mock's Customer seat is **not** carried over. Customer care is out of conveyor's scope (D48);
  the external stakeholder reads the public pack at `/design/`, not a role in the walk.
- The walk never infers a position, signs for a user, or pre-selects an approval. It presents the
  server's gate and the signed-in principal's own choice, exactly as §10.5.4 requires.

## 4. Information architecture and routing

**Route parity by construction.** Every `apps/web` path is the walk's path on the game host:
`/portfolio` → `/portfolio`, `/board/:board_id` → `/board/:board_id`, `/design/adm` →
`/design/adm`. `/` is the entrance (the app's `/`). The parity instrument is therefore a set
equality. `conveyor.nonagentic.ai/walk/*` returns a 308 to the game host with the `/walk` prefix
stripped; the `/walk/` sub-site remains only as the no-host dev/CI shape (ADR 0024).

### 4.1 The building map

Nine levels, top-down. Every census route has exactly one **home room**; a record sheet may open
from another floor (a run detail opened from a work package), but the room below is where it lives.
A room whose slice is not built renders the not-yet-live gate naming the missing slice.

| Level | Operations side | Change Management side |
|---|---|---|
| Strategic 2 | C-level; Business Model Canvas, Operating Model and Go-To-Market rooms — no route yet (the strategy slices are pending; honest gate) | — |
| Strategic 1 | Enterprise architecture and knowledge: `/architecture`, `/design/adm`, `/design/requirements`, `/design/requirements/:id`, `/design/models`, `/design/models/:model_id`, `/copilot`, `/knowledge`, `/knowledge/sources`, `/knowledge/memory` | — |
| Tactical 2 | Senior staff management: `/organisation`, `/jobs`, `/project-types`, `/agents`, `/tools` | Central change management office and PMOs: `/portfolio`, `/portfolio/:programme_id`; Kata Office: `/improve`, `/evals`, `/evals/:eval_id`, `/evals/:eval_id/:tab`, `/evals/improvement`, `/evals/benchmarks`, `/evals/benchmarks/run/:run_id` |
| Tactical 1 (Staff) | Staff groups: `/settings/members`, `/settings/roles` | Programme management and PGMO: `/programme`, `/plan`, `/validation`, `/execution`, `/decisions`, `/runs`, `/meetings`, `/meetings/:id`; procedures and authoring: `/procedures`, `/build/processes`, `/build/processes/:process_id`, `/build/process-map`, `/build/process-map/:map_id`, `/authoring`; Kata Management: `/measure`, `/measure/usage`, `/measure/prompt-audit`, `/metering` |
| Operations 2 | IT operations groups (security, incidents, requests, monitoring and standards, domain and solution architecture): `/operations` | Kanban project organisations: `/boards`, `/board/:board_id` |
| Operations 1 | Lobby and service: `/`, `/search`, `/approvals`, `/feedback` | Work packages: `/card/:card_id`, `/runs/:run_id` |
| Basement −1 | Conveyor application intelligence: `/platform`, `/settings/admin`, `/settings/inference` | Kata projects may act |
| Basement −2 | Cluster intelligence — no read exists (honest gate) | Kata projects may act |
| Basement −3 | Hardware and OS intelligence — no read exists (honest gate) | Kata projects may act |

The nine levels are Strategic 2, Strategic 1, Tactical 2, Tactical 1, Operations 2, Operations 1,
Basement −1, Basement −2 and Basement −3. The Kata tower is a vertical shaft with its own lift from
the Tactical 2 Kata Office through Kata Management to the three basements; a Kata project's sheet is
opened from its tower room, and its work may act on any level.

### 4.2 The wings and their route families

| Wing | Rooms (destination routes on the game host) | Read path (families) | Write path (families) | Spec |
|---|---|---|---|---|
| Portfolio & plan | `/portfolio`, `/portfolio/:programme_id`, `/programme`, `/plan`, `/validation`, `/execution`, `/decisions`, `/runs`, `/runs/:run_id`, `/meetings`, `/meetings/:id`, `/repositories`, `/development`, `/issues` | portfolio read models, `programmes.*`, `benefits.*`, `tranches.*`, `wbs.*`, `baselines.*`, `registers.*`, `meetings.*`, `approvals.*`, `runs.*`, `metrics.programme`, `repositories.*`, `development_projects.*`, `secrets.list`, `GET /api/issues` | `programmes.*`, `benefits.*`, `tranches.*`, `wbs.*`, `baselines.take`, `registers.*`, `meetings.*`, `approvals.decide`, `runs.cancel`, `repositories.create\|link\|update\|unlink\|delete`, `development_projects.charter\|record_step\|review_gate\|merge_gate\|deploy_gate\|close\|rollback` | `portfolio`, `programme`, `plan`, `validation`, `execution`, `meetings`, `run-queue`, `run-detail`, `development-surfaces` |
| Organisation | `/organisation`, `/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`, `/jobs`, `/agents`, `/tools`, `/project-types` | `industries.list`, `departments.list`, `jobs.*`, `job_releases.*`, `job_bindings.*`, `approval_policies.*`, `decision_policies.*`, `refinements.*`, `laya_configs.*`, `ladder.list`, `positions.*`, `authority.*`, `raci.*`, `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*` | the create/update/release/retire verbs those families expose; `tools.probe\|call\|publish\|retire`, `toolkits.*`, `tool_bindings.*`, `tool_authoring.*` | `organisation`, `org-chart`, `raci`, `jobs`, `agents`, `tools`, `project-types` |
| Procedures & authoring | `/procedures`, `/build/processes`, `/build/processes/:process_id`, `/build/process-map`, `/build/process-map/:map_id`, `/authoring` | `procedures.*`, `capabilities.*`, `processes.*`, `approvals.list`, `authoring.assets` | `procedures.*`, `procedures.ingest_*`, `authoring.*` | `procedures`, `processes`, `process-map`, `authoring` |
| Govern & design | `/design/adm`, `/architecture`, `/design/requirements`, `/design/requirements/:id`, `/design/models`, `/design/models/:model_id`, `/copilot` | `architecture.*`, `repository_search`, `contracts_list`, `profile_get`, requirements/models reads, `trace_links.list`, `requirements.compare` | `artifacts_*`, `contracts_*`, `phases_advance`, `reviews_*`, `board_*` | `adm`, `trace-architecture`, `requirements`, `editor`, `copilot` |
| Knowledge & memory | `/knowledge` | the knowledge/memory reads of the owning slice; the route renders **not yet live** until they exist | the owning slice's writes | `knowledge` |
| Measure & improve | `/improve`, `/evals`, `/evals/:eval_id`, `/evals/benchmarks`, `/evals/benchmarks/run/:run_id`, `/measure/usage`, `/measure/prompt-audit`, `/metering` | coach queue, `kata.*`, lessons, evals/benchmarks reads, metering reads | `coach.*`, `kata.*`, `lessons.*` | `improve`, `evals`, `benchmarks`, `inference-usage`, `prompt-audit`, `metering` |
| Operations | `/operations` | incidents, runbooks, on-call reads | `ops.*` (gated) | `operations` |
| Utilities | `/search`, `/platform`, `/settings/members`, `/settings/roles`, `/settings/inference`, `/settings/admin`, `/approvals` | the corresponding reads | the corresponding writes | `search`, `platform`, `members`, `roles`, `inference`, `admin`, `shell` |

`/` is the entrance and lobby on Operations 1 (§4.1); its first sheet is Today, so the wing table
does not list it as a second home. The wing table is the route-family list — the home room of every
route is the §4.1 placement.

The table is the map, not a substitute for §10.5's contracts: the read/write families, states and
refusals are §10.5.2's and the owning slice's. A destination whose slice is not built renders the
same **not yet live** gate as `apps/web`, naming the missing action or slice, and keeps its route.

**Measured state (2026-12-02; updated 2026-12-22).** The inventory at
`docs/plans/inception/GEMBA-WALK/11-backend-feature-inventory.md` (#1246) reconciles these families
against the 1,199-action registry (`docs/design/data/actions.json`). Basement −2 has the
`ops.pods`, `deployments`, `events`, `logs`, `flux_status` and `ci_status` reads and the four gated
writes; Basement −3 has the host reads (`ops.host_status`, `host_logs`, `host_restart_unit`) and
lacks CPU, memory, disk and OS metrics. `/organisation/chart`, `/organisation/raci` and
`/organisation/positions/:id` are live routes in both `apps/web`
(`apps/web/src/screens/org_chart.rs`) and the walk; the T20 walk proof executed all three specs on
2026-12-21 (9/9 passed, receipt `docs/evidence/t20/walk/README.md`) and entering a seat changes the
view preset only, never a privilege. The T18 development routes `/repositories`, `/development`
and `/issues` are walk routes in the portfolio room (`apps/web/src/screens/repositories.rs`,
`development.rs`, `issues.rs`; `apps/walk/src/router/routes/development-surfaces.js`). The
Operations wing's incident and runbook reads and the Measure & improve coach/kata/lesson reads are
live app routes (`incidents.list`, `runbooks.list`, `coach.list`, `kata.list`, `lessons.list`);
the on-call roster read remains absent. The contract intent is unchanged; the inventory's remaining
proposed units stay as measured there.

**Routing rules**

- Clean URLs (the app path, e.g. `/portfolio`), HTML5 history. On the game host the server serves
  `walk/index.html` for a non-asset path (see §10); on a no-host dev origin it serves the same tree
  under `/walk/`. Without the host rule a walk deep link would fall through to the operator app.
- Query strings are preserved and are part of the deep link. A sheet that represents a record uses a
  path or query the server can be linked to; a purely visual camera state is never a URL requirement.
- Back/forward restores the room and the sheet. Closing a sheet returns focus to its opener.
- A signed-out deep link is a sign-in gate that returns to the same path.

## 5. Data and action contract

The walk is a contract-faithful client of the existing server; it invents nothing.

- **Manifest.** `GET /api/actions` returns the role-filtered manifest (`name`, `version`, `kind`,
  `spec_hash`, `scopes`, `idempotent`, `timeout_ms`). The walk caches it per session and renders a
  control only when the action is present. A manifest refresh after a 403 is allowed; a control is
  never shown on a guess.
- **Describe.** `actions.describe {name}` returns `input` and `output` JSON Schema plus `effect`
  (`read | write | destructive`), `confirm` (`none | card | card-typed`), `tenancy`, `spec_hash` and
  the scope list. This is what makes a generic action sheet possible: the form is generated from the
  schema, and the effect/confirm/tenancy drive the confirmation and approval UX.
- **Reads.** The same read contract as `apps/web`: a literal `GET` where one exists (§10.5.2), and
  otherwise the owning read action invoked with the standard envelope — `programmes.list` is one
  (`apps/web/src/screens/v2.rs:161-175`). `next_cursor` pagination. No GraphQL, no ad-hoc read
  endpoint, no published snapshot as the app's source.
- **Writes.** `POST /api/actions/{name}/invocations` with `{"input": …}` and, for a destructive
  call, `{"input": …, "approval_id": "…"}`. Headers: `Authorization: Bearer`, `X-Active-Tenant`,
  `If-Match: <version>` on an update, `Idempotency-Key` on a create. No optimistic mutation: after a
  write the screen refetches its read model.
- **Errors.** RFC 9457 `application/problem+json` mapped by status: 401 sign-in, 403 permission,
  404 absent, 409 conflict/gate, 412 precondition (refetch; never guess a new version), 422 invalid
  (field errors shown verbatim), 5xx with `request_id`. The server's refusal is shown, not replaced
  by a client rule.
- **Dual control.** A gated decision names its approval; the walk never decides on the principal's
  behalf and never auto-acquires an approval. The approval and meeting queues are read views; the
  act is the principal's.
- **Andon.** `andon.engage {reason}` (any actor, scopes `andon:write`, effect `write`, confirm
  `none`) stops the change machinery tenant-wide: `runs.create` returns `409 andon-engaged` and the
  worker claims nothing except the recorded exemptions. `andon.release` is a person's act; a
  machine caller gets `403 person_required`. The cord's state is server truth (`andon.engaged` and
  `andon.released` on the tenant topic); the world renders the mirrored state and never fabricates
  or optimistically flips it. A second pull in the same state is a `409` shown verbatim.
- **Presence.** The building is shared: every principal of the tenant works the same server truth.
  Rendering other players' avatars needs a presence stream the server does not expose today; until
  it does, the walk renders its own avatar and the mirrored agents, and the absence is an explicit
  gate, never a fabricated crowd.
- **Live updates.** SSE topics (board, card, run, approval) via `fetch` + `ReadableStream` because
  `EventSource` cannot carry the bearer. A screen without a topic polls and says so. The stream is
  cancelled on navigation.
- **Cancellation.** Every screen load is abortable; a slow response for a left screen is discarded.

## 6. Client architecture

### 6.1 Modules

```
apps/walk/
  index.html
  src/main.js                 bootstrap: config, auth, manifest, router, shell, world
  src/auth/                   config load, PKCE, dev login, token in memory, /api/me
  src/api/                    fetch client, problem mapping, manifest cache, describe cache, SSE
  src/forms/                  JSON Schema -> fields; validation; unsupported schema fallback
  src/router/registry.js      composes the per-wing route files; holds no destination rows
  src/router/routes/          one file per delivery sibling:
    core.js                     shell, entrance, Portfolio (the parent's exemplar)
    portfolio-organisation.js   S1's rows
    procedures-governance.js    S2's rows
    measure-operations-utilities.js  S3's rows
    v1.js                       S4's retained V1 rows
  src/shell/                  HUD, palette, floor directory, notifications, sheet host, toasts
  src/world/port.js           the WorldView interface and 3D scene types (JSDoc)
  src/world/canvas2d/         the retained baseline: painter's projection, depth sort, figures
  src/world/adapter3d/        the 3D renderer target: WebGL2 scene graph, camera, picking, lifts
  src/world/building/         the nine-floor building graph and the per-floor scene derivation
  src/world/ecs/              the bevy_ecs wasm loader and the FrameView bridge
  src/world/bevy/             the Bevy game's wasm loader during the porting-source transition (P8;
                              the game is `crates/walk-game`, not a DOM client)
  src/destinations/           one module per destination; read views + curated flows
  src/state/                  session store, per-screen stores, per-viewer prefs
  src/a11y/                   focus management, skip link, shortcuts, announcements
  e2e/<wing>/                 one Playwright spec per destination + shell/auth/parity
  dev-server.mjs              static + same-origin proxy to :8930
  playwright.config.ts
```

Each route file exports an array of `{walk, app, room, spec, load}` rows, where `load` is a lazy
`import()` of the destination module; `registry.js` concatenates the rows in a fixed order. The
parent creates all five files as empty arrays, so a delivery sibling adds rows to its own file and
never edits a shared one.

P8 adds the Bevy-only game client: `crates/walk-game`, a Rust/Bevy workspace member (the world, the
UI framework and the 49 destinations) compiled to wasm and loaded by the game host. `apps/walk` is the porting source and the comparison; it is retired at parity. The
Leptos app (`apps/web`) is the normal web UI and is unchanged. The game and the porting source share
the server contract and the parity matrix until retirement, and a change to a contract updates
both.

Dependency rule: `destinations` may import `api`, `forms`, `shell` and `router`; `shell` may import
`api`, `router`, `world/port`; `world/*` imports only `world/port` and pure helpers. No destination
imports another destination. A route file may lazily load only its own wing's destination
modules, never another wing's. No engine module fetches, decides or stores authority.

**Shared seams** (parent-owned; siblings consume, never edit):

| Module | Responsibility | Minimum API |
|---|---|---|
| `auth` | PKCE, dev login, token, `/api/me` | `signIn()`, `signOut()`, `token()`, `principal()` |
| `api` | same-origin fetch, headers, problems | `request(path, opts)`, `invoke(name, input, opts)` |
| `manifest` | role-filtered action set | `load()`, `has(name)`, `scopes(name)` |
| `forms` | JSON Schema → fields | `render(schema, value) -> {element, value, errors}` |
| `router` | path ↔ room/sheet, history | `navigate(path)`, `current()`, `onChange(fn)` |
| `shell/sheet-host` | sheet lifecycle, focus | `open(spec)`, `close()`, `toast(problem)` |
| `world/port` | engine-neutral scene | `mount`, `setScene`, `setCamera`, `setHighlight`, `on`, `resize`, `dispose` |
| `sse` | token-bearing stream | `subscribe(topic, fn) -> unsubscribe` |
| `state` | session + per-viewer prefs | `session`, `prefs`, `subscribe(fn)` |

The exact parameter objects are the implementation's; the names and the responsibilities are not.
`src/api` owns the header set (`Authorization`, `X-Active-Tenant`, `If-Match`, `Idempotency-Key`,
`approval_id`) and the problem mapping; a destination never constructs them.

### 6.2 The `WorldView` port

The world is replaceable. The contract (JSDoc-typed; the exact names are the implementation's):

- `mount(container, options): Promise<void>`
- `setScene(scene)` — the building's floors, rooms, doors, stairs, lift shafts, figures and state
  badges as 3D nodes, derived from read models by the shell.
- `setCamera({mode, focus, zoom})` — first/third, floor and room focus, zoom.
- `setHighlight({roomId, recordId})` — selection from a sheet or the palette.
- `on(event, handler)` — `enter-room`, `enter-floor`, `select`, `hover`, `escape`; returns an
  unsubscribe.
- `resize()`, `dispose()`.

The port's producer is the world simulation: `crates/walk-world` (ADR 0022) emits a `FrameView`
3D scene list and the adapter draws it. The real game UI's primary producer is the Rust/Bevy wasm
(ADR 0027); the JS adapters remain the fallback and comparison. The adapter never mutates the
world — it returns input, and `setScene` carries the scene the simulation derived from the records.

Constraints for every implementation: no text input, no tables, no long-form content; all scene text
is a short label duplicated in the DOM; the canvas is labelled and never traps focus; a pure-DOM
map/list view exposes the same rooms and records; no network access; no authority.

### 6.3 Renderer

The **simulation is decided**: `bevy_ecs 0.20.1` in `crates/walk-world` (ADR 0022), compiled to
`wasm32-unknown-unknown` and loaded behind the port. The first draft's problem is the renderer, not
the simulation.

The **renderer must be 3D.** The 2026-12-01 direction fixes a nine-floor, first/third-person
building; ADR 0023's canvas-2D selection was measured on a six-room flat scene and is superseded in
part by ADR 0026. A painter's projection has no depth buffer, and floors, lift shafts and occlusion
across nine levels are exactly where it fails.

- **Baseline — canvas 2D pseudo-3D** (the delivered draft). Retained as the fallback and the
  comparison vector; never deleted.
- **Target — the full Bevy UI** (ADR 0027). The real game UI is a Bevy application
  (`bevy_render`/`bevy_winit`/`bevy_asset` plus the UI framework) compiled to wasm; it hosts the
  deterministic `bevy_ecs` simulation and renders the nine-floor world **and** the work surfaces:
  record sheets, lists, tables, schema forms, confirmations, refusals, the HUD, the palette and the
  floor directory. There is no DOM game client or fallback: the Leptos app (`apps/web`) is the
  accessible product path, and the JS walk client is the porting source and the comparison, retired
  at parity. The full UI is 75–121 person-weeks (ADR 0027).
- **Fallback and comparison — WebGL2 adapter.** The same scene through a depth-tested WebGL2 layer
  behind the port; it remains the funded path if the Bevy wasm misses the budgets.
- **Porting source — the JS walk client.** The 49-destination HTML client is the porting source and
  the comparison until the Bevy game reaches parity; it is then retired, not kept as a DOM fallback
  inside the game.

ADR 0026 (amended by 0027) records the nine-floor spike and the selection process; ADR 0027 records
the owner direction, the scope and the effort (75–121 person-weeks). Until F-UI0 passes the budgets,
the canvas adapter remains the shipped renderer and the Bevy world is the target, not a claim.

The engine rule is narrowed, not removed: `bevy_render`, `bevy_winit`, `bevy_asset` and the UI
framework are admitted only in `crates/walk-game`, the sibling crate ADR 0027 defines; the native
simulation crate stays a simulation and has none of them.

### 6.4 State

- **Server state** — fetched per screen, held in memory, refetched after a write; never written to
  storage.
- **Session** — token in memory; PKCE verifier in `sessionStorage`; tenant, membership and the
  assumed role in memory.
- **Per-viewer preferences** — last floor and room, camera mode, assumed role, reduced-motion
  override and help-dismissed, under a `conveyor.walk.*` key in `localStorage`. Preferences are
  conveniences and the app renders correctly when storage is empty or throws.
- **No programme store.** The mock's `conveyor.gemba.v1` object (walls, cards, issues, decisions,
  reports) is not carried over. A client-side copy of programme state is a fixture by another name.

### 6.5 Sheets and forms

- A sheet is one of: record, list/table, form, confirmation, refusal, history. It has a title, a
  close control, focus capture and return, and a URL that can be reloaded.
- In the Bevy-only game UI the sheets, lists, tables and forms are Bevy-rendered; the schema, effect,
  confirmation, refusal and focus rules apply. The Leptos app is the normal web UI; there is no DOM
  game fallback. An unsupported schema falls back to a labelled JSON editor in the Bevy UI.
- The schema form renderer maps JSON Schema to labelled fields (string, number, boolean, enum, array,
  object, date-time), shows required fields and descriptions, validates before sending where the
  schema allows, and always lets the server be the authority. An unsupported construct falls back to
  a labelled JSON editor with parse validation, so **no action is unreachable** because of a widget.
- A write shows the effect class: a `write` confirms once; a `destructive` action shows the approval
  requirement and, when the server refuses for a missing approval, the refusal verbatim.
- A 412 refetches the record and shows both versions' `version`; it never retries with a guessed
  `If-Match`.

## 7. Design system

The walk carries the mock's validated warm palette, embedded as tokens (no external stylesheet):

| Token | Value | Use |
|---|---|---|
| `--paper` / `--paper-2` / `--paper-3` | `#f8efd9` / `#fffaee` / `#efdfc0` | sheet grounds, highlights, recesses |
| `--wood` / `--wood-2` / `--wood-3` | `#6d4726` / `#8a5a30` / `#ab7744` | game bar, rails, controls |
| `--teal` / `--teal-2` / `--teal-3` | `#2f8070` / `#1f5e53` / `#4aa38f` | navigation, active states |
| `--plumb` / `--plumb-2` | `#8fd14f` / `#c4f07c` | the active figure, moodlets |
| `--amber` / `--amber-2` | `#e9a83f` / `#f7cd72` | focus, warnings |
| `--coral` | `#d96a5a` | refusal and destructive accents |
| `--ink` / `--muted` / `--line` | `#3b2d1e` / `#7b6851` / `#dcc8a1` | text and rules |

- **Type** — Fraunces for display headings (embedded WOFF2, SIL OFL, licence text retained), and a
  rounded system stack (`ui-rounded, "SF Pro Rounded", "Trebuchet MS", system-ui`) for UI text.
- **Shape** — radii 12–22 px, layered warm shadows with inset highlights, glossy pill buttons,
  parchment sheets with ribbon headers, stitched document borders, round wooden controls, amber
  focus rings.
- **Components** — game bar, play tabs, tools bar, identity card with moodlets, committee card,
  floor directory, wall dock, sheet, role list, agenda, case file, report document, minute,
  empty/loading/error/refusal panels, wall desk panels, cards, metric tiles, grid table, world
  overlays (location, keybar, pad), the andon cord.
- **Motion** — short easing, no parallax or spin when `prefers-reduced-motion: reduce`; the plumbob
  and camera animations are decorative only.
- **Density** — the game chrome yields to the sheet: at a narrow width or 200% zoom, the sheet is
  full-screen and the world is optional.

## 8. Accessibility and responsive behaviour

- **The Leptos app is the accessible product path.** Every destination, record, form and decision is
  reachable by keyboard, screen reader and 200% zoom in `apps/web`; the game UI is Bevy-only and is
  not a screen-reader path. The game's canvas limitation is recorded (ADR 0027); its own keyboard
  path, visible focus and keyboard-reachable floor directory are required.
- The Bevy canvas is not screen-reader accessible; the game's floor directory and controls are
  keyboard-reachable, and no capability requires riding a lift or walking stairs to complete a task
  through the game's palette and sheets. The accessible equivalent is the Leptos app.
- Sheets manage focus (capture, escape, return), have labelled headings and form fields, and announce
  refusals with a live region. Tables have captions and header scopes.
- Contrast meets WCAG 2.2 AA for ink-on-paper and cream-on-wood; focus is always visible.
- 200% zoom and 390 px width: no horizontal page scroll, 16 px gutters, sheets full-screen, controls
  at least 44 px.
- Reduced motion is honoured; autoplay, audio and timed interactions are absent.

## 9. Performance and security

**Performance budgets** (provisional; ADR 0022 fixes any engine-specific number from the spike):

- First load of the shell + entrance: ≤ 250 KB gzip of JS/HTML/CSS, excluding an optional wasm
  engine; a destination module lazy-loads on first visit.
- World: 60 fps target on an M-series laptop at the nine-floor reference scene; no frame over
  50 ms after the first two; degrade labels/effects rather than drop input. The renderer's own
  budget (adapter bytes, draw calls, GPU requirement) is set by ADR 0026's spike; the simulation
  wasm budget is unchanged.
- Sheets: virtualise any table above 200 rows; one read per screen plus its stream, not per row.
- Memory: a 5-minute soak with a stream and repeated navigation stays within 1.5× the first-load
  heap; a leaked interval or subscription is a defect.
- Whichever renderer ADR 0026 selects, its release bytes and cold interactive time are measured
  under the same protocol as the baseline; a wasm engine is a lazy asset, never part of the
  sign-in path's critical budget. For the Bevy-only game (ADR 0027), F-UI0 records the wasm bytes
  (world + UI), cold load, frame p50/p95, UI frame and heap; a miss keeps the JS client (the porting
  source) rather than shipping an unbudgeted wasm. There is no DOM fallback to carry the budget.

**Security**

- Access token in memory only; PKCE verifier in `sessionStorage`; never a token in `localStorage`,
  a URL or a log. The walk follows `apps/web/src/auth.rs`'s model.
- Every server string is rendered as text; schema-generated labels and descriptions are escaped.
  No `innerHTML` of server data; no `eval`; no third-party script, font or image origins.
- The client is same-origin with the API; it sends no request to `/api` when signed out and holds no
  embedded credentials.
- The game has its own public client `conveyor-game` in the `conveyor` realm. The API accepts
  exactly the two first-party `azp` values (`conveyor-web`, `conveyor-game`) against the `conveyor`
  audience; an unknown or missing `azp` is rejected (ADR 0024).
- A refusal is displayed with its action code and the server's message; a toast never claims a
  success the server did not return.
- The walk adds no CSP weakening. If a strict policy is introduced, it must work under it (no inline
  script injection, no remote assets).

## 10. Deployment and operational contract

- **Host.** The game is served at `https://game.nonagentic.ai/`, at the root; the same image and
  service as the API. `conveyor.nonagentic.ai/walk` and `/walk/*` return a 308 to the game host with
  the prefix stripped. The `/walk/` sub-site remains only as the no-host dev/CI shape.
- **Cluster walk origin.** `CONVEYOR_WALK_HOSTS` (comma-separated, normalised hosts) names the
  cluster-reachable walk origin(s), e.g. `conveyor.conveyor.svc.cluster.local`, so a job pod can
  drive the walk without the public game host. A request on a walk host serves the baked walk SPA
  (`<root>/walk`) at the root and answers `/config.json` with the deployed `issuer`, the walk
  client id (`CONVEYOR_GAME_OIDC_CLIENT_ID`) and the `dev_auth` flag; the client derives its
  redirect URI as `<origin>/`. Empty is off (fail-closed); a host configured as both a game host
  and a walk host is refused at startup; the operator `/walk/*` 308 and the game host are
  unchanged.
- **Static tree.** `apps/walk`'s files (the entry, `src/`, `data/`, the wasm `pkg/`) are copied to
  `/out/site/walk` in the image. On the game host the static handler maps a request path into that
  tree at the root; a missing asset is a 404, never the SPA entry. The same tree is base-relative,
  so it also works under `/walk/` on a no-host dev origin.
- **Host boundary.** The server normalises the `Host` (lowercase, port stripped) and dispatches
  before any operator surface. On a game host it serves only the walk tree, `/config.json` and the
  API; a router-level middleware refuses `/mcp` and `/design` (404) before those routes run, and the
  static handler never serves the operator index. `/api`, `/health` and `/metrics` are unaffected.
- **Deep links.** On the game host a non-asset path serves `walk/index.html`; on the operator host
  `/walk` and `/walk/*` 308 to `CONVEYOR_GAME_PUBLIC_URL` (configuration, never the request `Host`)
  preserving the remainder and query. The redirect is evaluated before the directory-index branch.
  Rust tests assert the host matrix, the 404 for a missing asset, the operator surfaces' 404 on the
  game host, and the operator origin's unchanged behaviour.
- **Local development.** `apps/walk/dev-server.mjs` serves the walk at the root on port 8932 and
  proxies `/api`, `/health`, `/config.json` and `/__dev/login` to `127.0.0.1:8930` with
  `Host: game.nonagentic.ai` so the server answers with the game client id. Playwright uses
  `http://127.0.0.1:8932` as its base URL.
- **Identity.** A dedicated **public client `conveyor-game`** in the existing realm `conveyor`:
  standard flow, PKCE S256, redirect `https://game.nonagentic.ai/*`, web origin
  `https://game.nonagentic.ai`, the `conveyor` audience mapper, and the same default/optional
  scopes as `conveyor-web`. The API accepts the two-client `azp` allowlist and keeps the `conveyor`
  audience. The client is managed by the git-driven realm-patch ConfigMap and its manual Job; the
  live proof is a real sign-in as `conveyor-e2e`, never a redirect-only claim.
- **Configuration.** `/config.json` is served per host: the game client id on the game host, the
  operator client id elsewhere; the same `issuer`, `client_id` and `dev_auth` fields.
- **Caching.** The entry document is not cached as a stale build (`no-store` or the site's existing
  behaviour); assets may be cached with a content hash or a version query. No new CDN or cache layer.
- **No new port in production.** The production entry is the game host on the existing service;
  port 8932 is local development only. Port 8000 is never used.
- **The wasm build.** `crates/walk-world` is built for `wasm32-unknown-unknown` with the pinned
  wasm-bindgen in the image stage and in CI, never on a local machine; the output lands in the same
  static tree and is a lazy asset, not part of the sign-in critical path.

## 11. Verification

- **Unit (`node:test`)** — projection, collision, depth sort, scene derivation, route mapping,
  schema-to-field mapping, problem mapping. Pure modules only; no DOM.
- **Type check** — `tsc --noEmit` over JSDoc-typed modules; a type error fails the walk workflow.
- **Playwright, one spec per destination under `e2e/<wing>/`** — empty, error, happy and one
  refusal (or one write where the destination owns a write), plus manifest gating (a control
  absent when its action is absent) and the headers on a write (`If-Match`, `Idempotency-Key`,
  `approval_id` where applicable).
- **Auth** — dev login, deep-link gate, sign-out, and a 401 path; the deployed OIDC project performs
  one real PKCE sign-in as `conveyor-e2e`, captures the memory-only token from the first `/api`
  request and asserts the Portfolio read. A redirect that only reaches Keycloak is not acceptance.
- **Host matrix (Rust)** — game entry, deep link, asset, missing asset 404, per-host `/config.json`,
  no operator index, `/mcp` and `/design` 404 on the game host, the operator origin unchanged, the
  `/walk` 308 with the query preserved, and a hostile `Host` cannot change the redirect target.
- **Parity instrument** — `scripts/build-walk-coverage.py` compares the frozen census, the composed
  route registry (`src/router/registry.js` fed by `src/router/routes/*.js`) and the walk specs; it
  emits the coverage as a build output (on main the walk workflow publishes it to the rolling
  `walk-live` ref; branches never commit it) and exits non-zero on a missing destination, an
  expired exemption or a reachability gap. Exemptions live in
  `docs/evidence/walk-exemptions.json`. The census schema and gate are in `docs/plans/GEMBA-WALK.md`
  §6.
- **Building map** — a check that every census route has exactly one home room in the §4.1 map, on
  one of the nine levels.
- **Accessibility** — a keyboard-only navigation spec; focus/name assertions; a manual screen-reader
  pass per wing; contrast checked from computed styles.
- **Performance** — the budgets in §9, measured in CI where stable and recorded in the plan's
  evidence otherwise; the engine protocol in §12 is separate and feeds ADR 0022.

## 12. The renderer decision protocol (P0 re-run, ADR 0026)

The nine-floor spike runs the same reference scene in three implementations — the canvas-2D
baseline, the WebGL2 adapter and the Bevy-render wasm — on the same machine class, cold cache, five
runs, median reported with min–max, under 4× CPU throttling and Slow 4G for load metrics. The
reference scene is the nine-floor building: nine levels, the stairs and lifts (including one lift
transit), every room, the figures and their labels, and one moving figure. It records:

| Metric | Why it matters |
|---|---|
| release bytes (gzip) and request count | first-load budget; wasm is lazy but must be bounded |
| cold load → first interactive world (ms) | whether the walk opens like a page or like a game |
| steady frame p50/p95 and long tasks | whether the world is smooth at the reference scene |
| heap after 5 minutes and after 20 room changes | leaks decide long-session viability |
| browser requirements (WebGL2/WebGPU, fallback) | whether low-end and remote users are excluded |
| CI build time and reproducibility | the no-local-Rust rule makes CI the only build |
| DOM-overlay input/focus and screen-reader path | the engine must not own the work surface |

ADR 0026 (amended by 0027) records the measured budgets and selects the renderer. The owner
direction of 2026-12-02 makes the **Bevy-only game UI** the target (ADR 0027): the world and the
work surfaces in the engine; the Leptos app is the normal web UI; the JS client is the porting
source and retires at parity; the WebGL2 adapter and canvas baseline remain the renderer fallbacks.
F-UI0 must pass the budgets before P8 starts; if it misses, the JS client stays and the Bevy build
stops. The effort assessment (75–121 person-weeks, 90–145 with contingency; the 10–14 day agent
schedule under the part map) is the input to that decision, not a substitute for the measurement.

## 13. Completeness gate (two clients, no primacy)

The walk is complete for its audience when all of these are true and recorded:

1. Every §10.5 destination and every retained V1 route in `apps/web/src/app.rs` has a walk route and
   a Playwright spec asserting empty, error, happy and one refusal or write.
2. Every action in the frozen census is present in the manifest path, describable, and renderable by
   the schema form (or its JSON fallback); every destination's named write flows round-trip with the
   correct headers and a refusal path.
3. The parity instrument reports no missing row and no expired exemption.
4. The accessibility and performance budgets are met and recorded.
5. The building map (§4.1) assigns every census route to a home room on one of the nine levels.
6. The owner signs the result as the game UI's acceptance.

The Bevy game must reach every destination; the JS client is the parity reference until it is
retired at parity; the Leptos app remains the normal web UI and the accessible product. `apps/web`
remains the operator UI; neither client is frozen or retired by this gate (ADR 0025).

## 14. Do-Not list

- Do not invent a REST endpoint, a read model or an action. Reads use the app's read contract — a
  literal `GET` where one exists, otherwise the owning read action (e.g. `programmes.list`); writes
  are actions.
- Do not hardcode which actions exist. The manifest is the contract.
- Do not use the published snapshot, a seed, a fixture or `localStorage` as the app's programme
  state.
- Do not omit `Authorization`, `X-Active-Tenant`, `If-Match` or `Idempotency-Key`, or send a
  destructive action without its approval id.
- Do not add a DOM game client or a DOM fallback inside the game: the game is Bevy-only and the
  Leptos app is the normal web UI. Do not claim the game UI is screen-reader accessible; the
  accessible path is the Leptos app.
- Do not make walking mandatory for a capability; no building- or floor-overview camera substitutes
  for the DOM floor directory.
- Do not invent strategy (BMC/OM/GTM), cluster or hardware reads; their rooms render the honest
  not-yet-live gate until the owning slice names the action.
- Do not embed the design pack or copy its 4.7 MB payload; link to `/design/`.
- Do not add a table, an action, an event, a decision store or a SPEC_V2 §12 T-row for the walk.
- Do not infer, pre-select or auto-approve a position; the server's refusal is the UI's answer.
- Do not put a token in storage or a URL; do not add a third-party origin.
- Do not claim a destination is implemented from its mock page or its route alone.

## 15. Non-goals and revisit triggers

**Non-goals** — a second backend; a second decision store; native mobile apps; free-form chat, audio
or video (agent interaction is the agent's record sheet and its manifest actions); customer care
(D48); replacing `/design/`; SSR; a public unauthenticated mode in v1; pixel parity with the mock;
primacy of either client.

**Revisit triggers** — the building needs new backend surface (presence, strategy, cluster or
hardware reads); the renderer spike misses the budgets with every candidate; two-client maintenance
exceeds the value; the operator app's architecture changes enough that the shared contract or the
census must be re-baselined.
