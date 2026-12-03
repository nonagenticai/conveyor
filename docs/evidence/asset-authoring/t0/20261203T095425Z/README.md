# T0 — model and contracts' two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P20 (register row 35)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b56-3e3a-7eb9-96c5-48b798c56eaf` (approved) | `01a23b56-2056-771c-918f-39c0dfa22ef8` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b57-95c1-7d5c-87a1-8971f4545315` (approved) | `01a23b57-741f-77ab-a98f-b03aa6cc758c` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b57-aeb9-73a1-b6db-83b0f50ea6d1`).

Models: `t0-archimate-a-psa-v1` `01a23b53-ac15-7ebd-91ca-44245b4a9823` (graph
`08883b98a20609204f15fa4505678fcf4b5758adc930807e989c49b0e4f17cac`, render
`a9a452369730581e544faafda4443980b02f36c4d15491622cf9d10014a2befd`); `t0-archimate-b-hld-v1`
`01a23b56-54b9-77cc-85ef-e31fe5ee18b5` (graph
`9b935c5f31b7b67442dc8244de45f7c330c08edca9a43aa640511eba2885cc75`, render
`cdf957c3f81622ded32a28904ed5b328c3bf8c195e862af9c0de1db4467983d0`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=129 reads=34`
(run 20261203T095425Z, exit 0). `--verify --project T0`: OK ×2, `verify T0: ok`. Second apply
`writes=0` (run 20261203T095925Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
