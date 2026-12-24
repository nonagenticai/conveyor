---
document_id: "01a2758c-1107-760b-82f5-60e54cc4004b"
version: 1
title: "Acceptance criteria — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)"
project: "T10"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:36:16.934036+00:00"
---

# Acceptance criteria — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)

## Scenarios

AC1 Given the T10 record, when `T10-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the T10 record, when `T10-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the T10 record, when `T10-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the T10 record, when `T10-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the T10 record, when `T10-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the T10 record, when `T10-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the T10 record, when `T10-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the T10 record, when `T10-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the T10 record, when `T10-pi-plan` runs, then the project tranche's PI plan is published.
AC10 Given the T10 record, when `T10-pi-objectives` runs, then the project tranche's PI objectives are published.
AC11 Given the T10 record, when `T10-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC12 Given the T10 record, when `T10-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC13 Given the T10 record, when `T10-lessons` runs, then the tranche retro produced at least one lesson.
AC14 Given the T10 record, when `T10-product` runs, then no open P0 product finding remains for the project.
AC15 Given the T10 record, when `T10-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the T10 record, when `T10-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project T10 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project T10 --content docs/evidence/rework/tranche-4/rework-content-T10.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, T10 SAFe cadence and MSP tranches carries **26 open packages** of the v4 standard: backlog_refinement_missing, pi_cadence_missing, std-delivery-acceptance-criteria-t10, std-delivery-definition-of-done-t10, std-delivery-definition-of-ready-t10, std-delivery-user-stories-t10, std-pmp-project-registers-t10, std-togaf-architecture-artifact-instance-01a20287-be6f-76c8-8024-2bf280f120e7, std-togaf-architecture-artifact-instance-01a20287-ef55-75a2-9520-b7cb2b48958a, std-togaf-architecture-artifact-instance-01a20288-20d5-713d-ac36-3f02673fdb32, std-togaf-architecture-artifact-instance-01a20288-525a-714d-98bc-69c7a43b3c86, std-togaf-architecture-artifact-instance-01a20288-849f-713b-890d-abd4806f8761, std-togaf-architecture-artifact-instance-01a20288-bb35-78b7-a45c-d75d52ff609a, std-togaf-architecture-artifact-instance-01a20288-ed42-7aec-b41d-800371d6d732. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T10.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 13 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #82 — T10 — SAFe cadence and MSP tranches
  - #502 — benefits: a realized status needs a measured transition
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
- This document's published page: `docs/design/docs/output-01a223f7-a91e-7545-b356-0324cf1a60f1.html`.
