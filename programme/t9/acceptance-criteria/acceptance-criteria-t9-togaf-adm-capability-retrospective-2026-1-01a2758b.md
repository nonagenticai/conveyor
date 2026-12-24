---
document_id: "01a2758b-e27a-7059-a695-26bb6fe9c05e"
version: 1
title: "Acceptance criteria — T9 TOGAF ADM capability (retrospective, 2026-11-28)"
project: "T9"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:39:41.553494+00:00"
---

# Acceptance criteria — T9 TOGAF ADM capability (retrospective, 2026-11-28)

## Scenarios

AC1 Given the T9 record, when `T9-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the T9 record, when `T9-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the T9 record, when `T9-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the T9 record, when `T9-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the T9 record, when `T9-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the T9 record, when `T9-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the T9 record, when `T9-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the T9 record, when `T9-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the T9 record, when `T9-pi-plan` runs, then the project tranche's PI plan is published.
AC10 Given the T9 record, when `T9-pi-objectives` runs, then the project tranche's PI objectives are published.
AC11 Given the T9 record, when `T9-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC12 Given the T9 record, when `T9-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC13 Given the T9 record, when `T9-lessons` runs, then the tranche retro produced at least one lesson.
AC14 Given the T9 record, when `T9-product` runs, then no open P0 product finding remains for the project.
AC15 Given the T9 record, when `T9-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the T9 record, when `T9-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project T9 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project T9 --content docs/evidence/rework/tranche-4/rework-content-T9.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, T9 TOGAF ADM capability carries **47 open packages** of the v4 standard: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T9.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 13 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #81 — T9 — the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance
  - #503 — programme: the seed records tranche 1 as authorised after the continue review
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
  - #1090 — architecture: seed the Phase C artefact set and refuse empty diagrams
  - #1101 — skills: ArchiMate, UML and BPMN modelling artefacts
  - … and 6 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22416-90c8-72a8-b9de-24306d98a3d1.html`.
