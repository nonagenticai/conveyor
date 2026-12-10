# S06b — the agent direct interface's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P7 (register row 22)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23abe-1946-7b6d-9c1e-017b186de52a` (approved) | `01a23abd-fe77-73ca-ab37-43f44ec03b7e` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23ac0-8eed-72d9-970c-4605dd0778b1` (approved) | `01a23ac0-7403-76d2-8cd5-01673c50cbd4` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23ac0-cb21-79b4-96f3-ba806421597f`).

Models: `s06b-archimate-a-psa-v1` `01a23ab9-8550-71d0-9d86-cbb9eed351f6` (graph
`5ef4a513eda91031ae36c2f91a2c1c4e854d198080ebeafc81f32c94bade1e27`, render
`d571d90e1f8d11395c14abce69d0262972b5068ddc5cd9ca3add3585943740d4`); `s06b-archimate-b-hld-v1`
`01a23abe-50e7-7fca-aaf5-e725ec099013` (graph
`e1cd5fb44ae4ef3a19e00851967779612b16438b3818c8e04702c951cf9be44d`, render
`da0b6ee52ac0dd911b33875273c3b9f02997ead81cfbca65090a9948816c7de6`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `artifacts_supersede` → `artifacts_update` →
`artifacts_link` → `artifacts_approve`. First apply `writes=95 reads=29` (run
`20261203T070558Z`, exit 0). `--verify --project S06b`: OK ×2, `verify S06b: ok`. Second apply
`writes=0` (run `20261203T071506Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23abd-fe77-…`, `01a23ac0-7403-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T090001Z) published both documents of this project. The statement above records the state at apply time.
