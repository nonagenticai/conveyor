# 0027 — The Bevy-only game UI: the full web game, its shards and the agent schedule

Status: Proposed · Date: 2026-12-02 · Owner direction: 2026-12-02 (the game UI is Bevy-only; the
normal web UI is Leptos; the full web game is built by Claude Code sessions with multiple agents;
1–2 weeks of real execution if the work is sharded) · Spec:
`docs/design/GEMBA-WALK-SPEC.md` §2, §6.1, §6.3, §6.5, §8, §9, §12 · Plan:
`docs/plans/GEMBA-WALK.md` §7, §7.1, §8 · Amends: ADR 0026 · Related: ADR 0022, ADR 0025,
CR-WALK-003

## Context

The nine-floor mock (`docs/design/game.html`, #1249) demonstrates the intended game: a building the
player walks and rides through, with boards and screens that open the change and operations walls.
The mock is HTML/JS and is not the client (SPEC §2).

The owner has fixed the two-client model at the UI level: the **game UI is Bevy-only**, a full web
game with the world and the work surfaces (record sheets, lists, tables, forms, confirmations,
refusals, the HUD, the palette, the floor directory) rendered and driven by the Bevy application;
the **normal web UI is Leptos** (`apps/web`), the operator UI, and it stays. There is no DOM game
client as the fallback or the primary mode. The existing JS walk client (`apps/walk`) is the
porting source and the comparison; it is retired when the Bevy game reaches parity.

The owner also fixed the execution model: the full web game is built by Claude Code sessions working
with multiple agents, ideally several concurrent sessions, targeting **1–2 weeks of real execution
time if the work is sharded correctly**. The estimate below therefore carries two numbers: the human
effort for the work, and the agent-schedule wall-clock under the shard map.

## Decision

1. **The game UI is Bevy-only.** A Rust/Bevy application compiled to wasm hosts the `bevy_ecs`
   simulation and renders the nine-floor world **and** the work surfaces. The game has no DOM sheet
   layer and no DOM fallback; the JS walk client is the porting source and is retired at parity.
2. **The normal web UI is Leptos.** `apps/web` remains the operator UI and the accessible product
   path for screen-reader, keyboard and WCAG users. The game UI's own accessibility is a recorded
   limitation/roadmap, not a hidden claim; the Leptos UI is the accessible UI for the product.
3. **The simulation and the contract are unchanged.** `bevy_ecs` remains the deterministic core;
   the server's manifest, `actions.describe`, invocation envelope, problems, headers and SSE are the
   same. The Bevy UI invents no action, table, event or authority. A thin JS platform bridge may
   carry the PKCE token, fetch, SSE, manifest and history APIs; the UI rendering and interaction are
   Bevy.
4. **The spec's DOM-only rule is removed for the game UI.** SPEC §2, §6.1, §6.5, §8 and §14 change
   from "the DOM sheets own all work" to "the Bevy UI owns the game's work; the Leptos app is the
   normal web UI and the accessible path." The rules that remain: server authority, no optimistic
   mutation, refusals verbatim, no third-party origin, the manifest gate, the headers.
5. **The nine-floor spike is the measurement gate.** ADR 0026's reference scene is run in the full
   Bevy UI (world + a representative work surface) versus the JS client/canvas. The Bevy wasm bytes,
   cold load, frame, UI frame and heap are recorded. A miss returns the game to the JS client (the
   porting source) and stops the Bevy build; there is no DOM fallback inside the game.
6. **The execution model is sharded agents.** Five file-disjoint workstreams (a parent and four
   siblings) run as concurrent Claude Code sessions, each with subagents; a shared UI-framework API
   is frozen in the first two days; the parent integrates daily; the 1–2 week wall-clock target is
   the plan, with a 3–4 week contingency if the spike or the UI framework slips.
7. **No backend change.** The game UI still reads and writes through the existing contract.

## Effort and schedule

### Human effort (the work itself)

Measured against `main@f072d0ecf` and the mock at #1249. Person-weeks are one senior engineer
familiar with Rust/Bevy and this repository; ±30% for the UI work, ±25% elsewhere.

| WP | Scope | Person-weeks |
|---|---|---|
| F-UI0 | The nine-floor spike: full Bevy UI (world + a representative work surface) vs the JS client/canvas; wasm bytes, cold load, frame p50/p95, UI frame, heap, CI, GPU | 3–4 |
| F-UI1 | Simulation completion: building graph (9 floors, ~40 rooms, 56 walls, ~20 vertical links, 8 cords), vertical/stairs/lifts, andon, roles, agents, presence, projection, the §14 tests | 8–12 |
| F-UI2 | The Bevy world: crate/feature, wasm-bindgen, render plugins, scene, camera, flat-shaded materials, picking, animation, per-floor load/unload | 10–14 |
| F-UI3 | The building and assets: nine floors, rooms, desks, boards, racks, figures, stairs, lifts, cords; procedural first; glTF/PBR only on an art-direction change | 4–8 |
| F-UI4 | The Bevy UI framework: parchment/wood/teal design system, panels, tabs, lists, tables, schema forms, text input/IME/clipboard, scroll, modals, focus, keyboard navigation, confirmations, refusals, toasts, zoom/contrast | 12–20 |
| F-UI5 | The destination port: 49 destinations and 56 routes, the 658-action manifest gate, `actions.describe` schema forms, reads, writes, refusals, SSE, loading/empty/error/denied, the entrance and the palette | 20–32 |
| F-UI6 | The platform bridge: PKCE/token in memory, fetch + problem mapping, manifest/describe cache, SSE, routing/history, tenant/config, prefs; thin JS bridge | 4–8 |
| F-UI7 | Verification and the accessible statement: the Bevy UI specs, the Leptos accessible path, the parity/contract tests, the game's a11y limitation recorded | 4–8 |
| F-UI8 | Tests, performance, CI: native/wasm parity, replay, the browser UI spec, the budgets, the soak, the wasm build matrix | 8–12 |
| F-UI9 | Rollout and record: ADR/plan/runbook updates, the release receipt, the owner's acceptance | 2–3 |
| **Total** | | **75–121** (90–145 with 20% contingency) |

### Agent schedule (the 1–2 week target)

Five file-disjoint workstreams = five concurrent Claude Code sessions, each with 2–4 subagents
(the box's limits apply; the browser lease serialises the E2E work). The parent owns the shared
surfaces; the siblings never edit another's files.

| Stream | Owns | Work | Session(s) |
|---|---|---|---|
| **P8-G0 (parent)** | `crates/walk-game/**` skeleton, `crates/walk-world/**` simulation changes, the wasm build, the platform bridge (`src/platform/**`), the host/static serving, the integration lane | F-UI0, F-UI1, F-UI2, F-UI6, F-UI8 (with S4); the daily integration | 1–2 sessions |
| **S1** | `crates/walk-game/src/ui/**`, `src/shell/**` | F-UI4: the UI framework and the shell (HUD, palette, floor directory, sheets/forms/tables) | 1–2 sessions |
| **S2** | `src/destinations/change/**`, `src/screens/change/**` | Portfolio, programme, plan, validation, execution, decisions, runs, meetings, improve/evals, Kata, ADM/architecture, procedures, authoring, knowledge, strategy | 2 sessions |
| **S3** | `src/destinations/ops/**`, `src/screens/ops/**` | Operations, runtime (app/cluster/host), boards/cards/work packages, agents, org, tools, jobs, project-types, settings/admin/inference, platform, search, approvals, feedback | 2 sessions |
| **S4** | `src/destinations/v1/**`, `e2e/**`, `docs/evidence/**` | The V1 retained routes, entrance/auth/tenant, the manifest/describe forms integration, the Playwright UI specs, the parity/contract tests, the game a11y statement, the budgets/release evidence | 1 session, late |

**Calendar** — aggressive target **10–14 calendar days** with 5–8 concurrent sessions and daily
integration; realistic 14–24 days if the UI framework or the spike slips. The critical path is
**F-UI0 (day 1–3) → F-UI4 skeleton (day 2–3) → F-UI5 (day 3–10) → integration/verification
(day 10–14)**. The simulation (F-UI1) and the world (F-UI2) start on day 1 and need not block the
destinations beyond the frozen API.

| Day | Parent | S1 UI | S2/S3 destinations | S4 |
|---|---|---|---|---|
| 0 | split the issues, branches, the frozen contracts; the spike starts | the UI API draft; the design tokens | the destination inventory and screen scaffolds | the harness, the parity matrix |
| 1–3 | wasm build, Bevy app, world skeleton, simulation; the spike budgets | the framework skeleton: panels, lists, forms, focus | the first end-to-end destination each | the UI spec skeleton |
| 3–7 | integration, per-floor load, platform bridge, the first write | the framework complete; tables, text input, modals | the change/ops destinations in parallel | the specs for the first wings |
| 7–10 | SSE, the writes, the fallback removal, the wasm budget | the shell/palette/floor directory | the remaining destinations | the a11y statement, the parity |
| 10–14 | the budgets, the soak, the release | the polish | the fixes | the full spec suite, the evidence |
| contingency | +7–10 days if F-UI0 or F-UI4 slips | | | |

**Preconditions for 1–2 weeks** — the F-UI0 spike passes by day 3; the UI framework API is frozen by
day 2 and S2/S3 use it unchanged; the 49 destinations are contract-described and use the shared
form/table framework; the five sessions have file-disjoint ownership; the merge queue and the two
CI runs per issue fit the cadence; the browser lease is serialised; the platform bridge reuses the
existing auth/API/SSE code. If any fails, the calendar reverts to the realistic 3–4 weeks.

**Exclusions** — the backend U1–U16 (#1246); the Leptos app; the JS walk client's rewrite (it is
the porting source and is retired at parity); a PBR/glTF art budget beyond procedural primitives;
native apps; a second backend, table, action or event.

## Why

- The owner's target is a full web game in Bevy, with Leptos as the normal web UI; the game's work
  surfaces are part of the game, not a browser page beside a canvas.
- The contract and the simulation are stable; the build is UI/rendering/port work, not a backend
  rewrite.
- The work is large but highly shardable: the world, the simulation, the UI framework, the
  destinations and the verification have clean file seams. Concurrent agent sessions can compress
  the calendar if the UI API is frozen early and the destinations use a shared framework.

## Alternatives

- **Hybrid (Bevy world + DOM sheets).** 34–52 person-weeks; smaller, but the owner has fixed the
  game UI as Bevy-only. It is not the target.
- **DOM-only (the JS walk client).** The current state; not the full web game.
- **Bevy UI plus a DOM fallback.** Rejected by the owner: the game UI is Bevy-only; the Leptos app
  is the normal web UI and the accessible path.
- **A native Bevy desktop app.** Rejected: the game is a same-origin web client.

## Consequences

- `crates/walk-game` (or the agreed Rust workspace member) becomes the game; `apps/walk` is the
  porting source and is retired at parity; `apps/web` stays the Leptos operator UI.
- The game UI is canvas-only: it is not a screen-reader path; the Leptos UI is the accessible
  product. The game's a11y limitation is recorded and, if required, is a separate research/build
  (AccessKit/bevy_a11y web is not ready).
- The Bevy wasm includes the UI; it is a lazy asset, not in the sign-in critical path; F-UI0 records
  the budgets.
- The plan adds P8 with the five shards and the agent schedule; the issue split follows the repo's
  parent + four siblings exception, one PR per issue.
- The estimate is 75–121 person-weeks; the agent schedule targets 10–14 calendar days with 5–8
  concurrent sessions, and 3–4 weeks if the spike/UI framework slips.

## Revisit triggers

- The F-UI0 spike misses the budgets: stop the Bevy build and keep the JS client (no DOM fallback
  inside the game).
- The F-UI4 API cannot be frozen by day 2 or the destinations cannot use it unchanged: re-shard and
  extend the calendar.
- The 49-destination port exceeds F-UI5 by more than 50%: re-baseline P8.
- Web AccessKit/bevy_a11y matures enough to make the game UI accessible: add it as a follow-on.
- The owner re-admits a hybrid or a DOM fallback: amend this ADR.

## Links

ADR 0022 (the bevy_ecs simulation) · ADR 0023 (canvas-2D; superseded in part) · ADR 0025 (two
permanent clients) · ADR 0026 (the nine-floor renderer; amended by this ADR) ·
`docs/design/GEMBA-WALK-SPEC.md` §2, §6.1, §6.3, §6.5, §8, §9, §12 ·
`docs/design/GEMBA-WALK-ECS.md` §2, §11–§14 · `docs/plans/GEMBA-WALK.md` §7, §7.1, §8 ·
CR-WALK-003 · `docs/design/game.html` (the nine-floor mock)
