# T14 — the estate toolkits' two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P26 (register row 41)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b84-97e2-76ce-bd1c-06bdbd9d0765` (approved) | `01a23b84-7809-75a0-811b-04aa8d37cd86` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b86-11ec-7fc7-8d62-922ef53bdfa5` (approved) | `01a23b85-f0fa-7434-ad23-bfe986c653d9` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b86-2dff-751f-aaca-1f00a5255881`).

Models: `t14-archimate-a-psa-v1` `01a23b81-db32-7655-8f8a-d542cba4e9c1` (graph
`23125b6757e494e8de365a45565fb252c412434cb1112e6e6a2e3b09b481ee99`, render
`8198bf159258c7da39cddbf762c49914850d9dcdc4aaba51adccfc8d2c4d1657`); `t14-archimate-b-hld-v1`
`01a23b84-acdf-74d1-877d-1eac70642902` (graph
`9b1823d2c128f5d86eae49de00610dffefc85d0a4f236dd35460008499a2452f`, render
`9bf4240efc7e5b0872b54cbadd34aa15b8763eeb48c821d6a3335eeacf5a0de7`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=137 reads=34`
(run 20261203T104451Z, exit 0). `--verify --project T14`: OK ×2, `verify T14: ok`. Second apply
`writes=0` (run 20261203T105012Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
