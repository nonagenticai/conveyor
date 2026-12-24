---
document_id: "01a275ad-976b-735e-8ab6-87383aa63184"
version: 1
title: "GEMBA-WALK — Statement of intent"
project: "GEMBA-WALK"
unit: "GEMBA-WALK"
category: "statement-of-intent"
published_at: "2026-12-14T17:54:55.096856+00:00"
---

---
document: GEMBA-WALK/statement-of-intent
category: statement-of-intent
project: GEMBA-WALK
status: draft
---

# GEMBA-WALK — Statement of intent

## Intended use

The Gemba Walk is a secondary, game-style client of the conveyor, served at
https://game.nonagentic.ai/ with its own `conveyor-game` Keycloak client. It reads and writes the
same records as the operator console; it is not a second backend or a decision store. This statement of intent is the GEMBA-WALK programme's record of the walk's intended use: a secondary, game-style client of the conveyor at `https://game.nonagentic.ai/` with its own `conveyor-game` Keycloak client, reading and writing the same records as the operator console without being a second backend or decision store.

## Ownership

The GEMBA-WALK programme project owns the walk. `apps/web` remains normative. The GEMBA-WALK programme project owns the walk, while `apps/web` remains normative. The walk is tracked under issue #817 and planned in `docs/plans/GEMBA-WALK.md`; its register entries are GW-A8 and GW-A9 in `03-artifact-register.md`, and its evidence is held in `docs/evidence/walk-gate-audit.md`, `docs/evidence/walk-a11y.md` and `docs/evidence/walk-perf.md`.

## Measures of effectiveness

The measures of effectiveness recorded by the statement are the five measures listed below; they cover route reachability, the P6 gate, soak performance against the warm baseline, accessibility budgets, and sign-in through `conveyor-game` proving the live path.

- 56/56 census routes reachable.
- The P6 gate green.
- The soak within 1.5× the warm baseline (measured 1.059× over 702 visits).
- The accessibility budgets met.
- Sign-in through `conveyor-game`, proving the live path.

## Links

- Issue: #817
- Plan: `docs/plans/GEMBA-WALK.md`
- Register: GW-A8 and GW-A9 in `03-artifact-register.md`
- Evidence: `docs/evidence/walk-gate-audit.md`, `docs/evidence/walk-a11y.md`,
  `docs/evidence/walk-perf.md`
