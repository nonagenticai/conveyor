---
document_id: "01a2758a-97d4-7650-9ede-47a4b4e5a72f"
version: 1
title: "Acceptance criteria — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:34:15.093531+00:00"
---

# Acceptance criteria — S05 Board (retrospective, 2026-11-28)

## Scenarios

AC1 Given the S05 record, when `S05-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the S05 record, when `S05-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the S05 record, when `S05-contract` runs, then a live board-approved delivery contract exists.
AC4 Given the S05 record, when `S05-review` runs, then the Phase-G review cites a published standing delegation.
AC5 Given the S05 record, when `S05-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC6 Given the S05 record, when `S05-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC7 Given the S05 record, when `S05-pi-plan` runs, then the project tranche's PI plan is published.
AC8 Given the S05 record, when `S05-pi-objectives` runs, then the project tranche's PI objectives are published.
AC9 Given the S05 record, when `S05-lessons` runs, then the tranche retro produced at least one lesson.
AC10 Given the S05 record, when `S05-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC11 Given the S05 record, when `S05-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC12 Given the S05 record, when `S05-product` runs, then no open P0 product finding remains for the project.
AC13 Given the S05 record, when `S05-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC14 Given the S05 record, when `S05-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project S05 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project S05 --content docs/evidence/rework/tranche-4/rework-content-S05.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, S05 Board carries **13 open packages** of the v4 standard: closed_without_closure_review, std-delivery-acceptance-criteria-s05, std-delivery-definition-of-done-s05, std-delivery-definition-of-ready-s05, std-delivery-user-stories-s05, std-pmp-change-control-s05, std-pmp-project-baseline-s05, std-pmp-project-registers-s05, std-pmp-project-wbs-s05, std-togaf-architecture-artifact-s05, std-togaf-compliance-review-s05, std-togaf-delivery-contract-s05, std-togaf-phase-g-s05-g. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/S05.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 7 with viability `rework`; the toml expects `active`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a223e7-bd24-7187-b91d-0ba6d0780bb7.html`.
