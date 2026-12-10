---
document: GEMBA-WALK/statement-of-intent
category: statement-of-intent
project: GEMBA-WALK
status: draft
---

# GEMBA-WALK — Statement of intent

## Intended use

The Gemba Walk is the conveyor's game UI — a permanent second UI beside the Leptos operator app,
for a different audience and with the same core feature set (ADR 0025). It is served at
https://game.nonagentic.ai/ with its own `conveyor-game` Keycloak client, and its world is a
nine-level building with role assumption and the andon cord. It reads and writes the same records as
the operator console; it is not a second backend or a decision store.

## Ownership

The GEMBA-WALK programme project owns the game UI. `apps/web` and the walk are peer clients over one
contract; neither is retired.

## Measures of effectiveness

- Every census route has a walk route and a home room on the nine-floor map.
- The completeness gate green.
- The soak within 1.5× the warm baseline (measured 1.059× over 702 visits).
- The accessibility budgets met.
- Sign-in through `conveyor-game`, proving the live path.
- The P7 building gates: the nine-floor walk, the lift ride, role assumption, the andon cord, and
  ADR 0026's measured renderer selection.

## Links

- Issue: #817; #1193 (CR-WALK-002)
- Plan: `docs/plans/GEMBA-WALK.md`
- Register: GW-A8 and GW-A9 in `03-artifact-register.md`
- Evidence: `docs/evidence/walk-gate-audit.md`, `docs/evidence/walk-a11y.md`,
  `docs/evidence/walk-perf.md`
- ADR: `docs/decisions/0025-two-client-uis.md`; `docs/decisions/0026-nine-floor-renderer.md`
