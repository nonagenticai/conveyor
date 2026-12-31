---
document: ARCH-PRELIM/architecture-design
version: 1
status: draft
project: ARCH-PRELIM
category: architecture-design
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: Preliminary–H
plateau: psa + hld
---

# ARCH-PRELIM — architecture design

## Context and boundary

ARCH-PRELIM delivers the Enterprise architecture design (ADM) capability C-02 (requirement RQ-02)
for the Preliminary-phase foundations: governance baseline (Design Board, contract chain, waiver
PDCA), maturity and skills, RCDA and architecture runway, harness skills and runtime agent wiring,
mandatory artefact metadata and ADM phase coverage gaps (live project `description`,
`projects.get`). The project owns no application-service, component, interface or data subject.

## Design decisions recorded in the live contracts

1. **Contract chain** — `request_for_architecture -> statement_of_architecture_work ->
   delivery_contract -> statement_of_intent`; `approve_contract_tx` writes a `trace_link`
   derives edge between contract ends and the approved body is immutable (contracts
   `01a2b151-c138-75b7-8c96-fa0fee57ac8e`, `01a2b151-f44d-7651-89b1-40d4f87680e6`).
2. **Compliance review** — `architecture.reviews_record` records exactly one of six levels
   (`irrelevant`, `consistent`, `compliant`, `conformant`, `fully_conformant`, `non_conformant`)
   by a reviewer distinct from the contract requester (`409 requester_is_reviewer`) under a
   standing `delegation_ref` (delivery contract `compliance_method.review`).
3. **Phase-G gate** — `assert_phase_g_tx` requires a live `delivery_contract`, its one compliance
   review, an active unexpired waiver when the level is `non_conformant` or `irrelevant`, and a
   live `statement_of_intent` (otherwise `409 architecture_soi_missing`) (delivery contract
   `compliance_method.phase_g_gate`; SoI `01a2b151-f44d-7651-89b1-40d4f87680e6` `phase_g_gate`).
4. **Waiver and PDCA calendar** — `architecture_review_calendar` (migration
   `0280_waiver_review_calendar.sql`) stores the stages `plan -> do -> check -> act` driven by
   `architecture.reviews_waive`, `architecture.waivers_renew` and `architecture.waivers_close`
   (delivery contract `compliance_method.pdca_calendar`).
5. **Model-backed typed artefacts** — an artefact binds a published model revision; create
   validation requires `r.status = 'published'` and `graph_hash == published content_hash`; a
   stale or draft binding is refused `422` without writing a row (`arch_model_artefacts.sh
   CU3.1`/`CU3.2`; `arch_phase_model_stale.sh PGST.1`).
6. **ADM phase gate** — `phase_progress` marks a phase cell evidenced only by the shared gate
   rule (`evaluate_phase_gate`), names the refusing phase in `next_required`, and a live delivery
   contract without an approved `implementation_migration_plan` is not-evidenced
   (`t9_adm_phase_gate.sh ADMP1.1`).
7. **Governance baseline** — the Design Board charter (prepared, live-pending), the four
   governance procedures PR-ARCH-11…14 and the waiver review calendar
   (`governance_followup.sh GOVP.1`).

## Typed artefact set

The live record carries 20 approved `architecture_artifact` rows across phases preliminary, a, d,
e, g and h (catalog 10, diagram 6, matrix 4; plateau psa 6, hld 14). All are `model_binding:
unbacked`, `contract_id: null`, and carry a published `document_id`. The ids and titles are in
`docs/plans/ARCH-PRELIM/artifact-register.md` §2. The companion model manifest
`docs/architecture/arch-prelim/manifest.json` holds 3 models and 6 artefacts.

## Delivery commitments (live delivery contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e`)

- Deliver the 14 canonical delivery units in waves 1–4: Wave 1 P-U1, C-U1, C-U2, C-U3; Wave 2
  C-U0, P-U2, C-U9, C-U4; Wave 3 C-U5, C-U7, C-U8, P-U3; Wave 4 C-U6, DU4.
- Execute the implementation and migration plan's evolution phases 0–4 (IMP-00…IMP-04).
- Run parallel programme tracks PT-1 (benefit baselines BL-01…BL-05) and PT-2 (compliance-review
  coverage, G-07).
- Track delivery through the plateau schedule: 7 programme plateaus and 17 tranche plateaus.

## Constraints

- Migrations are forward-only; API routes are unversioned; no local Rust compile — the compile
  verdict is `preflight.yml`/CI.
- Offline acceptance harnesses read committed source only; no network, no clock, no database.

## Closed state (2026-12-29)

The project closed on 2026-12-29: the Phase-G compliance review
`01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent) is recorded, the scope baseline
`01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` is approved (snapshot frozen), 6 work packages are
accepted and the closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` is approved; status
`closed`, version 6, `measured_status: built`. Work-package anchors #3871 and #3872 were
discharged. The draft preliminary SoAW `01a2b65a-bcfe-75d6-95a9-64e409ee9872` (version 1,
`draft`) remains a draft row. The re-probed receipt remains red on the programme-wide
standards-audit packages (product, artefact-standard 24, rework 9, gate, closed-on-red).

## Links

- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Statement of Architecture Work: `docs/plans/ARCH-PRELIM/statement-of-architecture-work.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
- Governance baseline: `docs/plans/architecture/preliminary/governance-baseline.md`
- Model manifest: `docs/architecture/arch-prelim/manifest.json`
