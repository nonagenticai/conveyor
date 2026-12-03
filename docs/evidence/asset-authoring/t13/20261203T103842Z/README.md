# T13 — the tool platform's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P25 (register row 40)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b7d-e9e0-7d20-b544-a5655001ed38` (approved) | `01a23b7d-cc10-731c-b31c-bc05e414fcec` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b7f-50a5-7f19-84d9-5770ac5439be` (approved) | `01a23b7f-332a-774f-b0f6-6a64cddc4668` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b7f-68a9-7c60-9797-d1bfe093afc1`).

Models: `t13-archimate-a-psa-v1` `01a23b7c-376e-7773-b3a8-f0185de3f774` (graph
`dcb9a7a89160e5e664f760bc18976446554cf02288f696f98e2319b9b2a9a4ab`, render
`4a6edd571859869dd98c37db28086f09e36ba75a5aaa3755b7d2e0032bec426b`); `t13-archimate-b-hld-v1`
`01a23b7e-016f-737d-9585-6c5f7b760fa1` (graph
`caf65013b8aaae7f6e11637ab0bf5a86b02373ab1bacadb47c06155519add399`, render
`2b31ecfe036884ffbde56dd065142d67779f47870d7f6d7a1534d9fcd4e416aa`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=103 reads=34`
(run 20261203T103842Z, exit 0). `--verify --project T13`: OK ×2, `verify T13: ok`. Second apply
`writes=0` (run 20261203T104248Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
