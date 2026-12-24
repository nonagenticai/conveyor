---
document_id: "01a2757c-f857-748f-a86c-c66c56d78b5f"
version: 1
title: "Inception Analysis — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)"
project: "T10"
unit: "T10"
category: "inception-analysis"
published_at: "2026-12-14T17:03:19.653660+00:00"
---

# Inception Analysis — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `closed` at version 13, track `v2`, ADM phase `G`, plateau `capability`, tranche 4. Ten capabilities across the cadence, demo, retro, tranche and benefit functions; seven live and three partial on recorded findings. The v4 audit derives 26 open packages: backlog_refinement_missing, pi_cadence_missing, std-delivery-acceptance-criteria-t10, std-delivery-definition-of-done-t10, std-delivery-definition-of-ready-t10, std-delivery-user-stories-t10, std-pmp-project-registers-t10, std-togaf-architecture-artifact-instance-01a20287-be6f-76c8-8024-2bf280f120e7, std-togaf-architecture-artifact-instance-01a20287-ef55-75a2-9520-b7cb2b48958a, std-togaf-architecture-artifact-instance-01a20288-20d5-713d-ac36-3f02673fdb32, std-togaf-architecture-artifact-instance-01a20288-525a-714d-98bc-69c7a43b3c86, std-togaf-architecture-artifact-instance-01a20288-849f-713b-890d-abd4806f8761, std-togaf-architecture-artifact-instance-01a20288-bb35-78b7-a45c-d75d52ff609a, std-togaf-architecture-artifact-instance-01a20288-ed42-7aec-b41d-800371d6d732.

## Reuse sources

- docs/SPEC_V2.md §8.2 (SAFe as the programme cadence) and §8.3 (MSP as the programme definition and benefits realization); §12 T10 row for the gate. - T1 plan spine: wbs_node, project_baseline, project_register_item, project_dependency, shared_config and cadence; programme_tranche, benefit_profile and benefit_link per §12 T1. - T3 PM job: charter, WBS, baseline, staffing, gate routing and closure per §12 T3, and the P0 programme record set. - The tranche-4 PI plan, PI objectives and SAFe cadence output . - The project's recorded artefact entries, which carry the named test functions; acceptance/programme/T10.toml; and the existing live contracts 01a20287-696c-76a4-a2db-28c6092b5813 and 01a20289-2b08-7ea3-96f6-b2ac928a7be4.

## Build vs reuse

Out of scope: the decision ladder (T2), the plan-spine baseline contract (T1), the coach card (T4) except the retro card, metrics and metering (T11), the one-organisation-loop acceptance (T12), and T19's meeting types, whose binding to the board and cadence §12 records as a follow-up integration unit. T10 must not create a second plan store, a second card store or a stored WSJF score; it reuses T1's wbs_node, project_baseline and shared_config, and S05's card table. Benefit realization happens only through a measured benefit_transition, never through a free-text status. The Phase-G review records the level `consistent` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- T10-R-01: The tranche-4 exit review is absent, so the tranche is reconciled unauthorised — Tranche reconciliation records authorised:false with review_missing and projects_closed_before_authorisation; the exit criteria — every tranche-4 project accepted with published evidence, and a recorded continue, pause or stop — are unmet. The T10 re-close is decided on acceptance/programme/T10.toml and is not blocked by the exit, so this is a programme-level risk carried open rather than a blocker on this project's closure.
- T10-R-02: No benefit can claim realization while no benefit transition has been measured — The seven benefit profiles are baselined, but benefit_transitions is empty and no post-transition measurement is recorded. Clause 5's refusal path is proved by benefit_transition.rs, yet the record stores timestamps plus free-form evidence with no typed baseline and post value pair (v1-p83-2), and benefit ownership is a free-text role rather than a job key (v1-p83-3).
