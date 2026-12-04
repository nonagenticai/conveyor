# S02 — the skeleton's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P4 (register row 18)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23a98-6f90-79aa-b0d0-53f643852017` (v5, approved) | `01a23a98-5366-71ce-8572-672eeba3704f` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23a9b-d93d-7d32-b3d8-499bcaa361e5` (v5, approved) | `01a23a9b-bd80-7213-b1bb-d246359bfe50` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace (`superseded` in the record, never
edited). The capability map carries a `derivation` link to the solution concept
(`01a23a9c-1602-7bc8-8cca-487fc2e75713`), declared in the binding from the start.

The models: `s02-archimate-a-psa-v1` `01a23a92-4031-7d0b-b8ea-475aac3e2d58` (graph
`1df8f5432f6970cce02bbffc366ad9fa3b2adfc7db5182585b8e51de1b476999`, render
`e958cacc987531339537d3f7c5271dc38b86b976072b6e608becfdf0c72f8a59`); `s02-archimate-b-hld-v1`
`01a23a98-a805-7b7a-a337-bb8b755a130a` (graph
`064bff030fa76287733503b5983f45043ef851411cab7eb83c16e59322d05b99`, render
`64a080177c8eb6b4c6d04480d944a3dfb91728010ff8ef647018b269e7ffaf4b`).

## The acts, in order

`models.create` → `model_elements.create` / `model_relationships.create` → `model_views.create` →
`view_objects.create` / `view_connections.create` → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `architecture.artifacts_supersede` →
`architecture.artifacts_update` → `architecture.artifacts_link` → `architecture.artifacts_approve`.
First apply `writes=125 reads=34` (run `20261203T062304Z`, exit 0).

## Verified

- `--verify --project S02`: `OK solution_concept`, `OK business_capability_map`;
  `verify S02: ok`.
- Idempotence: second full apply `writes=0` (run `20261203T063503Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** `documents.create` stores the SVG
   byte-backed and the engine publishes text-bodied outputs only; documents
   `01a23a98-5366-…` and `01a23a9b-bd80-…` stay unpublished. The artefact metadata and entries
   are the public record (the same engine limitation named in P0, S00 and S01).
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T085855Z) published both documents of this project. The statement above records the state at apply time.
