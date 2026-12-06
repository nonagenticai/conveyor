# S04 — the action registry's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P6 (register row 20)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23ab2-61de-7e11-ae6c-9fa4806fbf14` (approved) | `01a23ab2-4698-764f-ad03-7188c011bcc9` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23ab5-ad40-7d49-9536-b50040b72cf3` (approved) | `01a23ab5-9353-7108-a1a6-85a9a34ade2b` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23ab5-eaf4-7954-9c53-1615ea37e6fc`).

The models: `s04-archimate-a-psa-v1` `01a23aac-4755-722e-a7cb-c8659567a8e1` (graph
`146b5266986ac4280e11e853805738cf9dc78291b4ebb9e8a92104677b2923ae`, render
`5acebff6c70dd6b6826b86b8b176aaa45e1246a1ffe79fd7c912a4a3704d81af`); `s04-archimate-b-hld-v1`
`01a23ab2-97bb-740d-9a0b-59be5ef37c97` (graph
`97e03ea5b9aa1f92135722285d1e56e8bcf34f00750b973510c5ebcec8bd5e0c`, render
`509a153e5305fa0891c6c9239a17db0cb890e37133cef92f6a6438cbad02c267`).

## The acts, in order

`models.create` → elements/relationships → `model_views.create` → view objects/connections →
`models.validate` → `models.publish` → `models.render` → `documents.create` →
`architecture.artifacts_supersede` → `architecture.artifacts_update` → `architecture.artifacts_link`
→ `architecture.artifacts_approve`. First apply `writes=127 reads=32` (run
`20261203T065129Z`, exit 0).

## Verified

- `--verify --project S04`: `OK solution_concept`, `OK business_capability_map`;
  `verify S04: ok`.
- Idempotence: second full apply `writes=0` (run `20261203T070312Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23ab2-4698-…`, `01a23ab5-9353-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T085942Z) published both documents of this project. The statement above records the state at apply time.
