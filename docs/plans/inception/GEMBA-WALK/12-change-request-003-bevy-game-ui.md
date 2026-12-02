# CR-WALK-003 — the real Bevy game UI

Status: Proposed (owner direction 2026-12-02) · Date: 2026-12-02 · Plan:
`docs/plans/GEMBA-WALK.md` §7, §7.1 · ADR: `docs/decisions/0027-bevy-game-ui.md` (Proposed), amending
`docs/decisions/0026-nine-floor-renderer.md` · Amends: CR-WALK-002's renderer selection in part

## 1. The change

The owner directed on 2026-12-02 that the real game UI is implemented in **Rust with Bevy**. The
change is a scope and sequencing change, not a new backend:

1. The real game UI's **world** is a Bevy application (`bevy_render`/`bevy_winit`/`bevy_asset`)
   compiled to wasm. The deterministic `bevy_ecs` simulation stays the core; the renderer is a
   wasm-only `render` feature (or a `walk-render` sibling).
2. The **DOM shell stays**: sheets, forms, tables, the floor directory, focus and screen readers
   remain HTML (SPEC §2, §8). **A full Bevy UI is rejected** — it would take the work surface and
   its accessibility with it and adds 26–40 person-weeks.
3. ADR 0026's nine-floor spike remains the measurement gate. The Bevy vector is the target
   candidate; the WebGL2 adapter is the fallback and comparison; the canvas-2D baseline is retained.
4. The work is sequenced as **P8** with work packages B-UI0–B-UI6; the effort is recorded in ADR
   0027 and plan §7.1.

## 2. Why

- The mock (`docs/design/game.html`, #1249) now demonstrates the intended game; the real client's
  world is still a canvas-2D draft, and the owner wants the real Rust/Bevy implementation.
- The simulation is already `bevy_ecs`; the renderer is the missing half, and a Bevy world keeps
  the deterministic core and the DOM work surface.
- The effort is real: the simulation is a 2,450-line first slice (no floors, vertical, andon,
  roles, agents or presence), and the Bevy app, assets, integration and tests are new. The estimate
  is 34–52 person-weeks (41–62 with contingency); the owner needs it before funding.

## 3. Impact

| Area | Change |
|---|---|
| Plan | §5 decision 7; §7 P8; new §7.1 effort; §10 risks; §11 verification; §12 session guide; §13 non-goals |
| Spec | §6.1 module tree; §6.2 port; §6.3 renderer; §9 budgets; §12 decision protocol |
| ECS | §2 dependency contract and render feature; §11 wasm; §12 budgets; §13 adapter; §14 tests |
| ADRs | 0027 new; 0026 amended |
| Inception | this CR; the README index |
| Backend | none — no table, action, event, port or authority change |
| Client | P8 replaces the world adapter; the DOM shell/destinations are unchanged |

## 4. Options

| Option | Effort (person-weeks) | Verdict |
|---|---|---|
| Bevy world wasm + DOM shell (recommended) | 34–52 (41–62 with contingency) | Selected by the owner direction; the spike gates the build |
| WebGL2 adapter + DOM shell (ADR 0026's previous recommendation) | 19–28 | Retained as the fallback/comparison; funded if the Bevy wasm misses the budgets |
| Full Bevy UI (sheets/forms/tables in `bevy_ui`) | 60–92 | Rejected: SPEC §2/§8 and the a11y work surface |
| Keep canvas-2D | 0 new renderer | Rejected as the target: no depth buffer; the draft is not the product |

## 5. Effort

B-UI0 3–4; B-UI1 8–12; B-UI2 10–14; B-UI3 4–8; B-UI4 4–6; B-UI5 4–6; B-UI6 1–2. Total 34–52
person-weeks (41–62 with 20% contingency): 8–13 months for one engineer; 6–8 for two; 4–6 for three.
Assumptions: procedural geometry, the Bevy wasm under the ADR 0026 budgets, B-UI1/B-UI2/B-UI3 in
parallel after B-UI0, the shell's world adapter replaced not rewritten, the CI wasm build within the
preflight budget. Exclusions: the DOM shell/49 destinations (built), the backend U1–U16 (#1246), the
identity/host work (done), the mock, a PBR/glTF art budget.

## 6. Decision and gate

The owner's 2026-12-02 direction is the decision of record; ADR 0027 is **Proposed** until B-UI0
runs the nine-floor spike and records the budgets. If the Bevy vector misses the budgets, the WebGL2
adapter is the funded path and the Bevy build is not started. The Architecture Board's review of the
amended set is the publication gate; this CR does not write an approval on the owner's behalf.

## 7. Risks and rollback

- The Bevy wasm is multi-megabyte, CI-heavy and GPU-bound: B-UI0 measures bytes, cold load, frame
  and heap; the wasm is a lazy asset; the `render` feature is wasm-only; wasm-opt/LTO.
- The simulation gap is the critical path: B-UI1 must deliver the building graph, vertical, andon,
  roles, agents and presence before the renderer can draw them.
- The estimate is an estimate (±25%): B-UI0 and the first WP re-baseline it; a 50% overrun on B-UI1
  re-baselines P8 before B-UI2.
- Rollback is the port: the canvas-2D baseline and the WebGL2 adapter remain; disabling the `render`
  feature returns the client to the current world without a backend or data change.

## 8. Evidence

- The mock at #1249 (`docs/design/game.html`, the nine-floor reference).
- The code inventory at `main@f072d0ecf`: `crates/walk-world` 2,450 lines; `apps/walk/src/world`
  555 lines; 49 destinations / 17,539 lines of DOM shell.
- ADR 0026 (the measurement protocol) and ADR 0027 (the scope/effort).
- Plan §7.1 (the WP table, calendars, assumptions, exclusions).
