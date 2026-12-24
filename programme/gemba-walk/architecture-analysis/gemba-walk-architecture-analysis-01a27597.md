---
document_id: "01a27597-713e-7350-9c08-2d42ee67d1e3"
version: 1
title: "GEMBA-WALK — Architecture analysis"
project: "GEMBA-WALK"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:41:32.173761+00:00"
---

# GEMBA-WALK — Architecture analysis

The analysis behind the second client: what exists at the delivery baseline, the options that were
weighed, the risks the design carries and the dependencies that bound it.

## Current state

The operator UI is `apps/web`: a Leptos client over the action registry, 56 route patterns in the
frozen census and 638 registered actions (610 attributes and 28 manual registrations). The walk is a
second static client in `apps/walk`, served at `https://game.nonagentic.ai/` from the same image and
service, with its own router, sheets, world, identity client and Playwright suite (53 spec files).
The game host is live: `/` and `/portfolio` answer 200, `/mcp` and `/design/` 404, and
`/config.json` names `conveyor-game`. A real `conveyor-e2e` sign-in through that client has not yet
run; U0 proves it before the game layer. The census is 56 routes and 638 actions with zero absent
and zero drift; the 40 audited destination modules match `apps/web` or carry a recorded divergence.

## Options considered

Four shapes were weighed. A separate client at `game.nonagentic.ai` (chosen) gives a real,
measurable second client with its own identity client and product URL, and a reversible path to
primacy. A game mode inside `apps/web` would put a frame loop and possibly a wasm engine in the
operator bundle and couple two surfaces to one release cadence. Promoting the local mock would be
fast, but it has no auth, no registry and fixtures, so its coverage record would lie. Doing nothing
leaves the UI-independence question on assertion. For the world, the P0 spike measured canvas-2D
against WebGL2; ADR 0023 selects canvas-2D behind the `WorldView` port, with the `bevy_ecs`
simulation in `crates/walk-world` (ADR 0022). For identity, a dedicated public client in the
existing `conveyor` realm was chosen over a new realm: it gives its own redirect set, web origin and
session policy without duplicating users.

## Risks

The standing risks are R-WALK-1 parity theatre, R-WALK-2 contract drift between two clients,
R-WALK-3 engine budgets, R-WALK-6 an operator surface leaking on the game host, R-WALK-7 a widened
`azp` allowlist, R-WALK-8 Keycloak client drift, and R-WALK-9 DNS, tunnel or VirtualService lag. The
controls are the frozen census and instrument, behavioural trace parity and a contract test per
write, the canvas baseline behind the port, a router-level host gate with live 404 probes, exactly
two first-party `azp` values, a git-managed realm patch with an admin-API read-back, and a
post-merge Flux and `curl` read. The current delivery risks are the S3 follow-ons (a screen gated on
one read hiding writes) and the unproven production sign-in; both have named units.

## Dependency map

The client depends on the action registry and `actions.describe` as the sole authority for
reachability; on the read routes where they exist and the owning read actions where they do not; on
the PKCE identity flow and the `conveyor` realm; on SSE for subscribed screens; on the frozen census
and `scripts/build-walk-coverage.py`; on the live record transport for documents and gates; and on
the `game.nonagentic.ai` host route in gitops. `apps/web` remains normative until the P6 gate. No
dependency points at a new table, action, event, port or decision store: a capability the contract
does not expose is an honest gate.
