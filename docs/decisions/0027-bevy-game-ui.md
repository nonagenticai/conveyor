# 0027 — The real Bevy game UI: scope, effort and the way in

Status: Proposed · Date: 2026-12-02 · Owner direction: 2026-12-02 (the real game UI is Rust/Bevy)
Spec: `docs/design/GEMBA-WALK-SPEC.md` §6.3, §9, §12 · Plan: `docs/plans/GEMBA-WALK.md` §7, §7.1
Amends: ADR 0026 (the nine-floor renderer decision) · Related: ADR 0022 (the bevy_ecs simulation),
ADR 0025 (two permanent clients), CR-WALK-003

## Context

The nine-floor mock at `docs/design/game.html` now demonstrates the intended game: a building the
player walks and rides through, with surfaces that open the change and operations walls. The mock
is HTML/JS and is not the client (SPEC §2).

The real client today is a JS shell with a **canvas-2D** world. The deterministic simulation is
`crates/walk-world` (`bevy_ecs 0.20.1`, 2,450 lines), and it is a **first slice**: it spawns a flat
grid of rooms and walls plus one avatar, and it has projection, the command path, replay and the
wasm surface. It does not yet have the nine floors, the vertical links, the andon/role/agent/presence
components and systems, or the building graph the ECS design specifies. The client's world layer is
555 lines (`apps/walk/src/world`), canvas-2D only; the DOM shell and its 49 destinations are
17,539 lines and are the work surface.

ADR 0026 measured the renderer question as canvas-2D vs a WebGL2 adapter vs a Bevy-render wasm, and
recommended WebGL2 with Bevy-render as the measured alternative. The owner has now directed that
the **real game UI is implemented in Rust with Bevy**. This ADR records that direction, the scope
it can honestly take under SPEC §2, and the measured effort.

## Decision

1. **The real game UI's world is a Rust/Bevy application compiled to wasm.** The simulation
   (`crates/walk-world`) stays the deterministic core; a `render` feature (or a sibling
   `walk-render` crate) adds `bevy_render`, `bevy_winit` and `bevy_asset` for the wasm target and
   renders the nine-floor scene.
2. **The DOM shell stays.** Sheets, forms, tables, the floor directory, the palette, focus and
   screen-reader semantics remain HTML in `apps/walk` (SPEC §2, §8). The Bevy app draws the world
   and returns input/picks; it never owns text entry, a table or long-form content.
3. **A full Bevy UI is rejected.** Moving the shell's 17,539 lines and 49 destinations into
   `bevy_ui` would take the DOM work surface and its accessibility with it, contrary to SPEC §2 and
   §8; it adds 26–40 person-weeks for a worse accessibility result.
4. **The fallbacks stay.** The canvas-2D adapter is the baseline and fallback; the WebGL2 adapter
   remains the comparison and the fallback if the Bevy wasm misses the budgets. Neither is deleted.
5. **ADR 0026's spike remains the measurement gate.** The nine-floor reference scene is run in all
   three vectors; the Bevy vector is now the target candidate. If it cannot meet the budgets, the
   WebGL2 adapter is the funded path and the Bevy build is not started.
6. **No backend change.** The game UI still reads and writes through the existing contract; the
   Bevy app adds no action, table, event or authority.

## Effort assessment

Measured against the code at `main@f072d0ecf` and the mock at #1249. Person-weeks are one senior
engineer familiar with Rust/Bevy and this repository; ±25% unless stated.

| WP | Scope | Estimate (person-weeks) | Confidence |
|---|---|---|---|
| **B-UI0** | The nine-floor spike: Bevy-render wasm vs WebGL2 vs canvas on the reference scene; wasm bytes, cold load, frame p50/p95, heap, CI build; ADR 0026/0027 budgets | 3–4 | Medium |
| **B-UI1** | Simulation completion to the ECS design: building graph (9 floors, ~40 rooms, 56 walls, ~20 vertical links, 8 andon cords), vertical/stairs/lifts, andon, roles, agents, presence (gated), projection/despawn, the §14 tests | 8–12 | Medium |
| **B-UI2** | The Bevy world app: feature/crate, wasm-bindgen, render plugins, scene, camera, flat-shaded materials, picking, animation, per-floor load/unload, DOM-overlay bridge | 10–14 | Low–medium |
| **B-UI3** | The building and its assets: nine floors, rooms, desks, boards, racks, figures, stairs, lifts, cords; procedural geometry first, glTF/PBR only if the art direction changes | 4–8 | Medium |
| **B-UI4** | Shell integration: mount the wasm, `view`/`context`, input, floor changes, sheet hand-off, fallback selection, a11y, presence hooks | 4–6 | Medium |
| **B-UI5** | Tests, performance and CI: native/wasm parity, replay, the browser world spec, the nine-floor budgets, the 5-minute soak, the wasm build matrix | 4–6 | Medium |
| **B-UI6** | Rollout and record: ADR/plan/runbook updates, the release receipt, the owner's acceptance | 1–2 | High |
| **Total** | | **34–52** | Medium–low |
| **With 20% contingency** | | **41–62** | |

Calendars: **8–13 months for one engineer**; **6–8 months for two**; **4–6 months for three**
(B-UI1/B-UI2/B-UI3 parallel after B-UI0; the wasm/CI and DOM-boundary work stays shared).

**Comparison.** The WebGL2 adapter path is **19–28 person-weeks** (spike 2–3, simulation 8–12,
adapter 3–4, assets 4–6, integration 2–3, tests 3–4); the Bevy path adds **15–24 person-weeks** for
the engine, wasm and asset pipeline. The full Bevy UI would add 26–40 on top and is rejected.

**Exclusions.** The DOM shell and the 49 destinations (already built, 17,539 lines); the backend
U1–U16 from #1246; the identity/host/OIDC work (done); the mock itself; any PBR/glTF art budget
beyond procedural primitives; the client's existing auth, API, forms and routing.

**Assumptions that move the estimate.** Procedural geometry (glTF/PBR would add 4–8 weeks); the
Bevy wasm stays under the ADR 0026 budgets; the simulation completion and the renderer are staffed
in parallel after B-UI0; the DOM shell's world adapter is replaced, not rewritten; the CI wasm build
fits the existing preflight budget.

## Why the hybrid

- It keeps the one thing the product cannot lose: the DOM work surface (sheets, forms, tables,
  focus, screen readers) that SPEC §2 and §8 make normative.
- It puts Rust/Bevy where it earns its cost: the deterministic world, the nine-floor scene, picking
  and animation.
- The fallbacks make the decision reversible: if the Bevy wasm misses the budgets, the same
  simulation runs behind WebGL2.

## Alternatives

- **WebGL2 adapter (ADR 0026's recommendation).** 19–28 person-weeks; smaller bundle and CI; no
  Bevy renderer. Not selected by the owner's direction, but retained as the fallback.
- **Full Bevy UI.** Rejected: it takes the DOM work surface and a11y with it; 26–40 extra
  person-weeks; contrary to SPEC §2/§8.
- **Keep canvas-2D.** Rejected as the target: no depth buffer; the nine-floor occlusion is
  hand-crafted; the owner has judged the draft.
- **Bevy native desktop app.** Rejected: the game is a same-origin web client (SPEC §9/§10); a
  native app would add a second distribution and identity surface.

## Consequences

- `crates/walk-world` gains a `render` feature (or a `walk-render` sibling) that is wasm-only; the
  native simulation build stays lean and headless; the ECS §2 dependency contract and §13 port are
  amended.
- The Bevy wasm is a lazy asset, not in the sign-in critical path; its budget is measured by B-UI0
  and recorded in ADR 0026/0027 before P8 starts.
- The plan gains P8 with B-UI0–B-UI6; the P7 B6 adapter work feeds B-UI0/B-UI2.
- The DOM shell, the port and the fallbacks stay; the mock remains the visual reference, not the
  client.
- The simulation's completeness (B-UI1) is the critical path: the renderer cannot draw a building
  the simulation does not have.

## Revisit triggers

- The B-UI0 spike misses the budgets on the Bevy vector: fund the WebGL2 fallback and stop the
  Bevy build.
- The owner accepts a full-Bevy UI and a spec change to move the work surface: re-assess with the
  full-UI estimate.
- The simulation's completion exceeds B-UI1 by more than 50%: re-baseline P8 before B-UI2.
- Bevy's 0.x API or wasm toolchain changes materially: pin and re-run B-UI0.

## Links

ADR 0022 (the bevy_ecs simulation) · ADR 0023 (canvas-2D; superseded in part) · ADR 0025 (two
permanent clients) · ADR 0026 (the nine-floor renderer; amended by this ADR) ·
`docs/design/GEMBA-WALK-SPEC.md` §2, §6.2, §6.3, §8, §9, §12 ·
`docs/design/GEMBA-WALK-ECS.md` §2, §11–§14 · `docs/plans/GEMBA-WALK.md` §7, §7.1 ·
CR-WALK-003 · `docs/design/game.html` (the nine-floor mock)
