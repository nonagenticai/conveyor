---
document_id: "01a275aa-a57d-77af-a4a7-d815dfdd2e54"
version: 1
title: "Delivery Contract — SAFe cadence and MSP tranches"
project: "T10"
unit: "artefact:T10:delivery-contract:85d8ec0d98e9a65d"
category: "delivery-contract"
published_at: "2026-12-14T17:51:04.913355+00:00"
---

# Delivery Contract — SAFe cadence and MSP tranches

## Commitments

The live record carries no commitments field on the delivery contract body: the contract's commitment list is recorded as an explicit absence rather than a statement of commitments. The only contract record supplied for this unit is the approval row `01a20289-44a3-7f2b-b741-b502fe86eef3` (status `approved`), approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-22T09:14:45.589216+00:00` and requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`. A compliance field is recorded for the contract, but it is treated under the Compliance method section below and does not supply a commitment list. Because no commitments field exists on the contract body, this section does not infer or paraphrase commitments that the record does not state; the absence stands as the recorded fact, and the approved contract is known here by its approval event, which is detailed under Approval.

## Compliance method

The contract_field record for `compliance`, made against contract `01a20289-2b08-7ea3-96f6-b2ac928a7be4` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full.

> T10 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 is proved for a project backlog by `crates/store/tests/programme_cadence.rs::wsjf_is_computed_not_stored` (line 179) and `::materialisation_respects_wip_slots` (line 215), with `crates/actions/tests/pi_plan_approval.rs::an_approved_plan_materialises_exactly_once` (line 297) and `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` (line 153); it is not proved for the programme's standing backlog (v1-p82-5). Clause 2 is proved by `crates/store/tests/demo_gate.rs::a_credit_needs_typed_evidence` (line 94) with `crates/actions/tests/demo_credit.rs` (lines 154 and 168). Clause 3 is proved by `crates/store/tests/retro.rs::retro_cannot_close_without_lessons` (line 190) and `::every_finding_becomes_a_lesson` (line 156), with the evidence gap v1-p82-6. Clause 4 has a named passing test, `crates/store/tests/tranche_review.rs::a_review_without_evidence_is_refused` (line 208), but it is unproved at HEAD: v1-p83-1 shows the three evidence keys accept free-text placeholders and the seed authorises tranches with no review, and v1-p83-4 shows the baseline is not gated. Clause 5 is proved by `crates/store/tests/benefit_transition.rs::a_missing_baseline_cannot_claim_realization` (line 194) and `::a_measured_baseline_enables_realization` (line 161), with the measurement-value gap v1-p83-2. The batch admitted eight findings — v1-p83-1 to v1-p83-5 (P1), v1-p83-6 (P2), v1-p82-5 (P2) and v1-p82-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T10.toml`.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a20289-2b08-7ea3-96f6-b2ac928a7be4",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: T10 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 is proved for a project backlog by `crates/store/tests/programme_cadence.rs::wsjf_is_computed_not_stored` (line 179) and `::materialisation_respects_wip_slots` (line 215), with `crates/actions/tests/pi_plan_approval.rs::an_approved_plan_materialises_exactly_once` (line 297) and `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` (line 153); it is not proved for the programme's standing backlog (v1-p82-5). Clause 2 is proved by `crates/store/tests/demo_gate.rs::a_credit_needs_typed_evidence` (line 94) with `crates/actions/tests/demo_credit.rs` (lines 154 and 168). Clause 3 is proved by `crates/store/tests/retro.rs::retro_cannot_close_without_lessons` (line 190) and `::every_finding_becomes_a_lesson` (line 156), with the evidence gap v1-p82-6. Clause 4 has a named passing test, `crates/store/tests/tranche_review.rs::a_review_without_evidence_is_refused` (line 208), but it is unproved at HEAD: v1-p83-1 shows the three evidence keys accept free-text placeholders and the seed authorises tranches with no review, and v1-p83-4 shows the baseline is not gated. Clause 5 is proved by `crates/store/tests/benefit_transition.rs::a_missing_baseline_cannot_claim_realization` (line 194) and `::a_measured_baseline_enables_realization` (line 161), with the measurement-value gap v1-p83-2. The batch admitted eight findings \u2014 v1-p83-1 to v1-p83-5 (P1), v1-p83-6 (P2), v1-p82-5 (P2) and v1-p82-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T10.toml`.",
      "value": "T10 is assessed clause by clause against the SPEC_V2 section 12 gate. Clause 1 is proved for a project backlog by `crates/store/tests/programme_cadence.rs::wsjf_is_computed_not_stored` (line 179) and `::materialisation_respects_wip_slots` (line 215), with `crates/actions/tests/pi_plan_approval.rs::an_approved_plan_materialises_exactly_once` (line 297) and `apps/server/tests/cadence_jobs.rs::pi_tick_is_idempotent` (line 153); it is not proved for the programme's standing backlog (v1-p82-5). Clause 2 is proved by `crates/store/tests/demo_gate.rs::a_credit_needs_typed_evidence` (line 94) with `crates/actions/tests/demo_credit.rs` (lines 154 and 168). Clause 3 is proved by `crates/store/tests/retro.rs::retro_cannot_close_without_lessons` (line 190) and `::every_finding_becomes_a_lesson` (line 156), with the evidence gap v1-p82-6. Clause 4 has a named passing test, `crates/store/tests/tranche_review.rs::a_review_without_evidence_is_refused` (line 208), but it is unproved at HEAD: v1-p83-1 shows the three evidence keys accept free-text placeholders and the seed authorises tranches with no review, and v1-p83-4 shows the baseline is not gated. Clause 5 is proved by `crates/store/tests/benefit_transition.rs::a_missing_baseline_cannot_claim_realization` (line 194) and `::a_measured_baseline_enables_realization` (line 161), with the measurement-value gap v1-p83-2. The batch admitted eight findings \u2014 v1-p83-1 to v1-p83-5 (P1), v1-p83-6 (P2), v1-p82-5 (P2) and v1-p82-6 (P2). The compliance level is non_conformant; no finding is P0, so the manifest's product gate does not reopen the register's `closed` status. The rework's acceptance instrument is `acceptance/programme/T10.toml`."
    }
  ],
  "source": "computed:contract_field"
}
```

## Approval

The approval is recorded on row `01a20289-44a3-7f2b-b741-b502fe86eef3` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-22T09:14:45.589216+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The record contains no delivery contract body row for this unit beyond the approval row above, so the approval event is the whole of what the record carries for the contract; no delegate, manifest or acceptance date is stated for it here.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-22T09:14:45.589216+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a20289-44a3-7f2b-b741-b502fe86eef3",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a20289-44a3-7f2b-b741-b502fe86eef3 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```
