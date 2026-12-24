---
document_id: "01a2759b-8902-74a8-b9f9-5899024dc217"
version: 1
title: "Project dossier — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1485)"
project: "S03"
unit: "S03"
category: "project-dossier"
published_at: "2026-12-14T17:46:58.541145+00:00"
---

# Project dossier — S03

Domain and schema — aggregates, state machines, baseline domain migration. Status: closed; track: v1; tranche: 2; programme: `01a1d039-0d24-7d16-ae52-4841e96ccfac`.

## Why

- Decision: S03 (Domain and schema — aggregates, state machines, baseline domain migration) is closed. The recorded close reason: S03 closes after the tranche-2 rework: its acceptance, closure review and declared outputs are proven at the closing head; resumed under the owner's published delegation of 2026-11-22. The delivery was contracted in `01a23cf7-af02-707d-a640-03a588d3e851`, `01a23f92-c9de-735b-bf88-a78d55b2ccb4`, `01a23cf7-5fa4-7649-8306-211723d37c98`; Phase-G review(s): `01a20066-3107-7b16-8835-6b6cd2aa8c84` (compliant).
- Alternative considered: reopen — the retrospective MSP/TOGAF/SAFe rework of tranche 2 (#526)
- Alternative considered: viability verdict — rework
- Evidence: contract `01a23cf7-af02-707d-a640-03a588d3e851` — Statement of Architecture Work — S03 Domain and schema (retrospective, 2026-11-21)
- Evidence: contract `01a23f92-c9de-735b-bf88-a78d55b2ccb4` — Statement of Intent — S03
- Evidence: contract `01a23cf7-5fa4-7649-8306-211723d37c98` — Delivery contract — S03 Domain and schema (retrospective, 2026-11-21)
- Evidence: compliance_review `01a20066-3107-7b16-8835-6b6cd2aa8c84` — 
- Evidence: document `01a1e686-d031-739d-ac30-9c0d4d8edffb` — Evidence — S03 Domain and schema — aggregates, state machines, baseline domain migration
- Source: composed from the live record by scripts/seed-project-decisions.py (issue #1468): the project row, its architecture contracts, its Phase-G compliance reviews and its published closure output
- Reopened: the retrospective MSP/TOGAF/SAFe rework of tranche 2 (#526) (ref `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`)

## What was delivered

- Contract `01a20061-bd73-7a89-b08c-bd8b867eb061` (statement_of_architecture_work, superseded): Statement of Architecture Work — S03 Domain and schema (retrospective, 2026-11-21)
- Contract `01a23cf7-af02-707d-a640-03a588d3e851` (statement_of_architecture_work, live): Statement of Architecture Work — S03 Domain and schema (retrospective, 2026-11-21)
- Contract `01a23f92-c9de-735b-bf88-a78d55b2ccb4` (statement_of_intent, live): Statement of Intent — S03
- Contract `01a20063-3a7d-7e67-a437-2e0884f6c46a` (delivery_contract, superseded): Delivery contract — S03 Domain and schema (retrospective, 2026-11-21)
- Contract `01a23cf7-5fa4-7649-8306-211723d37c98` (delivery_contract, live): Delivery contract — S03 Domain and schema (retrospective, 2026-11-21)
- Document `01a1e686-d031-739d-ac30-9c0d4d8edffb` (evidence): Evidence — S03 Domain and schema — aggregates, state machines, baseline domain migration published 2026-11-21T23:14:58.368854+00:00
- Document `01a20063-a624-7290-bae6-dd903dea37f0` (closure-review): Closure review — S03 (retrospective, 2026-11-21) published 2026-11-21T23:14:25.895297+00:00
- Document `01a20063-db82-73ee-a11f-361990a1893e` (project-brief): Project Brief — S03 (retrospective, 2026-11-21) published 2026-11-21T23:14:39.364393+00:00
- Document `01a2020c-684b-7277-b45f-e20c5377ed2b` (None): Driver/Goal/Objective Catalog — S03 Domain and schema (Phase A) - artifact document (2026-11-22) published 2026-11-22T06:58:17.069975+00:00
- Document `01a20210-cab7-71e6-b75b-552aa081715f` (None): Requirements Catalog — S03 Domain and schema (Phase A) - artifact document (2026-11-22) published 2026-11-22T07:03:04.379553+00:00
- Document `01a2021a-6a4e-7101-b7b5-36ca2feb8563` (None): Solution Concept Diagram — S03 Domain and schema (Phase A) - artifact document (2026-11-22) published 2026-11-22T07:13:35.059657+00:00
- Document `01a20234-fa24-7704-af4d-93d6058c8a3a` (None): Stakeholder Map — S03 Domain and schema (Phase A) - artifact document (2026-11-22) published 2026-11-22T07:42:35.638511+00:00
- Document `01a2023b-e169-75b3-a4e0-db05f6ece0a5` (None): Business Capability Map — S03 Domain and schema (Phase B) - artifact document (2026-11-22) published 2026-11-22T07:50:08.228534+00:00
- Document `01a20243-56a8-7605-ba48-01048b685c61` (None): Data Entity/Data Component Catalog — S03 Domain and schema (Phase C) - artifact document (2026-11-22) published 2026-11-22T07:58:16.989542+00:00
- Document `01a20247-2027-71af-a747-b86ecca63e79` (None): Technology Standards Catalog — S03 Domain and schema (Phase D) - artifact document (2026-11-22) published 2026-11-22T08:02:25.121797+00:00
- Document `01a223c3-0df7-7634-9031-4bc0400a3cc5` (user-stories): User stories — Domain and schema (S03) published 2026-11-28T20:05:19.667127+00:00
- Document `01a223c3-380b-765a-bcf3-714afe61f5b8` (acceptance-criteria): Acceptance criteria — Domain and schema (S03) published 2026-11-28T20:05:30.501332+00:00
- Document `01a223c3-6140-7701-8e41-5594eb1198a9` (definition-of-ready): Definition of ready — Domain and schema (S03) published 2026-11-28T20:05:41.005862+00:00
- Document `01a223c3-89c0-7240-b1d1-0695ad848adf` (definition-of-done): Definition of done — Domain and schema (S03) published 2026-11-28T20:05:50.957505+00:00
- Document `01a226aa-8320-712b-8551-2960cd6905cb` (architecture-artifact): Architecture artefact index — S03 published 2026-11-29T09:37:18.514465+00:00
- Document `01a226aa-8acd-71fd-b7c8-6cb47141f9b5` (project-registers): Project registers — S03 published 2026-11-29T09:37:20.48407+00:00
- Document `01a23aa4-9be7-7166-9d18-d5f92f2115c7` (architecture-artifact-instance): S03 — Domain and schema solution concept — rendered svg published 2026-12-03T08:59:31.445083+00:00
- Document `01a23aa8-2906-7203-88d9-cb78a7899cd2` (architecture-artifact-instance): S03 — Domain and schema capability map — rendered svg published 2026-12-03T08:59:40.875206+00:00
- Document `01a23f8b-9d15-729a-b9f3-2b6645f24d00` (inception-analysis): Inception Analysis — S03 published 2026-12-04T05:34:09.415017+00:00
- Document `01a23f8d-944e-70d5-8757-aa0d61244a41` (architecture-analysis): Architecture Analysis — S03 published 2026-12-04T05:36:17.573446+00:00
- Document `01a23f8f-c6d3-72d2-af94-d78e9d48aac3` (architecture-design): Architecture Design — S03 published 2026-12-04T05:38:41.488929+00:00
- Document `01a23fa4-751c-73ce-b1b2-8e3b37a1ac9d` (waiver): Waiver Position — S03 published 2026-12-04T06:01:16.894167+00:00
- Document `01a24188-0063-753b-9ad8-e643177c2b02` (change-control): Change Control — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468) published 2026-12-04T14:49:21.760106+00:00
- Document `01a24188-039d-76d7-9604-e917c0ccf4c0` (compliance-review): Compliance Review — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468) published 2026-12-04T14:49:22.586369+00:00
- Document `01a24188-0687-70b0-9118-69e7842eeaa2` (delivery-contract): Delivery Contract — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468) published 2026-12-04T14:49:23.332355+00:00
- Document `01a24188-09fe-733f-afea-eb42846c13e2` (project-baseline): Project Baseline — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468) published 2026-12-04T14:49:24.218167+00:00
- Document `01a24188-0d61-71f2-9ff8-da45bd74ae1f` (project-wbs): Project WBS — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468) published 2026-12-04T14:49:25.085011+00:00
- Document `01a24188-10d4-7525-a972-39d02a7c74fa` (statement-of-architecture-work): Statement of Architecture Work — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468) published 2026-12-04T14:49:25.967975+00:00
- Work packages: 1 (`01a20063-7a23-7454-b5b6-0fedd41baf93`)
- Architecture artefacts: 7 approved, 9 superseded (`01a20062-31ed-76bc-986f-e232533a823b`, `01a2020c-5529-792e-adaa-993d63595ce9`, `01a20062-59d8-7175-91b6-1ef9e3b23391`, `01a20210-ba6d-7f89-9b0a-93932ef5da7b`, `01a23aa4-b608-7628-b864-29898587924a`, `01a20062-85ba-74fa-865a-19abcdf22bd9`, `01a2021a-4cf9-7759-9990-5f5ce4407b14`, `01a20062-07a7-7ee5-b99a-8e45e87ebda2`, `01a20234-e932-7304-b0da-0628466300fe`, `01a20062-b2fa-7322-b13d-f5c14b641c31`, `01a2023b-d046-7965-aaf6-65047dabedb6`, `01a23aa8-4281-7052-aab8-3a85797199cc`)

## Outcome

- Closure review `01a20063-a624-7290-bae6-dd903dea37f0`: Closure review — S03 (retrospective, 2026-11-21)
- The project is closed — S03 closes after the tranche-2 rework: its acceptance, closure review and declared outputs are proven at the closing head; resumed under the owner's published delegation of 2026-11-22..
- Declared closure outputs: closure-review (present)

## Links

- Project row: `01a1d039-0d28-743b-86c7-0d0698ed69c1`
- Contracts: `01a20061-bd73-7a89-b08c-bd8b867eb061`, `01a23cf7-af02-707d-a640-03a588d3e851`, `01a23f92-c9de-735b-bf88-a78d55b2ccb4`, `01a20063-3a7d-7e67-a437-2e0884f6c46a`, `01a23cf7-5fa4-7649-8306-211723d37c98`
- Documents: `01a1e686-d031-739d-ac30-9c0d4d8edffb`, `01a20063-a624-7290-bae6-dd903dea37f0`, `01a20063-db82-73ee-a11f-361990a1893e`, `01a2020c-684b-7277-b45f-e20c5377ed2b`, `01a20210-cab7-71e6-b75b-552aa081715f`, `01a2021a-6a4e-7101-b7b5-36ca2feb8563`, `01a20234-fa24-7704-af4d-93d6058c8a3a`, `01a2023b-e169-75b3-a4e0-db05f6ece0a5`, `01a20243-56a8-7605-ba48-01048b685c61`, `01a20247-2027-71af-a747-b86ecca63e79`, `01a223c3-0df7-7634-9031-4bc0400a3cc5`, `01a223c3-380b-765a-bcf3-714afe61f5b8`
- Work packages: `01a20063-7a23-7454-b5b6-0fedd41baf93`
- Architecture artefacts: `01a20062-31ed-76bc-986f-e232533a823b`, `01a2020c-5529-792e-adaa-993d63595ce9`, `01a20062-59d8-7175-91b6-1ef9e3b23391`, `01a20210-ba6d-7f89-9b0a-93932ef5da7b`, `01a23aa4-b608-7628-b864-29898587924a`, `01a20062-85ba-74fa-865a-19abcdf22bd9`, `01a2021a-4cf9-7759-9990-5f5ce4407b14`, `01a20062-07a7-7ee5-b99a-8e45e87ebda2`, `01a20234-e932-7304-b0da-0628466300fe`, `01a20062-b2fa-7322-b13d-f5c14b641c31`, `01a2023b-d046-7965-aaf6-65047dabedb6`, `01a23aa8-4281-7052-aab8-3a85797199cc`
