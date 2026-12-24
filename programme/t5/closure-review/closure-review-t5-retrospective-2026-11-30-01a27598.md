---
document_id: "01a27598-32b9-7147-8bea-7fc3d8d44603"
version: 1
title: "Closure review — T5 (retrospective, 2026-11-30)"
project: "T5"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:42:23.511738+00:00"
---

# Closure Review — T5 Kata (retrospective, 2026-11-28)

## Outcome vs acceptance

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A1: a kata opens only with an instrument and a recorded prediction | `kata_gets.rs::the_prediction_is_recorded_before_the_measurement`; `kata_open.rs::a_kata_without_an_instrument_is_not_opened` | pass |
| A2: a second open kata for the same signature is refused | `kata_open.rs::a_second_kata_for_an_open_signature_is_refused` | pass |
| A3: the measurement runs on the held-out split | `kata_measure.rs::a_procedure_change_is_measured_on_the_held_out_split` | pass |
| A4: a regression reverts and a flat result adopts nothing | `kata_revert.rs::a_measured_regression_reverts_the_candidate`, `::a_flat_or_incomparable_result_adopts_nothing` | pass |
| A5: the kata cannot approve its own adoption | `kata_adopt.rs::the_kata_cannot_approve_its_own_adoption` | pass |
| A6: a completed eval run pins the instrument it measured | `eval_instrument_digest.rs::a_completed_run_pins_the_instrument_it_measured` | pass — delivered at `8588c1edf` (PR #978) |
| A7: a systemic kata opens under tenant kata | `kata_tenant` (to create) | not met — #975 |
| A8: a schema drift opens a kata with a contract-test instrument | `kata_contract_instrument` (to create) | not met — #976 |

The five delivered rows are the SPEC_V2 §12 acceptance; A6-A8 are the register's rework findings, not part of the delivered gate: A6 landed at `8588c1edf` (#962, PR #978), and A7-A8 remain open with #975 and #976 as their carriers.
## Evidence

The migrations 0066_kata.sql and 0067_kata_gate.sql; the `kata.*` action family and its store and domain modules; the five gate suites (kata_gets, kata_open, kata_measure, kata_revert, kata_adopt), plus kata_union and kata_benchmark; the merges 7e617673 (PR #636) and f8c82c68 (PR #654) in the closure review of 2026-11-25; and this pack's nine documents and seven artefacts at the pinned snapshot.
## Open items

The two P1 packages `v1-p119-1:T5` and `v1-w1b-3:T5` are open and carried by #976 and #975, with test-shaped definitions of done; `v1-p93-1:T5` landed at `8588c1edf` (#962, PR #978). The receipt's rework check stays red until they land, and the receipt's closure gate is the factory's step 11; the tranche-10 exit waits on both, plus the authorisation (S12's #965 has landed).
## Decision

Close the record on the delivered gate (A1-A5): the open findings are a tracked P1 residue rather than a re-opening. The receipt is green only once #975 and #976 land (the instrument digest landed at `8588c1edf`) and the factory's closure gate is decided by a distinct approver; the tranche authorisation remains the programme review's separate act, which this review does not claim.
