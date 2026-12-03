# T4 — the kanban coach's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P32 (register row 47)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23bb1-fc61-7f0e-8def-d387eb1fca1f` (approved) | `01a23bb1-df9b-702b-ac00-5386e3537d73` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bb3-7870-7038-b8a3-204af9e15b21` (approved) | `01a23bb3-5a14-71a0-850a-2bcba89af8a0` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23bb3-9188-7e13-b8ae-a1318d5de48b`).

Models: `t4-archimate-a-psa-v1` `01a23baf-ff72-7ff7-9aa7-61685f829ba6` (graph
`79e7b6758cfe38614004986fc0cca522b6ac2dce01baf6fcfd224f18e730f357`, render
`b5e2c42a689de50ee5216c9801704ace80e56b965924dc8e902d03fec62335a4`); `t4-archimate-b-hld-v1`
`01a23bb2-126f-7f64-beab-a7e425a637f7` (graph
`5f7175ccb868e6e1fcc8c38549d9ae4af361c068d88771f0a8dc123ff8a778f8`, render
`208dcb19790019cd7bb9c4501b9c3a8e43bce472405a5bf6c43697f725d76b43`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=111 reads=34`
(run 20261203T113516Z, exit 0). `--verify --project T4`: OK ×2, `verify T4: ok`. Second apply
`writes=0` (run 20261203T113948Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
