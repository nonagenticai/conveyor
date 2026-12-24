---
document_id: "01a2758b-4deb-70df-9dee-e9249d35af78"
version: 1
title: "User stories — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:38:50.991420+00:00"
---

# User stories — T4 Kanban coach (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation and the exit criteria that name T4 (engagement: decide); SRO — accountable for the coach capability and the tranche outcome (engagement: accountable); Programme architect (conveyor-e2e) — owns the coach slice, the Phase A–D set and this retrospective pack (engagement: responsible); Architecture Board (conveyor-architecture-board) — approves the seven artefacts and the delivery contract (engagement: approve); conveyor-approver — recorded the live Phase-G review 01a2028e-a1be-779d-a762-8d118fc2ec0b at level non_conformant (engagement: review). The live row is `closed` at version 12; the instrument each story is proved through is `acceptance/programme/T4.toml`.

## Stories

- As the Sponsoring group, I want one coach card per interruption carrying one triage, removing the driver: an interruption is opaque to the board.
- As the SRO, I want a closed remedy set selected by the computed step, removing the driver: a model that chooses remedies is unbound.
- As the Programme architect (conveyor-e2e), I want a per-signature window with escalation, removing the driver: repeating faults flood the board.
- As the Architecture Board (conveyor-architecture-board), I want a depth cap that settles at one card, removing the driver: coach runs can recurse.
- As the conveyor-approver, I want one measured kata per systemic class, removing the driver: systemic faults recur without learning.
- As the Board users, I want an append-only remedy record, removing the driver: remedy history is editable.
- As the Runtime operators, I want a retrospective that records rather than hides, removing the driver: the governance record is red at the snapshot.

## Scenarios

S1 R1 one interruption produces exactly one coach card, one triage and at most one remedy — acceptance: an_interruption_yields_one_coach_card_one_triage_and_one_remedy; the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy.
S2 R2 both class vocabularies are closed and a foreign term is refused before any write — acceptance: a_duplicate_remedy_is_refused; the closed-set validation in crates/actions/src/coach.rs.
S3 R3 a repeat signature inside its window escalates instead of opening a second card — acceptance: a_repeat_signature_escalates_instead_of_a_second_card.
S4 R4 an escalated signature is never retried — acceptance: an_escalated_signature_is_not_retried.
S5 R5 no coach card about a coach card (the depth cap) — acceptance: a_failed_coach_run_never_opens_a_coach_card; a_nested_coach_run_is_refused; a_coach_card_cannot_be_created_through_the_public_path; the_coach_chain_settles_at_one_card.
S6 R6 a systemic class opens one measured kata; without a pinned instrument it escalates; a transient class opens none — acceptance: a_systemic_class_opens_one_measured_kata; a_systemic_class_without_a_pinned_instrument_escalates; a_transient_class_opens_no_kata.
S7 R7 the remedy is applied before it is recorded, in one transaction — acceptance: the remedy path in crates/actions/src/coach.rs; a_duplicate_remedy_is_refused.
S8 R8 below the confidence floor the coach asks instead of acting — acceptance: policy_tx and remedy_for in crates/actions/src/coach.rs; DEFAULT_CONFIDENCE_FLOOR.
S9 R9 the gate is executable and its evidence is sha-bound — acceptance: --self-test asserts every clause and test is mapped; --run writes the evidence; --check validates it against HEAD.
S10 R10 remedy history cannot be edited by the runtime — acceptance: the grants in scripts/grants-runtime.sql and the store contract in crates/store/src/coach.rs.
 The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata

## Verify

`python3 scripts/verify-project.py --project T4 --snapshot <snap>/data` runs the 18 gate checks; `docs/evidence/rework/T4.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T4`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #75 — T4 — Kanban coach
  - #179 — engine: err.card must not coach a coach — cap the recursion and skip closed projects
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
  - #1339 — record: S05 — the 2 open rework packages as one project work package
  - #1343 — record: T18 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a2240f-541c-7552-a127-8749f4b53b19.html`.

## Notes

- Scope: the stories of T4 — Kanban coach; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
