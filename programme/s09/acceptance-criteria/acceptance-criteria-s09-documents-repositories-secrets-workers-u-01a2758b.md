---
document_id: "01a2758b-952e-770a-bc4e-77ffecaba036"
version: 1
title: "Acceptance criteria — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:35:37.267299+00:00"
---

# Acceptance criteria — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Scenarios

AC1 Given the S09 record, when `S09-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the S09 record, when `S09-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the S09 record, when `S09-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the S09 record, when `S09-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the S09 record, when `S09-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the S09 record, when `S09-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the S09 record, when `S09-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the S09 record, when `S09-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the S09 record, when `S09-pi-plan` runs, then the project tranche's PI plan is published.
AC10 Given the S09 record, when `S09-pi-objectives` runs, then the project tranche's PI objectives are published.
AC11 Given the S09 record, when `S09-lessons` runs, then the tranche retro produced at least one lesson.
AC12 Given the S09 record, when `S09-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC13 Given the S09 record, when `S09-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC14 Given the S09 record, when `S09-product` runs, then no open P0 product finding remains for the project.
AC15 Given the S09 record, when `S09-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the S09 record, when `S09-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project S09 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project S09 --content docs/evidence/rework/tranche-4/rework-content-S09.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display carries **13 open packages** of the v4 standard: closed_without_closure_review, std-delivery-acceptance-criteria-s09, std-delivery-definition-of-done-s09, std-delivery-definition-of-ready-s09, std-delivery-user-stories-s09, std-pmp-change-control-s09, std-pmp-project-baseline-s09, std-pmp-project-registers-s09, std-pmp-project-wbs-s09, std-togaf-architecture-artifact-s09, std-togaf-compliance-review-s09, std-togaf-delivery-contract-s09, std-togaf-phase-g-s09-g. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/S09.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 10 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #156 — console: give programme outputs provenance — authors, revisions, attachments and an admin publish gate
  - #168 — integrations: the coding jobs actions reach the live coding service — tenant header, typed inputs and the URL
  - #183 — programme: one output standard, completeness and the next-output queue
  - #195 — test: the bus harness accepts a runner-provided private Redis
  - #231 — console: the programme store is operable — workspace, project class, review requests and public feedback
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a223f1-ee96-72e2-b7f9-e46dc7d48935.html`.
