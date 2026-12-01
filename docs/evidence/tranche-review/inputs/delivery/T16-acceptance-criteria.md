# Acceptance criteria — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Scenarios

AC1 Given the T16 record, when `T16-baseline` runs, then the scope baseline is approved; the close gate reads the approved row.
AC2 Given the T16 record, when `T16-charter` runs, then the charter asset exists and the charter gate is approved.
AC3 Given the T16 record, when `T16-closure-outputs` runs, then the declared closure outputs are declared and published.
AC4 Given the T16 record, when `T16-contract` runs, then a live board-approved delivery contract exists.
AC5 Given the T16 record, when `T16-review` runs, then the Phase-G review cites a published standing delegation.
AC6 Given the T16 record, when `T16-closure-gate` runs, then the closure gate was decided by an approver other than its requester.
AC7 Given the T16 record, when `T16-waivers` runs, then no active waiver is expired or owned by its reviewer.
AC8 Given the T16 record, when `T16-pi-cadence` runs, then the project's PI has a cadence row and a backlog-refinement row.
AC9 Given the T16 record, when `T16-pi-plan` runs, then the project tranche's PI plan is published.
AC10 Given the T16 record, when `T16-pi-objectives` runs, then the project tranche's PI objectives are published.
AC11 Given the T16 record, when `T16-wsjf` runs, then every WBS deliverable of the project carries the four typed WSJF inputs.
AC12 Given the T16 record, when `T16-demo-credits` runs, then every accepted deliverable has a demo credit carrying its evidence.
AC13 Given the T16 record, when `T16-lessons` runs, then the tranche retro produced at least one lesson.
AC14 Given the T16 record, when `T16-product` runs, then no open P0 product finding remains for the project.
AC15 Given the T16 record, when `T16-artefact-standard` runs, then every mandatory standard artefact this project owns is evidenced.
AC16 Given the T16 record, when `T16-rework` runs, then no unresolved P0/P1 rework package remains for the project.

## Verify commands

- `python3 scripts/verify-project.py --project T16 --snapshot <snap>/data`
- `python3 scripts/rework-content-check.py --project T16 --content docs/evidence/rework/tranche-4/rework-content-T16.json --snapshot <snap>/data`
- `python3 scripts/promote-record.py --check`

## Results

At the 2026-11-28 live audit, T16 SOP, RDF/OWL and process-document ingestion carries **16 open packages** of the v4 standard: std-delivery-acceptance-criteria-t16, std-delivery-definition-of-done-t16, std-delivery-definition-of-ready-t16, std-delivery-user-stories-t16, std-pmp-project-registers-t16, std-togaf-architecture-artifact-instance-01a22212-bfc8-7e03-9369-a979b5db3947, std-togaf-architecture-artifact-instance-01a22212-dc6e-7ddc-a3da-56bddcbdbcd1, std-togaf-architecture-artifact-instance-01a22212-f6ff-7b22-b2da-39fce0615573, std-togaf-architecture-artifact-instance-01a22213-11cf-7d68-bd9f-5f63486541e8, std-togaf-architecture-artifact-instance-01a22213-2d11-7a71-abe8-aa099196cb1c, std-togaf-architecture-artifact-instance-01a22213-4746-783f-8ad7-a4e2f6fc0bd1, std-togaf-architecture-artifact-instance-01a22213-6220-7dd4-971c-18664a9bbe89, std-togaf-compliance-review-t16, std-togaf-phase-g-t16-g, v1-p56-1, v1-p56-2. Each criterion above is the gate check the receipt runs; the results are read from `docs/evidence/rework/T16.json` at the rehearsal snapshot, never asserted here before that run.

## Status

Rework pending. The live row is `closed` at version 10 with viability `rework`; the toml expects `closed`. The rework reopens the row, records the lifecycle set, and re-closes through the instrument under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.
