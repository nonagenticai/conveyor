# S12 — the UI build-out's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P15 (register row 30)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b2f-90a6-742a-a934-63717b983b19` (approved) | `01a23b2f-70b0-7261-a445-1ee5f530ec42` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b30-7ce3-73ee-a0e0-655ca91dcf77` (approved) | `01a23b30-5f8f-7533-805a-8ae42287a4c3` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b30-97f3-7f98-8dc2-a99ce0c543c8`).

Models: `s12-archimate-a-psa-v1` `01a23b2d-1e8e-7b43-9bc9-818c1799eb41` (graph
`21f934bcb5ebdeafd1bec7b5948e99f2b2d11df567994bd3ec0d03130857ba25`, render
`d35c88a3d7ea1e74ebafe1e7529fa5031785ab700be9c59bec39699e635614d2`); `s12-archimate-b-hld-v1`
`01a23b2f-a4b8-7e10-b294-e51a561d8103` (graph
`23bd98f33a4ffdef60507ac57ce4d18562960b08c892f8bfd97e826aae236caf`, render
`99ad51ae2b29593538d70f908fd9351629385a226c775589048773532a9f5183`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → **`documents.publish`** → `artifacts_supersede` →
`artifacts_update` → `artifacts_link` → `artifacts_approve`. First apply `writes=107 reads=34`
(run 20261203T091218Z, exit 0). `--verify --project S12`: OK ×2, `verify S12: ok`. Second apply
`writes=0` (run 20261203T091645Z).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
