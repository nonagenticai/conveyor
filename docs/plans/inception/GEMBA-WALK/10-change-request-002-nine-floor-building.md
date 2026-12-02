---
document: GEMBA-WALK/change-request-002
version: 1
status: proposed
project: GEMBA-WALK
category: change-request
owner: programme-architect
reviewer: Architecture Board
review_date: 2026-12-01
change: CR-WALK-002
---

# GEMBA-WALK — Change request 002: the nine-floor building and the two-client model

## Change requests

Change the accepted delivery architecture for the Gemba Walk from **a candidate-primary, single-floor
walk with seat presets and a canvas-2D renderer**, to **a permanent second UI beside the operator
app, set in a nine-level building, with role assumption, the andon cord and a 3D renderer selected by
measurement**. One image, one service, one API, one principal set and one action registry remain.

The owner's direction of 2026-12-01 is the driver: the game is a second UI for a different audience
with the same core feature set; it is not a primacy candidate; and it will be 3D like the mock. The
delivered canvas world reads as a first draft.

This request changes ADR 0021's primacy decisions, ADR 0023's renderer selection, the spec's
experience and roles model, the ECS record, the plan's stages and operating model, and the inception
set. It does **not** change the action registry, the data model, the host and identity decisions
(ADR 0024), the `apps/web` client, or the no-new-backend rule.

## 2. Why the accepted design no longer meets the direction

| Accepted position | Source | Why it falls short |
|---|---|---|
| the walk is a **candidate primary UI**; the owner decides primacy at P6 | ADR 0021 decisions 2 and 7; plan §1, §14 | the owner has fixed two permanent UIs for different audiences; a primacy gate encodes an intent that has been withdrawn and invites a freeze/retirement the owner does not want |
| the world is **one floor of wings**; seats are four view presets | spec §2, §3; ECS §3 | the game is a nine-level building (Strategic 2/1, Tactical 2/1, Operations 2/1, Basements −1/−2/−3) with the Kata tower; the player assumes any role in the tenant's configuration, and the fixed core roles include staff, change-management, Kanban Coach and Kata |
| the renderer is **canvas-2D**, selected on a six-room flat scene | ADR 0023 | a painter's projection has no depth buffer; floors, lift shafts and occlusion across nine levels are exactly where it fails, and the delivered world reads as a draft |
| the mock is a local artefact, not a repository input | plan §2 | the committed design-pack page `docs/design/game.html` is now the nine-floor reference; it carries lifts, roles, andon and the 56-route census |
| the andon cord and presence are not in the client | spec (absent) | `andon.engage`/`andon.release` already exist and are the product's flow-stop; presence has no stream yet and must be an honest gate |

## 3. Options considered

| Option | Shape | Assessment |
|---|---|---|
| **A. Keep the single-floor walk and refine it** | canvas-2D, wings, seat presets | Rejected. It does not deliver the owner's building, roles or andon, and the rendering approach does not scale to nine levels. The canvas adapter stays as the baseline and fallback. |
| **B. Adopt the Bevy renderer immediately** | `bevy_render`/`bevy_winit`/`bevy_asset` in a wasm app | Rejected without measurement. A multi-megabyte wasm and longer CI builds buy PBR/shadows/glTF the flat-shaded direction does not need, and the DOM already owns the work surface. It remains the measured alternative in ADR 0026. |
| **C. Nine-floor building on the existing simulation, with a 3D adapter behind the port, selected by a nine-floor spike; two permanent clients** | `bevy_ecs` simulation unchanged; the `WorldView` port carries 3D scene nodes; WebGL2 adapter recommended, canvas-2D baseline retained, Bevy-render measured; ADR 0025 fixes the two-client model | **Chosen.** It delivers the building, roles and andon without a backend fork; the port keeps the renderer reversible; the simulation and its determinism tests are untouched. |

## 4. Impact

### 4.1 Scope

- **The spec** (GEMBA-WALK-SPEC §1–§6, §8, §13–§15): two permanent clients; the nine-floor building
  map with every census route on a home room; role assumption; the andon contract; the 3D renderer
  direction; the completeness gate replacing the primacy gate.
- **The ECS record** (GEMBA-WALK-ECS §1, §3–§14): floors, vertical links, andon cords, role and
  presence components, the vertical schedule and the 3D `FrameView`, plus the new tests.
- **The plan**: two-client objective; P6 relabelled the completeness gate; P7 added (B1 world,
  B2 roles, B3 andon, B4 basements, B5 presence gated, B6 the 3D adapter and spike); §14 rewritten
  as the two-client operating model.
- **The inception set**: brief, analysis, architecture design, MSP, SAFe, SoAW v3, governance; this
  request.
- **The design pack**: `docs/design/game.html` replaced by the nine-floor page; `check-game.cjs`
  re-based to the page's own invariants, with the retired project-room markers recorded as a client
  gap.
- **Out of scope remains**: any new table/action/event/read route; a second realm, deployment or
  port; the primacy decision; the backend features the building needs (presence, strategy, cluster
  and hardware reads) — they are honest gates and the next-session inventory's subject.

### 4.2 Schedule

No calendar change. The stage order gains P7 after P6: the building is delivered as new issues after
the completeness gate. The renderer spike (ADR 0026) runs first inside P7; the canvas baseline
remains shippable until the selection lands.

### 4.3 Cost

| Item | Cost |
|---|---|
| Runtime | none: the same image, service, database and hosts; no new backend |
| Renderer | one 3D adapter module behind the port; the canvas baseline retained; a nine-floor spike in CI |
| Build/CI | the existing walk workflow; no new runner class; a Bevy-render selection would add a wasm build (deferred to ADR 0026) |
| Test | per-floor scene tests (stairs, lifts, cross-floor picking, floor unload); the andon and role tests |
| Operations | none beyond the existing game host |

### 4.4 Benefit

B-WALK-1 remains the project's enabling benefit; this change does not claim a measured benefit. The
observable outcome is restated as two live UIs serving different audiences, with the game complete
against the census.

### 4.5 Risk

| Risk | Posture |
|---|---|
| the 3D renderer misses the budgets | the nine-floor spike measures canvas-2D, WebGL2 and Bevy-render; the canvas baseline stays |
| the nine-floor scene exceeds the per-floor entity budget | per-floor load/unload; the spike sets the renderer budget |
| presence, strategy and cluster/hardware reads have no backend | honest gates; the next-session inventory names the need |
| the mock no longer demonstrates the retired project-room features | recorded in the plan §2; the client's destinations still owe them through the parity matrix |

### 4.6 Affected contracts and decisions

- ADR 0021 decisions 2 and 7 are superseded in part by ADR 0025; ADR 0024 stands.
- ADR 0023 is superseded in part by ADR 0026.
- SPEC_V2 §10.5.11's primacy framing is read through ADR 0025; D65 continues to measure `apps/web`.
- The SoAW moves to version 3; the delivery contract is re-created under it.
- The plan's stage gates and §14 change; the census and the action registry do not.

## 5. Decisions

| ID | Decision | Source |
|---|---|---|
| C1 | Two permanent clients, one contract; no primacy, no retirement | ADR 0025 (accepted 2026-12-01 on the owner's direction) |
| C2 | The world is the nine-level building; roles are assumed from the tenant; the andon cord uses the existing actions | SPEC §2–§4.1; ADR 0025 |
| C3 | The renderer must be 3D; the adapter is selected by the nine-floor spike (WebGL2 recommended, canvas-2D baseline, Bevy-render measured) | ADR 0026 (proposed) |
| C4 | The design-pack mock is the nine-floor page; the pack checker holds its invariants; the retired markers are a recorded client gap | this unit (#1193) |

## 6. Implementation order

1. This unit (#1193): the mock replaced and live; the spec, ECS, plan and inception updated; ADR
   0025/0026 and this request authored; the pack gates green.
2. After P6 (the completeness gate): P7 B1 world, B2 roles, B3 andon, B4 basements, B5 presence
   (gated), B6 the 3D adapter and its ADR 0026 spike.
3. The next session's inventory names the backend features the building needs; each is a slice, not
   a walk-only change.

## 7. Acceptance evidence

- `shasum -a 256 docs/design/game.html` equals the owner's file
  (`e21a8b7913910db2dd0309a3635ffe327fe2e3cb5b9e837ee309efee8d3e25f8`).
- `node docs/design/scripts/check-game.cjs` passes on the nine-floor page.
- The spec, ECS and plan carry the building, roles, andon and renderer direction (the greps on
  #1193's DoD).
- The live pack serves the new mock (deployment-gated).
- The P7 gates are evidence for the building itself; this request is accepted on the documents and
  the mock, not on a built world.

## 8. Rollback

The change is additive: `git revert` of the mock and the Markdown restores the previous pack page
and record; the plan's P7 work is not started until P6. There is no data migration, no backend
change and no client retirement to unwind.

## 9. Links

- ADR 0025: `docs/decisions/0025-two-client-uis.md` · ADR 0026: `docs/decisions/0026-nine-floor-renderer.md`
- CR-WALK-001: `08-change-request-001-host-and-identity.md`
- Spec: `docs/design/GEMBA-WALK-SPEC.md` §2, §3, §4.1, §5, §6.3, §13
- Architecture description: `docs/design/GEMBA-WALK-ECS.md` §3–§7, §13
- Plan: `docs/plans/GEMBA-WALK.md` §1, §3, §5, §7, §9, §14
- Mock: `docs/design/game.html`
- Issue: #1193
