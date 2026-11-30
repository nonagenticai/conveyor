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
