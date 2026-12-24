---
document_id: "01a27597-d0ff-7484-b4a3-0e7c6fd1b3a0"
version: 1
title: "User Stories — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:41:57.437722+00:00"
---

# User stories

## Personas

The tenant user works the board, the cockpit and the authoring screens; the approver decides in the cockpit and sees who decided and through which channel; the eval pilot signs off on the eval screens; the operations user reads the admin and audit screens; the cutover owner runs the same suite against the deployed app.
## Stories

As a tenant user, I want a board that pages rather than hides its tail, so that a large programme stays workable. As an approver, I want each decision to show its decider kind and channel, so that an agent's decision is distinguishable from a person's. As an eval pilot, I want the input and grading reviews as full screens over one approval primitive, so that the number is trusted. As an operations user, I want the registry, its schema and the audit trail on one admin screen, so that the platform is inspectable.
## Scenarios

```gherkin
@verify=s12-us-1
Scenario: the board's keyboard and pointer moves survive a reload
  Given the seeded board has more cards than one page
  When a card is moved with the keyboard and with the pointer
  Then the move is stored and survives a reload (board.spec.ts)

@verify=s12-us-2
Scenario: the cockpit shows who decided and through which channel
  Given a decided approval recorded as a rule decision
  When the cockpit renders the decision
  Then it shows decided_by_kind and via.channel (cockpit.spec.ts)

@verify=s12-us-3
Scenario: the eval sign-off screen shows every input and the pilot's grades
  Given a completed eval run with graded cases
  When the eval pilot opens the sign-off screen
  Then every input and grade is rendered (eval-signoff.spec.ts)

@verify=s12-us-4
Scenario: the eval report derives its numbers from the run's result rows
  Given a completed run with seeded case results
  When the report renders
  Then its tiles equal the rows the run returned (eval-report.spec.ts)

@verify=s12-us-5
Scenario: a search with nothing typed explains itself
  Given the search screen with an empty query
  When the user submits without typing
  Then the screen explains the empty query rather than sending one (search.spec.ts)
```
## Verify

Each scenario names its spec in `apps/web/e2e/` and carries a `@verify` id. Every declared screen spec now asserts its empty, error or rendered-refusal and happy states: #965 added the missing halves at `9ef678e0f` across board, prompt-audit, eval-audit, the six specs missing an empty state, the two missing a rendered refusal, and screen 16's new `eval-run.spec.ts`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #6 — S12 — finish the UI: remaining screens and measurement
  - #26 — S12: measurement UI — eval report, paging, benchmark arms
  - #27 — S12: eval report and sign-off screens with their specs
  - #28 — S12: hillclimb and inference-usage screens with their specs
  - #32 — publish the SPEC_V2 studio design pack at conveyor.nonagentic.ai/design
  - … and 13 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b59-476e-733a-8ffe-cde4d9189df6.html`.

## Notes

- Scope: the stories of S12 — UI build-out; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
