---
document_id: "01a2758c-0d81-76b7-bbf9-e482c6236781"
version: 1
title: "User stories — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)"
project: "T10"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:36:15.888536+00:00"
---

# User stories — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation, the tranche exit and the benefit decision (engagement: decide); SRO / BCM — accountable for the tranche exit and for benefit ownership resolving to a job (engagement: accountable); Architecture Board — conformance of the seven A–D artefacts, the charter and the delivery contract (engagement: approve); ART and board operator — runs the PI, accepts the materialised cards and the demo (engagement: consult); Product owner — owns the backlog and its refinement; needs the WSJF inputs and stale-row flags (engagement: consult). The live row is `closed` at version 13; the instrument each story is proved through is `acceptance/programme/T10.toml`.

## Stories

- As the Sponsoring group, I want wSJF is computed from four typed inputs and never stored, removing the driver: plans are ordered by opinion.
- As the SRO / BCM, I want materialisation respects WIP, removing the driver: a PI materialises past capacity.
- As the Architecture Board, I want a zero job size is refused, removing the driver: a zero divisor reaches the score.
- As the ART and board operator, I want backlog refinement flags them and clears the flag on rescore, removing the driver: the backlog carries unscored and aged rows.
- As the Product owner, I want an approved plan gates materialisation, removing the driver: a PI materialises before its plan is approved.
- As the Project managers, I want the cadence tick is idempotent, removing the driver: a repeated tick duplicates cards.
- As the Benefit owner (BCM job), I want the demo credit needs typed evidence, removing the driver: a deliverable demos with no evidence.
- As the Delivery teams, I want every retro finding becomes a lesson, removing the driver: a retro closes with findings untaught.

## Scenarios

S1 R1 PI planning materialises cards from the backlog by WSJF within WIP — acceptance: programme_cadence.rs::wsjf_is_computed_not_stored (line 179) and ::materialisation_respects_wip_slots (line 215), with cadence_jobs.rs::pi_tick_is_idempotent (line 153), prove a project backlog. NOT PROVED for the programme's standing backlog — v1-p82-5 pins the query to one project_id.
S2 R2 A deliverable without evidence cannot demo — acceptance: demo_gate.rs::a_credit_needs_typed_evidence (line 94) refuses an open deliverable, an empty evidence array and a blank string; demo_credit.rs (lines 154 and 168) refuses a missing cadence and an unaccepted deliverable.
S3 R3 Retro produces lessons — acceptance: retro.rs::every_finding_becomes_a_lesson (line 156) and ::retro_cannot_close_without_lessons (line 190). GAP — v1-p82-6: a lesson needs no evidence and a systemic retro finding emits no kata candidate.
S4 R4 An end-of-tranche review with no baselines, benefit status or risk evidence is refused — acceptance: UNPROVED — tranche_review.rs::a_review_without_evidence_is_refused (line 208) refuses missing keys, but v1-p83-1 shows free-text placeholders satisfy the check and the seed authorises tranches with no review; v1-p83-4 shows baseline_ref is nullable and an unapproved baseline satisfies the existence check.
S5 R5 A transition that never measured its baseline cannot report the benefit realized — acceptance: benefit_transition.rs::a_missing_baseline_cannot_claim_realization (line 194) refuses a post-only patch; ::a_measured_baseline_enables_realization (line 161) proves the measured path. GAP — v1-p83-2: the claim compares no typed values.
S6 R6 An approved plan gates materialisation and still respects WIP — acceptance: pi_plan_approval.rs::a_pending_plan_materialises_nothing (line 249), ::a_rejected_plan_materialises_nothing (line 274), ::an_approved_plan_materialises_exactly_once (line 297), ::an_approved_plan_still_respects_the_wip_limit (line 338) and ::a_service_decision_cannot_approve_a_plan (line 363).
S7 R7 The PI has a cadence row and a backlog-refinement row — acceptance: programme_cadence.rs proves the cadence state machine (::an_illegal_cadence_jump_is_refused, line 302; ::the_cadence_states_move_only_along_the_table, line 386); refinement.rs lines 114 and 152 prove the refinement pass and its flags.
S8 R8 Every WBS deliverable carries the four typed inputs and a positive job size — acceptance: programme_cadence.rs::wsjf_is_computed_not_stored (line 179) and ::a_zero_job_size_is_refused (line 249); the manifest check T10-wsjf reads the same four columns.
S9 R9 Every accepted deliverable has a credit carrying its typed evidence — acceptance: demo_gate.rs::a_credit_needs_typed_evidence (line 94) stores the typed refs and returns them; the manifest check T10-demo-credits reads the credit.
S10 R10 Benefit and programme ownership resolve to jobs and closure requires the approved review and realization plan — acceptance: OPEN — v1-p83-3 (free-text owners), v1-p83-5 (programmes.update closes without a review or plan) and v1-p83-6 (closure requires only the scope baseline; schedule, cost and registers are not gated).
 The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: PI planning materialises cards from the backlog by WSJF within WIP; a deliverable without evidence cannot demo; retro produces lessons; an end-of-tranche review with no baselines, benefit status or risk evidence is refused; a transition that never measured its baseline cannot report the benefit realized

## Verify

`python3 scripts/verify-project.py --project T10 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T10.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T10`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #82 — T10 — SAFe cadence and MSP tranches
  - #502 — benefits: a realized status needs a measured transition
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
- This document's published page: `docs/design/docs/output-01a223f7-9a67-747d-8439-9bea370a2df1.html`.

## Notes

- Scope: the stories of T10 — SAFe cadence and MSP tranches; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
