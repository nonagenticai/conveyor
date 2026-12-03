# S16 — the inference ledger and prompt audit's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P17 (register row 32)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b3f-41c4-7ccb-adaf-a20d5c3c7610` (approved) | `01a23b3f-23b5-7468-9e6b-161cf548632e` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b40-1d7c-765e-8f29-a6bc10339e0c` (approved) | `01a23b3f-ff3a-751e-aae7-d70b9e217667` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b40-368d-7893-b2d9-688356f1df5a`).

Models: `s16-archimate-a-psa-v1` `01a23b3c-9191-7c76-85bd-4f74ec9b5aba` (graph
`5cb4f534414a116e281ef70ca75604637af185a87ebea2f43156d6e35526c1d0`, render
`f17e2f4f6eb51c7a247834af3188c248c3e622987adac7f6e90705a39d488bd6`); `s16-archimate-b-hld-v1`
`01a23b3f-595a-773a-ab22-13d7d271bbd3` (graph
`2c8fd6db1bd562b0901d11a82669700cc4fa72afe69c9ac82fb2392e04335437`, render
`c78097f3fa1a4e8df3f4add86e02e278de57f1af5c03ff3f0d244a884f13b25e`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=115 reads=34`
(run 20261203T092910Z, exit 0). `--verify --project S16`: OK ×2, `verify S16: ok`. Second apply
`writes=0` (run 20261203T093347Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
