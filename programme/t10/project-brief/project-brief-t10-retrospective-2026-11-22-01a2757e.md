---
document_id: "01a2757e-6a04-7614-b1c8-a85cbb046f93"
version: 1
title: "Project Brief — T10 (retrospective, 2026-11-22)"
project: "T10"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:04:50.632848+00:00"
---

# Project brief — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-24)

## Outcome

T10 is the conveyor's SAFe cadence and MSP tranche slice: PI planning that materialises cards from the backlog by computed WSJF within WIP, a system demo that cannot credit a deliverable without typed evidence, an inspect-and-adapt cycle that cannot close with an untaught finding, an end-of-tranche review that must cite baselines, benefit status and risk evidence, and a benefit transition that cannot report realization without a measured baseline. The register records the project as built and closed at version 15, created 2026-11-12T14:46:02Z and updated 2026-11-24T17:04:34Z, with meta adm_phase G, plateau capability, track v2, tranche 4, viability rework, measured_status built, plan_status draft, expected outputs project-brief and evidence, and both linked issues #82 and #502 closed. This retrospective reconstructs the lifecycle record — charter, seven Phase A–D artefacts, Statement of Architecture Work, delivery contract, WBS deliverable and Phase-G review — around that closure and re-closes the project on 2026-11-24 against acceptance/programme/T10.toml; it does not claim a contemporaneous gate run.

## Boundary

Out of scope: the decision ladder (T2), the plan-spine baseline contract (T1), the coach card (T4) except the retro card, metrics and metering (T11), the one-organisation-loop acceptance (T12), and T19's meeting types, whose binding to the board and cadence §12 records as a follow-up integration unit. T10 must not create a second plan store, a second card store or a stored WSJF score; it reuses T1's wbs_node, project_baseline and shared_config, and S05's card table. Benefit realization happens only through a measured benefit_transition, never through a free-text status.

## Reuse sources

- docs/SPEC_V2.md §8.2 (SAFe as the programme cadence) and §8.3 (MSP as the programme definition and benefits realization); §12 T10 row for the gate. - T1 plan spine: wbs_node, project_baseline, project_register_item, project_dependency, shared_config and cadence; programme_tranche, benefit_profile and benefit_link per §12 T1. - T3 PM job: charter, WBS, baseline, staffing, gate routing and closure per §12 T3, and the P0 programme record set. - The tranche-4 PI plan, PI objectives and SAFe cadence output . - The project's recorded artefact entries, which carry the named test functions; acceptance/programme/T10.toml; and the existing live contracts 01a20287-696c-76a4-a2db-28c6092b5813 and 01a20289-2b08-7ea3-96f6-b2ac928a7be4.

## Inception units

The inception record is the tranche-4 PI plan and its refinement, not a separate analysis document. The refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records T10 at 22 open packages (0 P0, 3 P1, 19 P2) and reorders T9 and T10 first by an ART decision over the computed WSJF score. The project has one accepted WBS deliverable, 01a20289-78c8-70b5-98ce-784f39be9408, whose demo credit 01a202a2-01a5-7669-987b-ebd8230e63d8 carries acceptance/programme/T10.toml, docs/evidence/rework/T10.json and docs/evidence/rework/T10/acts.md. Issues #82 and #502 are closed; no contemporaneous charter, Statement of Architecture Work, delivery contract, Phase A–D artefact body or Phase-G review existed before the retrospective passes.

## Dependencies

- blocked-by: T1 — the plan spine, whose wbs_node, project_baseline, project_register_item and shared_config T10 reads and never duplicates. - blocked-by: T3 — the PM job that owns charter, WBS, baseline, gate routing and closure. - blocked-by: P0 — the programme record set; the accepted P0 exception U3-EXC-T10 (01a1fbad-6dd5-75d9-83dc-c490d72c7375) records the out-of-sequence closure. - blocked-by: tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce, version 2, state authorised), authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb with decision continue. - blocks: T12's one-organisation-loop acceptance, which consumes a baselined and measured benefit; T18's programme destination; and §12's follow-up integration of the cadence with T19's meeting types.

## Acceptance

The acceptance instrument is acceptance/programme/T10.toml, whose P0 checks are T10-project, T10-baseline, T10-charter, T10-closure-outputs, T10-contract, T10-review, T10-closure-gate, T10-waivers, T10-pi-cadence, T10-pi-plan, T10-pi-objectives, T10-wsjf, T10-demo-credits, T10-product and T10-rework, with T10-lessons and T10-artefact-standard at P1. The gate itself is the SPEC_V2 §12 T10 text. Clause 1 is proved for a project backlog by programme_cadence.rs::wsjf_is_computed_not_stored and ::materialisation_respects_wip_slots with cadence_jobs.rs::pi_tick_is_idempotent, but not for the programme's standing backlog (v1-p82-5). Clause 2 is proved by demo_gate.rs::a_credit_needs_typed_evidence. Clause 3 is proved by retro.rs::retro_cannot_close_without_lessons and ::every_finding_becomes_a_lesson, with v1-p82-6. Clause 4 is unproved because the tranche-review check is presence-only (v1-p83-1) and the baseline is not gated (v1-p83-4). Clause 5 is proved by benefit_transition.rs::a_missing_baseline_cannot_claim_realization with the untyped-value gap v1-p83-2. The Phase-G review this pack records is consistent: the lifecycle set exists and the prior contract reviews recorded compliant, but clause 4 is unproved and clause 1 is partial, so the record does not support compliant or higher.

## Capabilities

Computed WSJF; WIP-bounded materialisation; approved-plan-only materialisation; idempotent PI tick; backlog refinement; the demo evidence gate; and retro lessons are live. Tranche review evidence is partial: the review refuses missing keys but accepts free-text placeholders and does not gate the baseline. Benefit realisation is partial: the baseline gate is proved but the transition stores no typed baseline and post value pair, and ownership is free text. MSP programme governance is partial: the programme backlog is pinned to one project, lessons need no evidence, closure bypasses the review, and closure reads only the scope baseline. The WBS deliverable is accepted; the demo credit and PI documents exist; the eight findings and the absent tranche-4 exit review are the open record.

## Plan

Held to docs/SPEC_V2.md §12 (T10) and the §8.2–§8.3 design; the plan frontmatter is draft while the project meta records measured_status built. Tranche 4 is declared authorised, but reconciliation records authorised:false with review_missing and projects_closed_before_authorisation, so the tranche-4 exit criteria are unmet and its review is absent. The tranche-4 cadences are PI 01a202a1-dbb9-7e49-b64a-cf97c3fab095 (awaiting_approval), demo 01a202a1-f4ee-7acc-8e57-50ac6f0417fd (materialised), retro 01a202a2-0e3f-75be-9f2b-c572ddcdfce9 (planned) and refinement 01a202a2-2705-7392-a2d1-03ca2b3a174e (planned). The approved scope baseline 01a20289-7be3-7e47-afe0-f6b1f82f1892 froze the deliverable at 8/7/8/8; the refinement records 10/13/10/8, and this rework's deliverable carries the refined inputs. This pass publishes the lifecycle set and re-closes the project on 2026-11-24 on the acceptance instrument, carrying the open findings into the closure review rather than hiding them.
