# S11 — processes, steps and SOPs' two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P14 (register row 29)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b27-a1e9-73df-8b55-0bab36f09548` (approved) | `01a23b27-6b84-73f6-8926-f39d6b91e353` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b29-8406-77bf-b60c-2d397e0ee363` (approved) | `01a23b29-5348-75aa-9742-ba9cf1e936b3` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b29-aa1e-7a9d-8282-fbebe43adb8e`).

Models: `s11-archimate-a-psa-v1` `01a23b24-efa9-75e3-9189-3b06bf77e242` (graph
`55a49feac3001f1a5e9690731a0c7a2efcbe4d53be64aa15f316eb5185413ed7`, render
`29c9451e7ca28ef405dafab9e9b9f76799a7acf760895aff0df19e457d9f220c`); `s11-archimate-b-hld-v1`
`01a23b27-c81c-7bea-bbae-d3b943277526` (graph
`22a0133b583a21a09ba7d522332028f29dafd9e9d9ab0f6df8fba1230a9fd193`, render
`577848b45165c322f1b2676aaa554c472ef757f92c76df1bf50f33a57efbcd6e`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=85 reads=34`
(run 20261203T090320Z, exit 0). `--verify --project S11`: OK ×2, `verify S11: ok`. Second apply
`writes=0` (run 20261203T090931Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
