---
document_id: "01a27585-a45f-77c8-8d91-73a31841f349"
version: 1
title: "Acceptance criteria — T19 Decision forums (meetings) (retrospective, 2026-11-28)"
project: "T19"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:38:32.201269+00:00"
---

# Acceptance criteria — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Scenarios

AC1 Given the T19 record, when `T19-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the T19 record, when `T19-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the T19 record, when `T19-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the T19 record, when `T19-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the T19 record, when `T19-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the T19 record, when `T19-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the T19 record, when `T19-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the T19 record, when `T19-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the T19 record, when `T19-pi-plan` runs, then the tranche-4 PI plan is published.
AC10 Given the T19 record, when `T19-pi-objectives` runs, then the tranche-4 PI objectives are published.
AC11 Given the T19 record, when `T19-wsjf` runs, then every WBS node carries the four WSJF inputs.
AC12 Given the T19 record, when `T19-demo-credits` runs, then every accepted deliverable has a demo credit.
AC13 Given the T19 record, when `T19-lessons` runs, then the tranche retro produced at least one lesson.
AC14 Given the T19 record, when `T19-product` runs, then no open P0 product finding remains for the project.
AC15 Given the T19 record, when `T19-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the T19 record, when `T19-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project T19 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project T19 --content docs/evidence/rework/tranche-4/rework-content-T19.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, T19 Decision forums (meetings) carries **15 open packages** of the v4 standard: std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T19.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 2 with viability `None`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #605 — T19-0: plan and programme artefacts for decision forums (meetings)
  - #606 — T19: decision forums — meetings as the decision forum
  - #650 — T19 close-out: the live gate, the closure review and the published programme record
- This document's published page: `docs/design/docs/output-01a22408-72cc-73dc-9655-b6d3b6ea7c60.html`.
