# CR-WALK-003 — the full Bevy game UI

Status: Proposed (owner direction 2026-12-02) · Date: 2026-12-02 · Plan:
`docs/plans/GEMBA-WALK.md` §7, §7.1 · ADR: `docs/decisions/0027-bevy-game-ui.md` (Proposed), amending
`docs/decisions/0026-nine-floor-renderer.md` · Amends: CR-WALK-002's renderer selection in part

## 1. The change

The owner directed on 2026-12-02 that the real game UI is a **full Bevy UI** — a Sims-like game in
which the world and the work surfaces are in the engine — not a Bevy world wrapped in the existing
DOM sheets. The change is a scope, architecture and sequencing change, not a backend change:

1. The real game UI is a Rust/Bevy application compiled to wasm. It hosts the deterministic
   `bevy_ecs` simulation and renders the nine-floor world **and** the work surfaces: record sheets,
   lists, tables, schema forms, confirmations, refusals, the HUD, the palette, the floor directory,
   the entrance and the queues.
2. The existing **DOM client is retained as the accessible fallback** (screen readers, keyboard,
   WCAG 2.2 AA) and the comparison. It is behind a documented mode switch, keeps the same contract
   and the parity matrix, and is not rewritten.
3. ADR 0026's nine-floor spike remains the measurement gate. It measures the full UI (world + a
   representative work surface) against the DOM fallback and the canvas baseline; a miss funds the
   hybrid (Bevy world + DOM sheets) or the DOM client.
4. The work is sequenced as **P8** with F-UI0–F-UI9; the effort is recorded in ADR 0027 and plan
   §7.1.

The earlier session assumption (the hybrid, with the full UI rejected) is superseded. The owner was
not asked; this CR records the correction.

## 2. Why

- The owner's target is a Sims-like game UI, not a browser page with a 3D canvas; the record, list,
  form and decision surfaces are part of the game.
- The simulation is already `bevy_ecs`; the contract is stable; the full UI is renderer/UI work,
  not a backend rewrite.
- The DOM client is a durable accessible fallback and a comparison vector; the full UI does not
  throw it away.

## 3. Impact

| Area | Change |
|---|---|
| Plan | §5 decisions 4 and 7; §7 P8 (F-UI0–F-UI9); §7.1 effort; §10 risks; §11 verification; §12 read order; §13 non-goals |
| Spec | §2 experience model; §6.1 modules; §6.2 port; §6.3 renderer; §6.5 sheets/forms; §8 accessibility; §9 budgets; §12 decision protocol; §13 completeness; §14 Do-Not |
| ECS | §2 render/UI feature; §11 wasm; §12 budgets; §13 adapter/picking; §14 the full-UI test |
| ADRs | 0027 new; 0026 amended |
| Inception | this CR; the README index |
| Backend | none — no table, action, event, port or authority change |
| Client | a new Rust/Bevy full UI (P8); `apps/walk` remains the accessible fallback |

## 4. Options

| Option | Effort (person-weeks) | Verdict |
|---|---|---|
| Full Bevy UI + retained DOM accessible fallback (selected) | 75–121 (90–145 with contingency) | Owner direction; 18–30 months one engineer, 9–15 months for three or four |
| Hybrid (Bevy world + DOM sheets) | 34–52 | The fallback if the full UI's spike or UI framework fails; not the owner's target |
| DOM-only (current) | 0 new UI | The accessible fallback and the current state; not the target |
| Full Bevy UI without the DOM fallback | 75–121 + an uncertain 8–12 for engine a11y | Rejected: screen-reader/keyboard users would have no work surface; web AccessKit/bevy_a11y is not ready |

## 5. Effort

F-UI0 3–4; F-UI1 8–12; F-UI2 10–14; F-UI3 4–8; F-UI4 12–20; F-UI5 20–32; F-UI6 4–8; F-UI7 4–8;
F-UI8 8–12; F-UI9 2–3. Total 75–121 person-weeks (90–145 with 20% contingency): 18–30 months for one
engineer; 12–18 for two; 9–15 for three or four. Assumptions: a thin JS platform bridge reuses the
auth/API/SSE logic; a third-party Bevy UI crate or a small custom `bevy_ui` framework covers
forms/tables/text input; procedural geometry; the Bevy wasm under the ADR 0026 budgets; the DOM
fallback's parity is tested, not rebuilt; the 49 destinations use a shared form/table framework.
Exclusions: the backend U1–U16 (#1246), the Leptos app, the DOM fallback's rewrite (retained), a
PBR/glTF art budget, native apps.

## 6. Decision and gate

The owner's 2026-12-02 direction is the decision of record; ADR 0027 is **Proposed** until F-UI0
runs the nine-floor spike and records the budgets. If the full UI misses the budgets, the hybrid or
the DOM client is funded. The Architecture Board's review of the amended set is the publication
gate; this CR does not write an approval on the owner's behalf.

## 7. Risks and rollback

- The full UI is 75–121 person-weeks; the UI framework and the 49-destination port are the drivers.
  F-UI0 and F-UI4's first half re-baseline the rest.
- The Bevy UI is canvas and not screen-reader accessible: the retained DOM client is the accessible
  mode; the mode switch and parity are P8 acceptance; engine-only a11y is not assumed.
- The Bevy wasm includes the UI: bytes, cold load, UI frame and heap are measured by F-UI0; the
  wasm is a lazy asset; wasm-opt/LTO; the hybrid/DOM client is the fallback.
- Rollback: the DOM client is retained; the hybrid is a smaller step; disabling the Bevy UI is a
  mode switch and a build selection, not a data migration.

## 8. Evidence

- The mock at #1249 (`docs/design/game.html`, the nine-floor reference).
- The code inventory at `main@f072d0ecf`: `crates/walk-world` 2,450 lines; `apps/walk/src/world`
  555 lines; 49 destinations / 17,539 lines of DOM shell.
- ADR 0026 (the measurement protocol) and ADR 0027 (the full UI scope/effort/fallback).
- Plan §7.1 (the WP table, calendars, assumptions, exclusions).
