# T2 — the decision ladder's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P30 (register row 45)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23ba4-9f08-7026-a4a6-41bf8edaed2f` (approved) | `01a23ba4-7e6c-71b2-abe2-7d88965c33f1` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23ba6-7e72-7697-9633-e79ac3fc3eb5` (approved) | `01a23ba6-5e18-77b3-a07f-f4ff06640db0` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23ba6-970c-7b68-bed0-995e2c99f34e`).

Models: `t2-archimate-a-psa-v1` `01a23ba1-1e5a-7998-bac1-fc5ff1cd9679` (graph
`4e8451a145734349c17e9db0028d0701cdfe146fd5b8d0003d9fb84e812d0de8`, render
`dedc4360d66cf471a7f89c03b9d47660db5af210a67b991fc31eaa0d5ccdf03b`); `t2-archimate-b-hld-v1`
`01a23ba4-b36a-756e-8671-68eaf04b61b2` (graph
`d5bea8b76d68d40746dc7da25aed25d477dae24f81bb887d92dbaef58dfb2f0a`, render
`10d90ce9f7c3ca989a1963d3acfced67a7b2de7b6377092d1cf4cbce0614c487`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=175 reads=34`
(run 20261203T111900Z, exit 0). `--verify --project T2`: OK ×2, `verify T2: ok`. Second apply
`writes=0` (run 20261203T112534Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
