# S07 — requirements, catalogues and search's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P10 (register row 25)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23ae1-250b-7119-b5ea-53fc8c590b96` (approved) | `01a23ae1-09d6-752a-a94a-d3d2d93bd15e` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23ae4-e2a6-780b-b2c4-179bb0a6bc76` (approved) | `01a23ae4-c4d9-72dd-875e-7d579915fff0` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23ae5-1ed3-74ff-a57b-f3529cb761fb`).

Models: `s07-archimate-a-psa-v1` `01a23adb-4afc-790c-bb19-678dd1e0ed35` (graph
`23fcc795c108ae7d9465f66179796cea0c3f9b5e50cb7f4f5389b5a8df1e83c4`, render
`292768d87863d70b6c4e8d5dbb45b3ac3d1c893b10ad31065cfc0c011c98c1c6`); `s07-archimate-b-hld-v1`
`01a23ae1-5a6b-700a-9bc9-61c6894de749` (graph
`bc8ae3c5820541e85f50ad048f2573fafc1c85d9966110e62028579b45983d16`, render
`5645b2a88e448ebd559e0567c7b4de64fd5ffaffe318a23f4ad3f53f6531bdb8`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `artifacts_supersede` → `artifacts_update` →
`artifacts_link` → `artifacts_approve`. First apply `writes=125 reads=32` (run
`20261203T074251Z`, exit 0). `--verify --project S07`: OK ×2, `verify S07: ok`. Second apply
`writes=0` (run `20261203T075450Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23ae1-09d6-…`, `01a23ae4-c4d9-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T090109Z) published both documents of this project. The statement above records the state at apply time.
