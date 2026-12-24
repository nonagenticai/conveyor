---
document_id: "01a27597-6eec-71f8-8c02-e5984f7d1397"
version: 1
title: "GEMBA-WALK — Acceptance criteria"
project: "GEMBA-WALK"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:41:31.125729+00:00"
---

# GEMBA-WALK — Acceptance criteria

The acceptance record for the GEMBA-WALK project at the delivered census. It states the scenarios
the gate reads, the command that proves each, the measured result and the status. The live close is
U12's (#817); this document records the acceptance evidence the close reads.

## Scenarios

- **AC-1 the census.** Every route pattern in `docs/evidence/walk-census.json` has a walk route and a spec, and every action in the registry is reachable and schema-rendered.
- **AC-2 the reads.** Every destination renders loading, empty, partial, error and denied states with the honest gate and no invented data.
- **AC-3 the writes.** Every write uses the standard envelope, `If-Match`, `Idempotency-Key` and approval, and shows a refusal verbatim with no optimistic mutation.
- **AC-4 the host and identity.** `https://game.nonagentic.ai/` serves the walk and the API only; the operator origin is unchanged; a real `conveyor-e2e` sign-in through `conveyor-game` lands on the Portfolio read.
- **AC-5 the budgets.** Keyboard, focus, contrast, 200 % zoom and 390 px pass; the performance budgets and the 5-minute soak pass.
- **AC-6 the record.** The fourteen mandatory documents are published and read back; the ten artefact instances carry Links/Entries; the closure evidence is published.

## Verify commands

- AC-1: `python3 scripts/build-walk-coverage.py --check --require-verified --gate=P6 --report apps/walk/test-results/walk-report.json`
- AC-2/AC-3: `cd apps/walk && npx playwright test`
- AC-4: `BASE_URL=https://game.nonagentic.ai E2E_USER=conveyor-e2e E2E_PASS=<secret> npm run test:deployed` (credentials env-only)
- AC-5: `cd apps/walk && npx playwright test e2e/a11y` and `SOAK=1 npx playwright test e2e/deployed/perf.spec.ts --grep soak`
- AC-6: `python3 scripts/rework-content-check.py --project GEMBA-WALK --content docs/evidence/rework/GEMBA-WALK/content.json --documents-only` and the live `documents.get` read-back

## Results

Measured at the S4 merge (2026-11-29): 56 routes / 638 actions, 0 absent, 0 drift; 53 walk spec
files; the a11y budgets met (44 px controls, contrast 12.9:1 and 6.1:1, no overflow at 390 px or
200 %); the performance record shell 36.2 KB and frames p95 16.7 ms, the soak 1.059x over 702
visits under the corrected warm-baseline protocol. The deployed host matrix reads `/` 200,
`/portfolio` 200, `/mcp` 404, `/design/` 404 and the game client id. The deployed OIDC spec is the
proof path for the real sign-in; U0 runs it before the game layer, and U12 re-runs it at the
deployed revision.

## Status

AC-1 to AC-5 are met on the record. AC-6 is this unit's (#1062) acceptance: the fourteen categories
are published and read back, and the ten instances are complete. The project close
(`projects.close`) is U12's, not this document's. A regression found later is a new issue in the
lane, never a waiver.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #792 — GEMBA-WALK inception — register the programme project and publish the MSP/TOGAF/SAFe set
  - #806 — architecture: the Gemba Walk's bevy_ecs world layer — ADR 0022, the ECS design and its publication
  - #813 — G0 — Gemba Walk foundation: census/instrument, renderer spike, bevy_ecs world, Portfolio end-to-end
  - #814 — S1 — Gemba Walk: Portfolio & plan + Organisation read/write parity
  - #815 — S2 — Gemba Walk: Procedures & authoring + Govern & design read/write parity
  - … and 52 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b4b-be13-7369-97ba-7194ddf647db.html`.
