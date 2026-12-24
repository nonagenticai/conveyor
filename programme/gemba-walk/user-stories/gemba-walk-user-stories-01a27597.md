---
document_id: "01a27597-878f-73c1-99c2-63fef30fb957"
version: 1
title: "GEMBA-WALK — User stories"
project: "GEMBA-WALK"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:41:38.344301+00:00"
---

# GEMBA-WALK — User stories

## Personas

- **The owner / sponsoring group** decides primacy and needs evidence, not a mock.
- **The product owner seat** runs the board and the delivery tasks and needs every card, run and approval reachable in one place.
- **The programme office seat** runs the tranche, benefits, ADM and registers and needs the programme's records legible and writable.
- **The tenant owner seat** governs approvals, members and settings and needs destructive actions to refuse without approval.
- **The reviewer seat** reads evidence and decisions and needs no write affordance.
- **The Architecture Board** reviews the set and records one compliance level.

## Stories

- As the owner, I want a second client that reads and writes through the same contract, so that I can decide primacy on measured parity rather than on a mock.
- As a product owner, I want the board, cards, runs and approvals in the walk, so that my delivery tasks do not need a second tool.
- As the programme office, I want the programme, tranche, benefits and ADM records reachable, so that governance work stays in one record.
- As a tenant owner, I want destructive actions to show the server's refusal, so that a missing approval cannot silently mutate state.
- As a reviewer, I want read-only evidence and decisions, so that I can review without write affordances.
- As the Architecture Board, I want a compliance review against the live delivery contract, so that the closure records one level.

## Scenarios

```gherkin
Feature: the walk completes operator tasks through the existing contract

  Scenario: a portfolio read
    Given a signed-in member on the game host
    When the member opens the Portfolio room
    Then the programmes render from the read route, and no fixture is fetched

  Scenario: a board write
    Given a product owner with the board write grant
    When the member moves a card
    Then the invocation carries If-Match and Idempotency-Key, and the read-back precedes the toast

  Scenario: a destructive refusal
    Given a tenant owner without the required approval
    When the member archives a card
    Then the server's refusal is shown verbatim, and no optimistic mutation is applied

  Scenario: a real sign-in
    Given the conveyor-e2e principal
    When the member signs in through conveyor-game on the game host
    Then /api/me answers 200 and the Portfolio read renders
```

## Verify

- The portfolio read: `cd apps/walk && npx playwright test e2e/portfolio/portfolio.spec.ts`
- The board write: `cd apps/walk && npx playwright test e2e/v1/board.spec.ts`
- The destructive refusal: the board and card specs' refusal cases, run by `npx playwright test`
- The real sign-in: `BASE_URL=https://game.nonagentic.ai E2E_USER=conveyor-e2e E2E_PASS=<secret> npm run test:deployed`
- The whole acceptance: `python3 scripts/build-walk-coverage.py --check --require-verified --gate=P6 --report apps/walk/test-results/walk-report.json`

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #792 — GEMBA-WALK inception — register the programme project and publish the MSP/TOGAF/SAFe set
  - #806 — architecture: the Gemba Walk's bevy_ecs world layer — ADR 0022, the ECS design and its publication
  - #813 — G0 — Gemba Walk foundation: census/instrument, renderer spike, bevy_ecs world, Portfolio end-to-end
  - #814 — S1 — Gemba Walk: Portfolio & plan + Organisation read/write parity
  - #815 — S2 — Gemba Walk: Procedures & authoring + Govern & design read/write parity
  - … and 52 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b4d-4751-70ed-be2b-383a050c5443.html`.

## Notes

- Scope: the stories of GEMBA-WALK — The Gemba Walk — a separate game-style client; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
