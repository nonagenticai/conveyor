---
document_id: "01a2758b-4dec-735f-a60a-86aee9d344e4"
version: 1
title: "Acceptance criteria — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:38:50.484436+00:00"
---

# Acceptance criteria — T4 Kanban coach (retrospective, 2026-11-28)

## Scenarios

AC1 Given the T4 record, when `T4-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the T4 record, when `T4-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the T4 record, when `T4-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the T4 record, when `T4-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the T4 record, when `T4-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the T4 record, when `T4-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the T4 record, when `T4-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the T4 record, when `T4-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the T4 record, when `T4-pi-plan` runs, then the project tranche's PI plan is published.
AC10 Given the T4 record, when `T4-pi-objectives` runs, then the project tranche's PI objectives are published.
AC11 Given the T4 record, when `T4-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC12 Given the T4 record, when `T4-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC13 Given the T4 record, when `T4-lessons` runs, then the tranche retro produced at least one lesson.
AC14 Given the T4 record, when `T4-product` runs, then no open P0 product finding remains for the project.
AC15 Given the T4 record, when `T4-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the T4 record, when `T4-rework` runs, then no unresolved P0/P1 rework package remains for the project.
AC17 Given the T4 record, when `T4-coach-gate` runs, then the named coach tests exercise the gate: an injected failure yields exactly one coach card and one remedy; a repeat signature escalates instead of a second card; no coach card about a coach card; a systemic class opens a kata; a duplicate remedy is refused.

## Verify commands

- `python3 scripts/verify-project.py --project T4 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project T4 --content docs/evidence/rework/tranche-4/rework-content-T4.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, T4 Kanban coach carries **13 open packages** of the v4 standard: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T4.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 12 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #75 — T4 — Kanban coach
  - #179 — engine: err.card must not coach a coach — cap the recursion and skip closed projects
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
  - #1339 — record: S05 — the 2 open rework packages as one project work package
  - #1343 — record: T18 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a2240f-637c-72d5-bab1-36b93aeb2695.html`.
