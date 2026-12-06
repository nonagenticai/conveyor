# T9 — the TOGAF ADM capability's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P37 (register row 52)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23bdb-1796-79a0-8c97-e9756a9f69ca` (approved) | `01a23bda-d012-76c5-899c-f5e6480dc9e3` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bdf-35c0-7330-8168-b490ada59a58` (approved) | `01a23bde-ec3b-7559-854f-f7e2d6c39908` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23bdf-7079-78be-a4df-dd948a9c9f96`).

Models: `t9-archimate-a-psa-v1` `01a23bd5-b99c-7f68-8886-eaa76cddedfe` (graph
`356d512047498a44393099d9e769da7fe7bcf348c1087c86a441d50f2def52db`, render
`544f71b792f3d9caae47bbecffcf3bb5377f080642038cb01c4a9cfd7352124e`); `t9-archimate-b-hld-v1`
`01a23bdb-4df0-75f6-aac8-748c0f714b60` (graph
`7489f70c1762416bde520aa637ccf30f8172f5a5ee164265c88bf0fa1fb24306`, render
`8657959e1fdd5b829db46d7d6c349412b1357950bde940735ae8027b5e2c9471`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=129 reads=37`
(run 20261203T121623Z, exit 0). `--verify --project T9`: OK ×2, `verify T9: ok`. Second apply
`writes=0` (run 20261203T122818Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
