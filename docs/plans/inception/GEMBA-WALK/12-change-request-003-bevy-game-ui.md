# CR-WALK-003 — the Bevy-only game UI

Status: Proposed (owner direction 2026-12-02) · Date: 2026-12-02 · Plan:
`docs/plans/GEMBA-WALK.md` §7, §7.1, §8 · ADR: `docs/decisions/0027-bevy-game-ui.md` (Proposed),
amending `docs/decisions/0026-nine-floor-renderer.md` · Amends: CR-WALK-002's renderer selection in
part

## 1. The change

The owner directed on 2026-12-02 that:

1. The **game UI is Bevy-only**: a full web game in which the world and the work surfaces — record
   sheets, lists, tables, schema forms, confirmations, refusals, the HUD, the palette, the floor
   directory — are rendered and driven by the Bevy application. There is no DOM game client or
   fallback inside the game.
2. The **normal web UI is Leptos** (`apps/web`), unchanged; it is the operator UI and the accessible
   product path. The game UI is a canvas and is not a screen-reader path; that limitation is
   recorded, not hidden.
3. The existing **JS walk client is the porting source and the comparison**, retired at parity.
4. The game is built by **Claude Code sessions with multiple agents**, targeting **1–2 weeks of real
   execution time if the work is sharded correctly**. The execution model is **one unit issue, one
   game branch, one branch per distinct Bevy part, one final PR** (owner direction 2026-12-02): the
   parts are built to completion across sessions, merged into `issue/<n>-bevy-game` locally, and the
   branch merges to main only when the whole game is finished. The UI API is frozen before the
   destinations part branches; the contingency is 3–4 weeks if the spike or the UI framework slips.

The earlier session assumption (the hybrid, and then a full UI with a DOM fallback) is superseded;
the owner was not asked for the first decision, and the correction is recorded here.

## 2. Why

- The owner's target is a full web game in Bevy, with the normal web UI in Leptos; the game's work
  surfaces are part of the game.
- The contract and the simulation are stable; the build is UI/rendering/port work, not a backend
  rewrite.
- The work shards cleanly: the world, the simulation, the UI framework, the change/operations
  destinations and the verification have disjoint file seams. Concurrent sessions can compress the
  calendar if the UI API is frozen early and the destinations use a shared framework.

## 3. Impact

| Area | Change |
|---|---|
| Plan | §5 decisions 4 and 7; §7 P8 (F-UI0–F-UI9); §7.1 effort and agent schedule; §8 the P8 execution model; §10 risks; §11 verification; §13 non-goals |
| Spec | §2 experience model; §6.1 modules; §6.3 renderer; §6.5 sheets/forms; §8 accessibility; §9 budgets; §12 decision protocol; §13 completeness; §14 Do-Not |
| ECS | §2 render/UI feature; §11 wasm; §12 budgets; §13 adapter/picking; §14 the Bevy UI test |
| ADRs | 0027 new; 0026 amended |
| Inception | this CR; the README index |
| Backend | none — no table, action, event, port or authority change |
| Client | the Bevy-only game (P8); `apps/walk` is the porting source; `apps/web` (Leptos) is the normal web UI |

## 4. Options

| Option | Effort (person-weeks) | Verdict |
|---|---|---|
| Bevy-only game UI + Leptos normal web UI (selected) | 75–121 (90–145 with contingency) | Owner direction; 5–8 concurrent sessions target 10–14 calendar days, contingency 3–4 weeks |
| Hybrid (Bevy world + DOM sheets) | 34–52 | Not the target; the owner has fixed Bevy-only |
| DOM-only JS walk client | 0 new UI | The current state and the porting source; not the target |
| Bevy-only with a DOM fallback | 75–121 + DOM work | Rejected: the owner fixed Bevy-only; the Leptos app is the normal web UI |

## 5. Effort and agent schedule

Human effort: F-UI0 3–4; F-UI1 8–12; F-UI2 10–14; F-UI3 4–8; F-UI4 12–20; F-UI5 20–32; F-UI6
4–8; F-UI7 4–8; F-UI8 8–12; F-UI9 2–3. Total 75–121 person-weeks (90–145 with 20% contingency).

Agent schedule: **10–14 calendar days** with 5–8 concurrent Claude Code sessions and daily
integration; realistic 14–24 days if the UI framework or the spike slips. The execution model is one
unit issue, one game branch, one branch per distinct Bevy part and one final PR; the part map and the
day plan are in plan §7.1 and ADR 0027. The preconditions: the F-UI0 spike returns Go; the UI API is
frozen before the destinations part branches; the 49 destinations use the shared framework; the parts
are file-disjoint; the browser lease fits the cadence.

## 6. Decision and gate

The owner's 2026-12-02 direction is the decision of record; ADR 0027 is **Proposed** until F-UI0
runs the nine-floor spike and records the budgets. If the Bevy UI misses the budgets, the JS client
stays and the Bevy build stops. The Architecture Board's review of the amended set is the
publication gate; this CR does not write an approval on the owner's behalf.

## 7. Risks and rollback

- The game UI is canvas-only and not screen-reader accessible: the Leptos app is the accessible
  product; the game's limitation is recorded; engine-only a11y is a separate research/build.
- The 1–2 week target depends on the part map, the frozen UI API and the spike; the realistic
  contingency is 3–4 weeks. The human effort remains 75–121 person-weeks.
- The UI framework (text input/IME/tables/scroll/focus) is the biggest unknown; F-UI4 is an early
  spike; if the quality bar is not met, stop and re-shard.
- The Bevy wasm includes the UI: F-UI0 measures bytes, cold load, UI frame and heap; the wasm is a
  lazy asset; wasm-opt/LTO; a miss keeps the JS client.
- Rollback: the JS client is the porting source and can stay; no data migration.

## 8. Evidence

- The mock at #1249 (`docs/design/game.html`, the nine-floor reference).
- The code inventory at `main@f072d0ecf`: `crates/walk-world` 2,450 lines; `apps/walk/src/world`
  555 lines; 49 destinations / 17,539 lines of DOM client.
- ADR 0026 (the measurement protocol) and ADR 0027 (the Bevy-only scope, effort, parts).
- Plan §7.1 (the WP table, the part map, the preconditions).
