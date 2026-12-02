# 0027 — The full Bevy game UI: scope, effort and the accessible fallback

Status: Proposed · Date: 2026-12-02 · Owner direction: 2026-12-02 (a full Sims-like Bevy game UI,
not a hybrid) · Spec: `docs/design/GEMBA-WALK-SPEC.md` §2, §6.3, §6.5, §8, §9, §12 · Plan:
`docs/plans/GEMBA-WALK.md` §7, §7.1 · Amends: ADR 0026 · Related: ADR 0022 (the bevy_ecs
simulation), ADR 0025 (two permanent clients), CR-WALK-003

## Context

The nine-floor mock (`docs/design/game.html`, #1249) demonstrates the intended game: a building the
player walks and rides through, with boards and screens that open the change and operations walls.
The mock is HTML/JS and is not the client (SPEC §2).

The owner has directed that the real game UI is a **full Bevy UI**, not a Bevy world wrapped in the
existing DOM sheets. The game should feel like a Sims-like game: the world, the record sheets, the
lists, the tables, the forms and the decisions are all rendered and driven by the Bevy application.
The earlier hybrid scope (Bevy world + DOM sheets) was a session assumption and is superseded by
this direction; this ADR records the full UI, its effort, and the one thing the full UI cannot
carry by itself: an accessible path for screen-reader and keyboard users.

The current state is measured: `crates/walk-world` is 2,450 lines (a flat room/wall/avatar scene
with projection, command, replay and the wasm surface; no floors, vertical, andon, roles, agents or
presence). The JS client is 17,539 lines: a canvas-2D world (555 lines) plus a DOM shell and 49
destinations (8,972 destination lines). The simulation and the DOM destinations are the assets the
full UI either ports or keeps as the fallback.

## Decision

1. **The primary game UI is a full Bevy UI.** A Rust/Bevy application compiled to wasm hosts the
   `bevy_ecs` simulation and renders the nine-floor world **and** the work surfaces: record sheets,
   lists and tables, schema-driven forms, confirmations, refusals, the HUD, the palette, the floor
   directory, the auth/tenant screens and the queues. The world is no longer the only thing in the
   engine.
2. **The DOM client is retained as the accessible fallback.** The existing `apps/walk` DOM shell and
   its 49 destinations stay, behind a documented mode switch and the same API/contract. It is the
   WCAG 2.2 AA, keyboard and screen-reader path; the Bevy UI is the primary game experience, not
   the only way to work. It is not deleted and it is not rewritten.
3. **The simulation and the contract are unchanged.** `bevy_ecs` remains the deterministic core;
   the server's manifest, `actions.describe`, invocation envelope, problems, headers and SSE are the
   same. The Bevy UI invents no action, table, event or authority. A thin JS platform bridge may
   carry the PKCE token, fetch, SSE, manifest and history APIs; the UI rendering and interaction are
   Bevy.
4. **The spec's DOM-only work-surface rule is amended.** SPEC §2, §6.5, §8 and §14 change from
   "the DOM sheets own all work" to "the Bevy UI owns the work in the primary mode; the DOM client
   is the accessible fallback." The rules that remain unchanged: server authority, no optimistic
   mutation, refusals verbatim, no third-party origin, the manifest gate, the headers. Text entry,
   tables and long-form content are allowed **in the Bevy UI**; the DOM fallback remains the
   accessible equivalent.
5. **The nine-floor spike is the measurement gate.** ADR 0026's reference scene is run in the Bevy
   UI (world + a representative work surface), the DOM fallback and the canvas baseline. The Bevy
   wasm bytes, cold load, frame, heap and the UI frame budget are recorded. A miss returns the
   product to the DOM client (or the hybrid as a smaller step) rather than shipping an unbudgeted
   engine UI.
6. **No backend change.** The game UI still reads and writes through the existing contract.

## Effort assessment

Measured against the code at `main@f072d0ecf` and the mock at #1249. Person-weeks are one senior
engineer familiar with Rust/Bevy and this repository; ±30% for the Bevy UI work, ±25% elsewhere.

| WP | Scope | Person-weeks | Confidence |
|---|---|---|---|
| **F-UI0** | The nine-floor spike: the Bevy UI with the world and a representative work surface vs the DOM fallback vs canvas; wasm bytes, cold load, frame p50/p95, UI frame, heap, CI, GPU requirements | 3–4 | Medium |
| **F-UI1** | Simulation completion: building graph (9 floors, ~40 rooms, 56 walls, ~20 vertical links, 8 cords), vertical/stairs/lifts, andon, roles, agents, presence (gated), projection, the §14 tests | 8–12 | Medium |
| **F-UI2** | The Bevy world: feature/crate, wasm-bindgen, render plugins, scene, camera, flat-shaded materials, picking, animation, per-floor load/unload | 10–14 | Low–medium |
| **F-UI3** | The building and assets: nine floors, rooms, desks, boards, racks, figures, stairs, lifts, cords; procedural first; glTF/PBR only on an art-direction change | 4–8 | Medium |
| **F-UI4** | The Bevy UI framework: the design system's parchment/wood/teal, panels, tabs, lists, tables, schema-driven forms, text input/IME/clipboard, scroll, modals, focus, keyboard navigation, confirmations, refusals, toasts, zoom/contrast | 12–20 | Low–medium |
| **F-UI5** | The destination port: 49 destinations and 56 routes, the 658-action manifest gate, `actions.describe` schema forms, reads, writes, refusals, SSE updates, loading/empty/error/denied states, the entrance and the palette | 20–32 | Low–medium |
| **F-UI6** | The platform bridge: PKCE/token in memory, fetch + problem mapping, manifest/describe cache, SSE, routing/history, tenant/config, prefs; thin JS bridge or Rust | 4–8 | Medium |
| **F-UI7** | The accessible fallback: keep the DOM client as the accessible mode, the mode switch, parity tests for every destination, focus/keyboard/screen-reader evidence | 4–8 | Medium |
| **F-UI8** | Tests, performance, CI: native/wasm parity, replay, the browser UI spec, the nine-floor budgets, the 5-minute soak, the wasm build matrix, the DOM fallback suite | 8–12 | Medium |
| **F-UI9** | Rollout and record: ADR/plan/runbook updates, the release receipt, the owner's acceptance | 2–3 | High |
| **Total** | | **75–121** | Low–medium |
| **With 20% contingency** | | **90–145** | |

**Calendars** — **18–30 months for one engineer**; **12–18 months for two**; **9–15 months for
three or four** (F-UI1/F-UI2/F-UI3 and F-UI4/F-UI5 can parallelise after F-UI0; the UI framework,
the contract and the a11y fallback stay shared).

**Comparison** — the hybrid (Bevy world + DOM sheets) is **34–52 person-weeks**; the full UI adds
**41–69** for the UI framework, the 49-destination port, the platform bridge and the a11y parity.
The DOM-only client is the current state (no new build, but it is not the Sims-like UI). The full UI
is the owner's target.

**Exclusions** — the backend U1–U16 from #1246; the Leptos operator UI; the DOM fallback's rewrite
(it is retained); a PBR/glTF art budget beyond procedural primitives; native apps; a second
backend, table, action or event.

**Assumptions that move it** — a thin JS platform bridge reuses the existing auth/API/SSE logic
(a full Rust client adds 4–8 weeks); a third-party Bevy UI crate or a small custom `bevy_ui`
framework covers forms/tables/text input (a custom framework's high end is F-UI4's 20); procedural
geometry; the Bevy wasm under the ADR 0026 budgets; the DOM fallback's parity is tested, not
rebuilt; the 49 destinations are ported with a shared form/table framework, not one bespoke screen
at a time.

**The accessibility decision** — a Bevy canvas UI cannot be read by a screen reader on the web
today. The full UI is therefore paired with the **retained DOM client** as the accessible mode; the
Bevy UI must offer the mode switch, and the DOM client keeps the WCAG/keyboard/screen-reader
evidence. This is a spec change (SPEC §8) and an owner-visible trade-off; it is not a silent
regression. If the owner requires the full UI to be accessible in the engine alone, that is a
separate research/build (AccessKit/bevy_a11y web support is not ready) and adds 8–12 weeks of
uncertain work; it is not assumed here.

## Why the full UI

- The owner's goal is a Sims-like game UI, not a browser page with a 3D canvas; the work surfaces
  are part of the game.
- The existing DOM client is a durable accessible fallback and a comparison vector; the full UI
  does not throw it away.
- The contract and the simulation are stable; the build is UI and renderer work, not a backend
  rewrite.

## Alternatives

- **Hybrid (Bevy world + DOM sheets).** 34–52 person-weeks; smaller and safer, but it is not the
  Sims-like UI the owner directed. It remains the fallback if the full UI's spike or the UI
  framework fails.
- **DOM-only (current).** No new build; not the target; the 3D world is a canvas.
- **Full Bevy UI without the DOM fallback.** Rejected: it would leave screen-reader and keyboard
  users with no accessible work surface; the accessibility work is uncertain and would not be
  delivered.
- **A native Bevy desktop app.** Rejected: the game is a same-origin web client; a native app adds
  a second distribution and identity surface.

## Consequences

- `apps/walk` becomes the accessible fallback and the comparison; a new Rust/Bevy client (in
  `crates/walk-game`, `crates/walk-render` or `apps/walk/rust`; B-UI/F-UI2 decides) becomes the
  primary game UI.
- The spec's §2, §6.1, §6.5, §8, §9, §12, §13 and §14 are amended; the plan gains P8 with
  F-UI0–F-UI9.
- The Bevy wasm includes the UI; it is a lazy asset, not in the sign-in critical path; its budget is
  measured by F-UI0 and recorded in ADR 0026/0027.
- The DOM fallback keeps the accessibility evidence and the parity matrix; the Bevy UI adds its own
  browser/UI specs.
- The estimate is 75–121 person-weeks (90–145 with contingency): 18–30 months for one engineer,
  9–15 months for three or four. The owner funds/scopes against this.

## Revisit triggers

- The F-UI0 spike misses the budgets on the full Bevy UI: fund the hybrid or the DOM client.
- The Bevy UI framework cannot deliver accessible-equivalent forms/tables/text input at the
  quality bar: re-scope to the hybrid and keep the DOM work surface.
- The destination port exceeds F-UI5 by more than 50%: re-baseline P8 before F-UI6.
- Web AccessKit/bevy_a11y matures enough to make the engine UI accessible alone: revisit the DOM
  fallback's role.
- The owner accepts the hybrid or a native app: amend this ADR.

## Links

ADR 0022 (the bevy_ecs simulation) · ADR 0023 (canvas-2D; superseded in part) · ADR 0025 (two
permanent clients) · ADR 0026 (the nine-floor renderer; amended by this ADR) ·
`docs/design/GEMBA-WALK-SPEC.md` §2, §6.1, §6.3, §6.5, §8, §9, §12 ·
`docs/design/GEMBA-WALK-ECS.md` §2, §11–§14 · `docs/plans/GEMBA-WALK.md` §7, §7.1 ·
CR-WALK-003 · `docs/design/game.html` (the nine-floor mock)
