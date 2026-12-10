# T7 — the operations capability's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P35 (register row 50)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23bc7-22b1-7be5-a434-29b7c76e299e` (approved) | `01a23bc7-036c-7608-8279-9b3693ccff1e` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bc8-4f19-73ac-a7a2-77f42613b07f` (approved) | `01a23bc8-300a-773e-b03d-cd1c6ea888b5` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23bc8-68e3-722d-88d7-8a4eaf8c5242`).

Models: `t7-archimate-a-psa-v1` `01a23bc4-9daf-7189-b5e6-612f0bcde53a` (graph
`ee7dae8aaa41fa38e71525ff6d292a8e368ba2107162b68f0dffc222de2359a6`, render
`5908a855e82de64bf840fa85168feff3040603f428b155daf294969e206bf9d0`); `t7-archimate-b-hld-v1`
`01a23bc7-362b-7306-a54c-5aa77325e57d` (graph
`45b57a5a8178d5eb9a38f1a49735d0dce5d50040bba059d5f1270088e4dcf59b`, render
`5721bee59b64163f035e813e2d8b0f09a332e804ba408c52fd44f6b7e359dfe2`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=121 reads=34`
(run 20261203T115746Z, exit 0). `--verify --project T7`: OK ×2, `verify T7: ok`. Second apply
`writes=0` (run 20261203T120231Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
