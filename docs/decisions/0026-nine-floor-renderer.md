# 0026 — The nine-floor renderer: 3D, selected by measurement

Status: Proposed · Date: 2026-12-01 · Owner direction: 2026-12-01 (the game will be 3D like the
mock) · **Amended 2026-12-02 by ADR 0027** (owner direction: the game UI is Bevy-only; the
normal web UI is Leptos; the Bevy-render wasm is the target, WebGL2 the renderer fallback) · Spec:
`docs/design/GEMBA-WALK-SPEC.md` §6.3, §9, §12 · Plan: `docs/plans/GEMBA-WALK.md` §7, §7.1
Supersedes in part: ADR 0023 (canvas-2D as the selected renderer)

## Context

ADR 0023 selected canvas-2D pseudo-3D after the P0 spike measured it against WebGL2 on a **six-room,
12-figure flat scene**. The delivered world is that canvas adapter behind `WorldView`: it projects
and depth-sorts by hand, and it reads as a first draft.

The 2026-12-01 direction changes the target: a game UI that is **3D like the mock** — a nine-level
building the player walks or rides through, first/third person, with floors, stairs, lift shafts,
and occlusion across levels. The mock itself renders with WebGL (`setupGL`), not a 2D projection.

A painter's-algorithm projection has no depth buffer. Floors, shafts and verticality are exactly
where it fails, and every new level adds hand-tuned sort hacks. The reference scene that justified
ADR 0023 no longer represents the product.

The simulation is not in question. `bevy_ecs 0.20.1` in `crates/walk-world` is deterministic,
headless and tested; the port was designed so the renderer can change without touching it.

## Decision

1. **The renderer must produce a real 3D view.** A depth-tested 3D scene is required for the
   nine-floor building; the canvas-2D painter's projection is retired as the **target** renderer.
2. **The simulation stays.** `bevy_ecs 0.20.1` remains the headless simulation behind the port
   (ADR 0022); no renderer change admits new simulation behaviour or authority.
3. **The canvas-2D adapter is retained** as the fallback and the comparison vector; it is never
   deleted, and it ships until the selection lands.
4. **The adapter is selected by a nine-floor spike**, not by preference. The protocol in SPEC §12
   runs the same reference scene (nine levels, stairs, lifts, every room, figures, labels, one lift
   transit) on three vectors:
   - the canvas-2D baseline;
   - a **WebGL2 adapter** behind the port (hand-written flat-shaded, or three.js) — **the
     recommendation**, because a depth buffer solves occlusion, flat shading matches the mock's art
     direction, and the bundle stays small;
   - a **Bevy-render wasm** (`bevy_render`/`bevy_winit`/`bevy_asset`) — the measured alternative,
     admitted only if the spike justifies a multi-megabyte wasm, longer CI builds and a GPU
     requirement it would impose for one canvas.
5. **Budgets are re-baselined from the spike.** The simulation's `≤ 600 KB gzip` budget stands; the
   renderer's bytes, cold interactive time, frame p50/p95 and heap are recorded in this ADR when it
   moves to Accepted.
6. **No renderer dependency is admitted ahead of the decision.** `bevy_render`, `bevy_winit` and
   `bevy_asset` stay out of the workspace until this ADR selects them.

## Why

- The product is now a nine-floor 3D building; a 2D projection is the wrong foundation for it, and
  the owner has judged the delivered result a draft.
- A WebGL2 adapter keeps the deterministic Rust simulation and the DOM work surface, adds the
  smallest new surface (one JS module behind an existing port), and can adopt the mock's own
  flat-shaded look without an engine.
- The Bevy-render path is attractive by name but expensive by measurement: it renders one canvas
  while the DOM already owns the sheets, forms and tables, and its wasm would dominate the
  game's load even though it is lazy.

## Alternatives considered

- **Keep canvas-2D and refine it.** Rejected as the target: no depth buffer, occlusion across floors
  and lift shafts is hand-crafted, and the owner has already rejected the result as a draft. It
  stays as the baseline and fallback.
- **Adopt Bevy-render immediately.** Rejected without measurement: a multi-megabyte wasm and long
  CI builds for features (PBR, shadows, glTF) the flat-shaded direction does not need. It remains a
  measured candidate.
- **Move the whole game into a Bevy application.** Rejected: it would take the DOM work surface
  (sheets, forms, tables, a11y) with it, contrary to SPEC §2.
- **A GPU renderer outside the port.** Rejected: the port exists so the renderer is replaceable and
  the simulation stays testable; a renderer that owns input or state would break determinism.

## Consequences

- A new adapter module (`src/world/adapter3d/`) and a building module (`src/world/building/`) are
  P7 work; the simulation, the port and the tests are untouched.
- The renderer budget is unknown until the spike; the spec's world budget is provisional until
  this ADR is Accepted.
- The canvas baseline keeps the game shippable during the transition and remains the comparison.
- A Bevy-render selection would add a wasm build to CI and revise ADR 0022's dependency contract;
  the decision is deferred to the measurement rather than assumed.

## Revisit triggers

- The spike shows the WebGL2 adapter cannot meet the frame or memory budget on the nine-floor
  scene, and Bevy-render can.
- The art direction moves to PBR, shadows or asset-heavy scenes that justify an engine.
- The canvas baseline meets the frame budget at the nine-floor scene after all, changing the cost
  argument.

## Amendment — 2026-12-02 (ADR 0027)

The owner has directed that the **game UI is Bevy-only** — the Sims-like full web game, with the
world and the work surfaces in the engine — and that the **normal web UI is Leptos** (`apps/web`),
not a DOM game client. This ADR's measurement protocol stands; the **Bevy-render wasm is the
target**, the WebGL2 adapter is the renderer fallback/comparison, and canvas-2D is the baseline. The
JS walk client is the porting source and the comparison; it is retired at parity, not kept as a
DOM fallback inside the game.

ADR 0027 records the scope, the human effort (**75–121 person-weeks**, **90–145 with contingency**)
and the agent execution model: one unit, one game branch, one branch per distinct Bevy part and one
final PR, with 5–8 concurrent Claude Code sessions and a **10–14 calendar-day target** with a
3–4 week contingency. The nine-floor spike still decides: if the Bevy UI misses the budgets, the
game stays on the JS client and the Bevy build stops. Nothing in this ADR's simulation, fallback or
no-renderer-dependency-ahead-of-decision rules is weakened; the dependency admission is now the
sibling crate `crates/walk-game` in the ECS §2 contract.

## Links

ADR 0022 (the bevy_ecs simulation) · ADR 0023 (the canvas-2D selection; superseded in part) ·
ADR 0025 (two permanent clients) · ADR 0027 (the real Bevy game UI; scope and effort) ·
`docs/design/GEMBA-WALK-SPEC.md` §6.3, §12 · `docs/design/GEMBA-WALK-ECS.md` §13 ·
`docs/plans/GEMBA-WALK.md` §7, §7.1 · `docs/design/game.html` (the nine-floor mock, the visual
reference)
