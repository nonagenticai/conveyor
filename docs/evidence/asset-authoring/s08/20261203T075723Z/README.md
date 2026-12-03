# S08 — governance, modelling and export's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P11 (register row 26)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23aef-02f0-7cd3-a964-4321ff84a560` (approved) | `01a23aee-e77a-77cc-b2a2-bc8ff16f21c3` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23af1-cfdf-7120-9b6d-ee4e8fc30f2b` (approved) | `01a23af1-b584-70fd-845e-9a68db86beaa` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23af2-0b70-7a03-97ca-f0dc19b51db2`).

Models: `s08-archimate-a-psa-v1` `01a23ae8-99ca-7d09-9e4a-29b43473394e` (graph
`6ea220a205db2f1bbc35a9455e8e985e2fa73ea1e3b02f18bca8e5a4677dbcd2`, render
`29f0f0aa2afef46638fc6b16071639a58d9ca302aeae658cd76872993759de1d`); `s08-archimate-b-hld-v1`
`01a23aef-3790-79da-ac94-8e3b5273c31c` (graph
`bc4afcceacf53ab56a884edf9f3d2918dcf82ac61a5c95f6a8aba2739fcceb14`, render
`f1edf06d9bade36877562e00c2fd109dc6fb0b2def4512afc5ebfba38b71c733`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `artifacts_supersede` → `artifacts_update` →
`artifacts_link` → `artifacts_approve`. First apply `writes=123 reads=32` (run
`20261203T075723Z`, exit 0). `--verify --project S08`: OK ×2, `verify S08: ok`. Second apply
`writes=0` (run `20261203T080854Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23aee-e77a-…`, `01a23af1-b584-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T090133Z) published both documents of this project. The statement above records the state at apply time.
