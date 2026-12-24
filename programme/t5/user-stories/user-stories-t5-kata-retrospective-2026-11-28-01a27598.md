---
document_id: "01a27598-1b36-751f-a1f0-826ddd661c76"
version: 1
title: "User Stories — T5 Kata (retrospective, 2026-11-28)"
project: "T5"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:42:21.787439+00:00"
---

# User stories

## Personas

The coach seat opens and measures a kata; the kata owner sets the prediction and the instrument; the adoption approver is a person distinct from the kata's actor and alone decides keep or revert; the programme owner reads the closure review; the instrument owner (S16-S20) supplies the eval or benchmark version the measurement runs on.
## Stories

As a coach, I want to open a kata only when there is a replayable flow and a recorded prediction, so that an unmeasurable guess never becomes work. As a kata owner, I want a candidate measured on the held-out split, so that the verdict is not fitted to the data it was chosen on. As an adoption approver, I want a keep-or-revert decision recorded against the measured baseline, so that a regression restores the base version. As a programme owner, I want the kata's outcome, measurement and decision in one audited record, so that the closure review reads evidence rather than a claim.
## Scenarios

```gherkin
@verify=t5-a1
Scenario: a kata opens only with an instrument and a recorded prediction
  Given a procedure change with a replayable flow
  When the coach opens a kata without an instrument, or with no prediction recorded first
  Then the open is refused and the prediction-before-measurement path is recorded (kata_open.rs, kata_gets.rs)

@verify=t5-a2
Scenario: a second open kata for the same signature is refused
  Given an open kata for a signature
  When another kata is opened for the same signature
  Then the second open is refused (kata_open.rs)

@verify=t5-a3
Scenario: the measurement runs on the held-out split
  Given an opened kata with its instrument
  When the measurement runs
  Then it evaluates the test split and never the split the candidate was chosen on (kata_measure.rs)

@verify=t5-a4
Scenario: a regression reverts and a flat result adopts nothing
  Given a measured candidate
  When the candidate loses to the base, or is flat
  Then the measured regression restores the base version and the flat result adopts nothing (kata_revert.rs)

@verify=t5-a5
Scenario: the kata cannot approve its own adoption
  Given a kata whose actor proposes adoption
  When the adoption decision is requested
  Then the proposing actor cannot approve it (kata_adopt.rs)

@verify=t5-a6
Scenario: a completed eval run pins the instrument it measured
  Given a completed eval run
  When the run is read back
  Then it names the digest of the instrument it measured (eval_instrument_digest.rs, delivered at `8588c1edf`)

@verify=t5-a7
Scenario: a systemic kata opens under tenant kata
  Given a systemic kata
  When it is created
  Then it is created under tenant kata with its own policy (kata_tenant.rs, to create)

@verify=t5-a8
Scenario: a schema drift opens a kata with a contract-test instrument
  Given a 422 schema drift
  When the drift is recorded
  Then a kata opens with a contract-test instrument and a typed threshold (kata_contract_instrument.rs, to create)
```
## Verify

Each scenario names its integration test in `crates/actions/tests/`. The five delivered tests exist at the baseline and are named in the acceptance-criteria document; A6's test is delivered at `8588c1edf` (#962); the two carried by #975 and #976 are marked to create there. A story whose scenario has no test is a gap the acceptance document records, not a completed story.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #77 — T5 — Kata
  - #653 — data: T5 measures built — register the kata's tables, actions and module
  - #962 — fix(kata): T5's three code packages — the instrument digest, the kata tenant and the schema-drift instrument
  - #964 — programme: tranche 10 — S12 and T5 packs, readiness and both closure reviews
  - #975 — fix(kata): the kata tenant and its adoption gate — D45, D-T5-4 and D-T5-6
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b66-0f03-7136-9ade-69a68eefd1cd.html`.

## Notes

- Scope: the stories of T5 — Kata; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
