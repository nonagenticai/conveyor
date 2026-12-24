---
document_id: "01a2758f-600e-7655-94f3-78edfb1df5cc"
version: 1
title: "Architecture Analysis — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:36:51.169781+00:00"
---

# Architecture Analysis — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)
## Current state

In scope are migrations 0015 (procedure, procedure_step, run_step), 0016 (the draft index), 0017 (lock_version), 0021 (the run capability seam), 0022 (the kata_executor role) and 0035 (the rename to process/process_step, the SOP table and process_map); the process, procedure (SOP) and process_map actions; publish validation and the frozen revision; the resolver in crates/domain/src/template.rs; and the executor in crates/actions/src/process/step.rs dispatched as the process.step job. Out of scop…

## Options considered

1. Record the delivered architecture as it stands and close the artefact gap through the standard's authored set (chosen; the retrospective's purpose).
2. Rebuild the member to a fresh design (refused: the product is delivered and its tests are the evidence).
3. Defer the artefact set to a later tranche (refused: the standard binds the close).

## Risks

- S11-R1 — The plan's §7 two-process gate is the live acceptance and is not executed by this pack
- S11-R2 — The procedure seed is zero by decision, so no default process or SOP exists
- S11-R3 — The executor-scoping seam is unresolved until S15

## Dependency map

- S11-D1 — S11 depends on S03, S04, S06 and S07
- S11-D2 — S11 blocks S12's read models and S13's sub-process engine
- S11-D3 — S15 fills the executor-scoping arm and S16 changes the built publish action
