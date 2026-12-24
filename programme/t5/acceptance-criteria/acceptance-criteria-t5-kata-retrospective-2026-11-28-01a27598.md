---
document_id: "01a27598-1938-77a0-aee8-71529b63b1fd"
version: 1
title: "Acceptance Criteria — T5 Kata (retrospective, 2026-11-28)"
project: "T5"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:42:16.525087+00:00"
---

# Acceptance criteria

## Scenarios

```gherkin
@verify=t5-a1
Scenario: a kata opens only with an instrument and a recorded prediction
  Given a procedure change with a replayable flow
  When the coach opens a kata without an instrument, or with no prediction recorded first
  Then the open is refused and the prediction-before-measurement path is recorded

@verify=t5-a2
Scenario: a second open kata for the same signature is refused
  Given an open kata for a signature
  When another kata is opened for the same signature
  Then the second open is refused

@verify=t5-a3
Scenario: the measurement runs on the held-out split
  Given an opened kata with its instrument
  When the measurement runs
  Then it evaluates the test split and never the split the candidate was chosen on

@verify=t5-a4
Scenario: a regression reverts and a flat result adopts nothing
  Given a measured candidate
  When the candidate loses to the base, or is flat
  Then the measured regression restores the base version and the flat result adopts nothing

@verify=t5-a5
Scenario: the kata cannot approve its own adoption
  Given a kata whose actor proposes adoption
  When the adoption decision is requested
  Then the proposing actor cannot approve it

@verify=t5-a6
Scenario: a completed eval run pins the instrument it measured
  Given a completed eval run
  When the run is read back
  Then it names the digest of the instrument it measured (delivered at `8588c1edf`)

@verify=t5-a7
Scenario: a systemic kata opens under tenant kata
  Given a systemic kata
  When it is created
  Then it is created under tenant kata with its own policy (to create)

@verify=t5-a8
Scenario: a schema drift opens a kata with a contract-test instrument
  Given a 422 schema drift
  When the drift is recorded
  Then a kata opens with a contract-test instrument and a typed threshold (to create)
```
## Verify commands

A1-A5: `cargo test -p conveyor-actions --test kata_gets --test kata_open --test kata_measure --test kata_revert --test kata_adopt`. A6: `cargo test -p conveyor-actions --test eval_instrument_digest`. A7: `cargo test -p conveyor-actions --test kata_tenant` (to create). A8: `cargo test -p conveyor-actions --test kata_contract_instrument` (to create). The compile and lint verdict is the repository's preflight, not a local build.
## Results

| Criterion | Result | Date | Commit | Status |
|---|---|---|---|---|
| A1 | pass: prediction recorded before measurement (kata_gets); instrument-less open refused (kata_open) | 2026-11-25 | `7e617673` | met |
| A2 | pass: second open for a signature refused | 2026-11-25 | `7e617673` | met |
| A3 | pass: measured on the held-out split | 2026-11-25 | `7e617673` | met |
| A4 | pass: regression reverts, flat adopts nothing | 2026-11-25 | `7e617673` | met |
| A5 | pass: self-approval refused | 2026-11-25 | `7e617673` | met |
| A6 | pass: 6 passed / 0 failed at `28889b9ed` | 2026-11-28 | `8588c1edf` | met |
| A7 | not run: the test does not exist | 2026-11-28 | `ea03b188a` | not met, carried by #975 |
| A8 | not run: the test does not exist | 2026-11-28 | `ea03b188a` | not met, carried by #976 |
## Status

Delivered: A1-A5, on the evidence of the five kata test suites and migrations 0066/0067, and A6 at `8588c1edf` (#962, PR #978). Open: A7-A8, carried by #975 and #976. The project's acceptance against SPEC_V2 §12 is met on A1-A5; the programme's rework resolution is not, and the receipt's `T5-rework` check stays red until they land. The receipt is green only after the factory's closure gate (step 11) is decided.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #77 — T5 — Kata
  - #653 — data: T5 measures built — register the kata's tables, actions and module
  - #962 — fix(kata): T5's three code packages — the instrument digest, the kata tenant and the schema-drift instrument
  - #964 — programme: tranche 10 — S12 and T5 packs, readiness and both closure reviews
  - #975 — fix(kata): the kata tenant and its adoption gate — D45, D-T5-4 and D-T5-6
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b66-2f97-7169-a125-f49265ac8c8e.html`.
