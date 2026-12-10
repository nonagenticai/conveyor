# 0025 — Two permanent clients: the operator UI and the game UI

Status: Accepted · Date: 2026-12-01 · Owner direction: 2026-12-01 — the game UI is a second UI
beside the Leptos app, for a different audience, with the same core feature set · Spec:
`docs/design/GEMBA-WALK-SPEC.md` §1, §3, §4.1, §13 · Plan: `docs/plans/GEMBA-WALK.md`
Supersedes in part: ADR 0021 decisions 2 and 7 (candidate primacy and the primacy gate)

## Context

ADR 0021 authorised the walk as a separate client and made it a **candidate primary UI**: `apps/web`
stayed normative until a measured parity gate, and the owner would then decide whether to promote
the walk and retire the app. ADR 0024 gave the walk its own host and identity and kept that framing.

On 2026-12-01 the owner fixed a different end state: **both UIs remain**. The Leptos app is the
operator UI; the game is a UI for a different audience; both carry the same core feature set over the
same server contract. The same direction fixes the game's shape: a nine-level building, first/third
person, roles assumed from the tenant's configuration, the andon cord, and a 3D renderer.

The primacy question is therefore settled by direction, not by a future decision. Keeping the P6
"primacy runbook" would encode an intent the owner has withdrawn, and would invite a future session
to freeze or retire `apps/web` under a gate that no longer means that.

## Decision

1. **Two permanent clients, one contract.** `apps/web` (Leptos) and the game UI are both permanent.
   They serve different audiences with the same core feature set: every read through the app's read
   contract, every write through the action registry, the same read models, the same identity.
2. **No primacy, no retirement.** ADR 0021 decisions 2 and 7 are superseded. The parity gate becomes
   the game UI's **completeness gate** (SPEC §13); passing it neither promotes the walk nor freezes
   or retires `apps/web`. Removing either client is a separate future owner decision.
3. **The game UI is 3D and multi-player.** The world is a nine-level building; the player assumes a
   role from the tenant's configuration; several principals of a tenant work the same building. The
   role is a view preset, never a privilege; the manifest and server scopes remain the authority.
4. **The renderer is re-decided by measurement.** ADR 0023's canvas-2D selection was measured on a
   six-room flat scene and is superseded in part by ADR 0026, which measures canvas-2D, a WebGL2
   adapter and a Bevy-render wasm on the nine-floor scene.
5. **The shared contract is the maintenance rule.** A change to a route, action, schema or header
   updates both clients; the walk's parity instrument (`docs/evidence/walk-coverage.json`) stays the
   measure of the game's coverage, and ADR 0013's V2 coverage decision keeps measuring
   `apps/web`.

## Why

- The owner names two audiences: operators who work the conveyor through a conventional console,
  and participants who work it through the building. One UI cannot serve both without compromising
  one of them.
- The server contract already supports two clients without a fork: one registry, one set of read
  models, one decision store, one identity. A second UI costs a shell and a suite, not a backend.
- A permanent second client changes the risk calculus: the walk is not a bet that must win, so its
  failures do not become a migration deadline, and `apps/web` is never held hostage to a parity gate
  it does not need.

## Alternatives considered

- **One primary UI, the other retired.** Rejected by the owner on 2026-12-01: the two audiences are
  both real, and the game is not a replacement path.
- **The walk as an experimental side project without full functionality.** Rejected: "same core
  feature set" is the owner's condition, and a partial client would misstate the product.
- **A game mode inside `apps/web`.** Rejected in ADR 0021 and still rejected: it couples a frame
  loop and a 3D renderer to the operator bundle and forces one release cadence on two surfaces.

## Consequences

- Positive: each UI can evolve for its audience; `apps/web` never depends on the walk's gate; the
  game's gaps are visible as coverage, not as a blocked migration.
- Cost: two shells, two suites and contract changes that must reach both. The parity instrument,
  the per-destination specs and the shared seams (api, forms, sheet host, port) contain it.
- The P6 evidence pack stays, relabelled as the game UI's completeness evidence; there is no
  freeze, redirect map or retirement step.
- The building work (floors, roles, andon, basements, presence, the 3D adapter) is new delivery
  scope, planned as P7 in `docs/plans/GEMBA-WALK.md`; it adds no backend surface.

## Revisit triggers

- Maintaining two clients costs more than the second audience is worth; the owner reassesses.
- The game UI needs a backend capability the operator UI does not, and the shared-contract rule
  would force backend changes for one audience.
- The owner later chooses to retire or merge a client; that is a new decision, not a consequence of
  this one.

## Links

ADR 0021 (the separate client; superseded in part) · ADR 0022 (the bevy_ecs simulation) · ADR 0023
(the canvas-2D selection; superseded in part by 0026) · ADR 0024 (host and identity) · ADR 0026 (the
nine-floor renderer) · SPEC_V2 §10.5, §10.5.11 · `docs/design/GEMBA-WALK-SPEC.md` ·
`docs/plans/GEMBA-WALK.md` · `docs/plans/inception/GEMBA-WALK/10-change-request-002-nine-floor-building.md`
