---
document: ARCH-PRELIM/delivery-contract
version: 1
status: draft
project: ARCH-PRELIM
category: delivery-contract
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: F
plateau: hld
---

# ARCH-PRELIM — delivery contract

## 1. Record and subject

**Live delivery contract:** `01a2b151-c138-75b7-8c96-fa0fee57ac8e`, kind `delivery_contract`,
phase `f`, version 2, status `live`, requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`,
approved 2026-12-26T07:47:42.396715Z by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from
the requester), approval id `01a2b151-ce88-7987-b7f9-120a99927ae0` (read 2026-12-28 via
`architecture.contracts_list`). Its subject is "Delivery Contract for the conveyor architecture
capability buildout after Phase F (Migration Planning)".

**Live project:** `development_projects` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` — `ARCH-PRELIM`,
`closed`, version 6, tranche 0, ADM phase `preliminary`, `measured_status: built`.

**Contract chain** (contract body): `request_for_architecture -> statement_of_architecture_work
-> delivery_contract -> statement_of_intent`; predecessor `statement_of_architecture_work`
(phase a, `01a2ab51-01d4-7076-9b2f-655f40470ccb`), successor `statement_of_intent` (phase g,
`01a2b151-f44d-7651-89b1-40d4f87680e6`); `approve_contract_tx` writes a `trace_link` derives
edge between contract ends and the approved body is immutable.

## 2. Delivery commitments (contract `delivery_commitments`)

1. Deliver the 14 canonical delivery units in waves 1–4: Wave 1 P-U1, C-U1, C-U2, C-U3; Wave 2
   C-U0, P-U2, C-U9, C-U4; Wave 3 C-U5, C-U7, C-U8, P-U3; Wave 4 C-U6, DU4.
2. Execute the implementation and migration plan's evolution phases 0–4 (IMP-00…IMP-04):
   authority and reconciliation; graph bridge and join schema; catalogue, model core and strategy
   join; conveyor's own model bindings and mirror; contract.
3. Run parallel programme tracks PT-1 (benefit baselines BL-01…BL-05) and PT-2 (compliance-review
   coverage, G-07) as governed programme work.
4. Track delivery through the plateau schedule: 7 programme plateaus (P-programme-2026,
   P-programme-D1-spine…D5-product, P-programme-TARGET) and 17 tranche plateaus
   (P-tranche-00…P-tranche-16).

## 3. Artefacts named by the contract

- `implementation_migration_plan` — catalog, phase f, plateau hld, mandatory; 26 prepared entries
  IMP-00…IMP-04, WAVE-1…WAVE-4, MIG-01…MIG-08, PL-01…PL-09.
- `business_capability_map` — the other Phase-F artefact named by `00-decisions/02` §4B.

## 4. Compliance method (contract `compliance_method`)

- **Review.** `architecture.reviews_record` records exactly one of the six levels (`irrelevant`,
  `consistent`, `compliant`, `conformant`, `fully_conformant`, `non_conformant`) by a reviewer
  distinct from the contract requester (`409 requester_is_reviewer`) under a standing
  `delegation_ref`. The live `delivery_contract` is the compliance-review subject.
- **Phase-G gate.** `assert_phase_g_tx` requires a live `delivery_contract`, its one compliance
  review, an active unexpired waiver when the level is `non_conformant` or `irrelevant`, and a
  live `statement_of_intent` (otherwise `409 architecture_soi_missing`).
- **Deviation.** A deviation is rejected, mitigated or waived for a defined period through
  `architecture_waiver` naming the accepting owner, reason, cost impact, risk impact and
  `reassessment_at`; a high or unknown risk needs an approved Architecture Board decision.
- **PDCA calendar.** `architecture_review_calendar` (migration
  `0280_waiver_review_calendar.sql`) stores the stages `plan -> do -> check -> act` driven by
  `architecture.reviews_waive`, `architecture.waivers_renew` and `architecture.waivers_close`.
- **Approval route.** A delivery contract is approved only against an approved Architecture Board
  decision about this contract; `architecture.contracts_approve` refuses the requester
  (`409 requester_is_approver`).

## 5. Compliance status (closed 2026-12-29)

The Phase-G compliance review `01a2bbb7-8237-7d5c-8594-82248cb1e536` is recorded against this
delivery contract (level consistent); the approved Board decision is
`01a2b151-ce88-7987-b7f9-120a99927ae0`. The scope baseline
`01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` is approved (snapshot frozen). The draft preliminary SoAW
`01a2b65a-bcfe-75d6-95a9-64e409ee9872` body records `compliance_gate.status: pending-baseline (A4)`
and remains a draft row.

## 6. Closed state

The project closed on 2026-12-29 through the closure gate
`01a2c0b2-0a47-725c-8c38-21c14ad281fe` (approved by the human approver) and `projects.close`
approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b`; status `closed`, version 6,
`measured_status: built`. The work-package anchors #3871 and #3872 were discharged (6 work
packages accepted; deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` accepted with demo credit
`01a2c09e-b1eb-7fbc-94e7-6192739b2fff`). The re-probed receipt remains red on the programme-wide
standards-audit packages (product, artefact-standard 24, rework 9, gate, closed-on-red).

## Links

- Statement of Architecture Work: `docs/plans/ARCH-PRELIM/statement-of-architecture-work.md`
- Compliance review: `docs/plans/ARCH-PRELIM/compliance-review.md`
- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Governance baseline: `docs/plans/architecture/preliminary/governance-baseline.md`
