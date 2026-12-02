# 0027 — The Bevy-only game UI: the full web game, its parts and the agent schedule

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
effort for the work, and the agent-schedule wall-clock under the part map.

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
6. **The execution model is one unit, one game branch, one branch per distinct Bevy part, one final
   PR (owner direction 2026-12-02).** The parts (world, simulation, building, UI, platform,
   destinations, verify) are built to completion across concurrent Claude Code sessions; each merges
   into `issue/<n>-bevy-game` locally when its gate is green; that branch merges to main only when
   the whole game is finished. The shared UI-framework API is frozen before the destinations part
   branches; the integration branch is the daily integration point; the 1–2 week wall-clock target is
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

The owner's 2026-12-02 direction fixes the execution shape: **one unit issue, one game branch, one
branch per distinct Bevy part, one final PR.** A part is built to completion across many sessions
and merged into `issue/<n>-bevy-game` locally; the game branch merges to main only when the whole
game is finished. The part map and file ownership are in plan §7.1.

| Part | Work | Starts after |
|---|---|---|
| `bevy/world` | F-UI0, F-UI2 | immediately |
| `bevy/simulation` | F-UI1 | the F-UI0 Go |
| `bevy/building` | F-UI3 | the F-UI0 Go + the scene API |
| `bevy/ui` | F-UI4 | the world skeleton + the UI API frozen |
| `bevy/platform` | F-UI6 | the world skeleton |
| `bevy/destinations` | F-UI5 | the UI API frozen + the platform bridge |
| `bevy/verify` | F-UI7–F-UI9 | the harness, early; closes the gate |

**Calendar** — the aggressive target is **10–14 calendar days** with 5–8 concurrent sessions and
daily integration; realistic **14–24 days**; the contingency is 3–4 weeks. The critical path is
**F-UI0 (days 1–4) → the UI API freeze (day 4) → F-UI5 (days 4–12) → integration/verification
(days 10–16)**. `bevy/world` starts on day 1; `bevy/simulation` starts after the Go; the other parts
follow their prerequisites (plan §7.1).

**Preconditions for 1–2 weeks** — the F-UI0 spike returns Go; the UI framework API is frozen before
`bevy/destinations` branches and the destinations use it unchanged; the 49 destinations are
contract-described and use the shared form/table framework; the parts have file-disjoint ownership;
the browser lease is serialised; the platform bridge reuses the existing auth/API/SSE code. If any
fails, the calendar reverts to the realistic 3–4 weeks.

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
- The plan adds P8 with the part map and the agent schedule; the build is one unit, one game branch
  and one final PR (the owner's 2026-12-02 exception), superseding the five-shard issue/PR split.
- The estimate is 75–121 person-weeks; the agent schedule targets 10–14 calendar days with 5–8
  concurrent sessions, and 3–4 weeks if the spike/UI framework slips.

## Revisit triggers

- The F-UI0 spike misses the budgets: stop the Bevy build and keep the JS client (no DOM fallback
  inside the game).
- The F-UI4 API cannot be frozen before `bevy/destinations` branches or the destinations cannot use
  it unchanged: re-shard and extend the calendar.
- The 49-destination port exceeds F-UI5 by more than 50%: re-baseline P8.
- Web AccessKit/bevy_a11y matures enough to make the game UI accessible: add it as a follow-on.
- The owner re-admits a hybrid or a DOM fallback: amend this ADR.

## Links

ADR 0022 (the bevy_ecs simulation) · ADR 0023 (canvas-2D; superseded in part) · ADR 0025 (two
permanent clients) · ADR 0026 (the nine-floor renderer; amended by this ADR) ·
`docs/design/GEMBA-WALK-SPEC.md` §2, §6.1, §6.3, §6.5, §8, §9, §12 ·
`docs/design/GEMBA-WALK-ECS.md` §2, §11–§14 · `docs/plans/GEMBA-WALK.md` §7, §7.1, §8 ·
CR-WALK-003 · `docs/design/game.html` (the nine-floor mock)
