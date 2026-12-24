---
document_id: "01a2758b-1da5-7491-a883-d13d563ee7b8"
version: 1
title: "Acceptance criteria — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:34:50.501044+00:00"
---

# Acceptance criteria — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Scenarios

AC1 Given the S07 record, when `S07-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the S07 record, when `S07-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the S07 record, when `S07-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the S07 record, when `S07-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the S07 record, when `S07-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the S07 record, when `S07-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the S07 record, when `S07-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the S07 record, when `S07-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the S07 record, when `S07-pi-plan` runs, then the project tranche's PI plan is published.
AC10 Given the S07 record, when `S07-pi-objectives` runs, then the project tranche's PI objectives are published.
AC11 Given the S07 record, when `S07-lessons` runs, then the tranche retro produced at least one lesson.
AC12 Given the S07 record, when `S07-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC13 Given the S07 record, when `S07-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC14 Given the S07 record, when `S07-product` runs, then no open P0 product finding remains for the project.
AC15 Given the S07 record, when `S07-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the S07 record, when `S07-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project S07 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project S07 --content docs/evidence/rework/tranche-4/rework-content-S07.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, S07 Requirements, catalogues, revisions, quality scoring, search carries **13 open packages** of the v4 standard: closed_without_closure_review, std-delivery-acceptance-criteria-s07, std-delivery-definition-of-done-s07, std-delivery-definition-of-ready-s07, std-delivery-user-stories-s07, std-pmp-change-control-s07, std-pmp-project-baseline-s07, std-pmp-project-registers-s07, std-pmp-project-wbs-s07, std-togaf-architecture-artifact-s07, std-togaf-compliance-review-s07, std-togaf-delivery-contract-s07, std-togaf-phase-g-s07-g. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/S07.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 7 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a223ec-024a-76ac-8ca2-9c330bcc6d0b.html`.
