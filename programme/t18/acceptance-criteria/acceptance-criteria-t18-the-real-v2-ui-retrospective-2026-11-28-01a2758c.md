---
document_id: "01a2758c-f6bc-746a-aee5-b48b3acc2d0c"
version: 1
title: "Acceptance criteria — T18 The real V2 UI (retrospective, 2026-11-28)"
project: "T18"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:37:25.149240+00:00"
---

# Acceptance criteria — T18 The real V2 UI (retrospective, 2026-11-28)

## Scenarios

AC1 Given the T18 record, when `T18-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the T18 record, when `T18-contract` runs, then a live board-approved delivery contract exists.
AC3 Given the T18 record, when `T18-review` runs, then the Phase-G review cites a published standing delegation.
AC4 Given the T18 record, when `T18-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC5 Given the T18 record, when `T18-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC6 Given the T18 record, when `T18-pi-plan` runs, then the project tranche's PI plan is published.
AC7 Given the T18 record, when `T18-pi-objectives` runs, then the project tranche's PI objectives are published.
AC8 Given the T18 record, when `T18-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC9 Given the T18 record, when `T18-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC10 Given the T18 record, when `T18-lessons` runs, then the tranche retro produced at least one lesson.
AC11 Given the T18 record, when `T18-product` runs, then no open P0 product finding remains for the project.
AC12 Given the T18 record, when `T18-coverage` runs, then the V2 coverage record reports every destination's route and present spec as exists; no screen renders a fixture.
AC13 Given the T18 record, when `T18-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC14 Given the T18 record, when `T18-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project T18 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project T18 --content docs/evidence/rework/tranche-4/rework-content-T18.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, T18 The real V2 UI carries **11 open packages** of the v4 standard: std-delivery-acceptance-criteria-t18, std-delivery-definition-of-done-t18, std-delivery-definition-of-ready-t18, std-delivery-user-stories-t18, std-pmp-change-control-t18, std-pmp-closure-review-t18, std-pmp-project-baseline-t18, std-pmp-project-registers-t18, std-togaf-architecture-artifact-t18, std-togaf-compliance-review-t18, std-togaf-phase-g-t18-g. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T18.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `active` at version 1 with viability `None`; the toml expects `active`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #559 — T18: the real V2 UI — the normative spec, the plan and the programme artefacts
  - #562 — T18-1: the shell, the route registry and the delivery view
  - #563 — T18-2: Organisation, Jobs, Agents, Decisions, Project types, Plan and Validation
  - #564 — T18-3: Procedures, Capabilities, Authoring, Execution and Run history
  - #565 — T18-4: Tools, Metering, Operations and Improve
  - … and 4 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22404-4d4f-730a-8b77-703378bc73f9.html`.
