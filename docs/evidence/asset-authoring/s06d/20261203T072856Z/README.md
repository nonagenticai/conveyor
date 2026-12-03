# S06d — the interaction connector standard's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P9 (register row 24)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23ad5-483d-7e2f-a8db-cc3f7db89003` (approved) | `01a23ad5-2ca0-73e3-8f31-717c002d62c0` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23ad7-b02c-7a6b-b7fa-f38d97748f62` (approved) | `01a23ad7-9589-74bf-92af-62888252d80e` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23ad7-ecbe-72d9-bdcc-df26a9c122f4`).

Models: `s06d-archimate-a-psa-v1` `01a23ace-8efe-7009-b157-593365d9260c` (graph
`1d6c5f220a0ef7fab6e55b347e966548be103d65c8b56f7ff45da47786c79af7`, render
`e27cefa9c3b6eb3c485f1f993c0d10519a6dc587ee916e06ef4e4cc9324a07cb`); `s06d-archimate-b-hld-v1`
`01a23ad5-7de6-787d-b527-bd11372c9327` (graph
`74f02b1ad29842cdbccf6ee7fab2b1a30b7399ff40a9bfd50eb84cdf8992aabb`, render
`29ab0f9a38c2f1ba43635ad3996121e350880be3c2dab1c051c23f3dbef31e8e`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `artifacts_supersede` → `artifacts_update` →
`artifacts_link` → `artifacts_approve`. First apply `writes=123 reads=30` (run
`20261203T072856Z`, exit 0). `--verify --project S06d`: OK ×2, `verify S06d: ok`. Second apply
`writes=0` (run `20261203T074021Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23ad5-2ca0-…`, `01a23ad7-9589-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T090049Z) published both documents of this project. The statement above records the state at apply time.
