# T11 — metrics, metering and maturity's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P23 (register row 38)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b70-2443-79be-a37a-498b1302af28` (approved) | `01a23b70-057f-7404-a27b-00fe2882ab6b` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b72-1593-7df4-92da-1ba2f31b4619` (approved) | `01a23b71-f78d-75a3-914c-31c4de38c69c` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b72-3023-72fd-8e66-6638803320cc`).

Models: `t11-archimate-a-psa-v1` `01a23b6c-b939-7824-a23f-a20856a86fb0` (graph
`9892ce33063f617a4760ddacfa867b31e1759fcc19078625932056f723ed401d`, render
`fb91111fe68db8f6ca1e655edc16acfcc77c5b3d85ff00283006ba3fe9c548e7`); `t11-archimate-b-hld-v1`
`01a23b70-3a05-7d7e-ad94-53e7208e6831` (graph
`9aa29d98bf35f549000d12f1b66783bf7c83d8b921ac9e4f6f5a2b6d7da08c0a`, render
`4a4a3d62d48cfdf6e91198810279f93600f43e42af603adc10d88ab6128d4d56`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=177 reads=34`
(run 20261203T102146Z, exit 0). `--verify --project T11`: OK ×2, `verify T11: ok`. Second apply
`writes=0` (run 20261203T102824Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
