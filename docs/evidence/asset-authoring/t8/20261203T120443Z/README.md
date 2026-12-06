# T8 — organisational memory's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P36 (register row 51)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23bcf-3640-7b92-b031-544dbded1067` (approved) | `01a23bce-ed9a-7362-87e4-a900dc7efc3b` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bd2-0e58-77ef-afbf-8410f4cde1c3` (approved) | `01a23bd1-c66d-70e9-a2dc-51c10ea0ce17` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23bd2-4b40-7b84-951e-d96d891e7248`).

Models: `t8-archimate-a-psa-v1` `01a23bcb-090d-77d4-910f-435b94b4c20a` (graph
`c7c5fe61080039be606dda7b1c5d7497d0b1eb2fcd28574b040229e4a144a8e4`, render
`5c7c7ee7f16d1052f269e53a71d8183e4cd28c98f41c3821df07533662de7c8b`); `t8-archimate-b-hld-v1`
`01a23bcf-6b6e-76e1-a1ed-9e4c31b4a688` (graph
`7d52e50c178715eff96ea14387f21a9a99f66a737709abef02b7f953aff7a2af`, render
`0512af2b994dd08599e09b7c2603801565528f73b4f4ef6c1da362e9d8bd02c8`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=91 reads=35`
(run 20261203T120443Z, exit 0). `--verify --project T8`: OK ×2, `verify T8: ok`. Second apply
`writes=0` (run 20261203T121356Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
