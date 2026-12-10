# S09 — documents, integrations and metrics' two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P12 (register row 27)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23afb-f067-7633-8a49-24baae6839d8` (approved) | `01a23afb-ccc9-757b-ad73-91caa44d37db` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b01-2dc9-7a2c-815c-c0ecc7757b91` (approved) | `01a23b01-0d5c-77af-9da4-0fb87fe362b1` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b01-804e-79fa-adb5-339491184fd4`).

Models: `s09-archimate-a-psa-v1` `01a23af5-7a8a-7be6-b236-ead0babc4fa7` (graph
`c6f383c9f32ce31d4763f87bea2bea62aabe9a5a66376470ea0669038b34f68c`, render
`4e90adf8d716e1a9378ea28c78fbc29bb8e16c5c1dcc4fa83bba59fdfd78c108`); `s09-archimate-b-hld-v1`
`01a23afc-3d13-795a-a6a9-660ce0bb263a` (graph
`3bc8729dc3b430cdff70c5b587412e3370b4dbe36d92b1430209c83c9b14a77a`, render
`8bd7bc6f5a55f3b6b6581047065ca0e9075878153b2e920bec6b7dbffead69e1`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `artifacts_supersede` → `artifacts_update` →
`artifacts_link` → `artifacts_approve`. First apply `writes=125 reads=29` (run
`20261203T081127Z`, exit 0). `--verify --project S09`: OK ×2, `verify S09: ok`. Second apply
`writes=0` (run `20261203T082610Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23afb-ccc9-…`, `01a23b01-0d5c-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T090221Z) published both documents of this project. The statement above records the state at apply time.
