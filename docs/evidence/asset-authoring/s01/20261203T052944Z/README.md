# S01 — the UI spike's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P3 (register row 17)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23a67-3414-7559-942e-b0736302cf62` (v5, approved) | `01a23a67-1a10-7369-9760-95bc390b54c3` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23a69-e457-7ab9-a1ee-285e43732ca6` (v5, approved) | `01a23a69-c98d-747c-8196-d8a474953f3d` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace (`superseded` in the record, never
edited). The capability map carries a `derivation` link to the solution concept
(`01a23a6a-20a8-76dc-9ea3-8cb877632b77`), declared in the binding from the start — the S00
lesson.

The models: `s01-archimate-a-psa-v1` `01a23a61-6d1f-7d03-afb3-9c46dd5683b4` (graph
`c06965a9d8dc153e585d9fbb8904acbeb7de7f2a1704ad45edbde802ace266d1`, render
`6ee84a0171ae2a0bc242f6814967ec5add8f0e24ed1a78b7d2bfbb2307ab1689`); `s01-archimate-b-hld-v1`
`01a23a67-69b8-7ee8-98e9-ebe11fd62b42` (graph
`7d83be1bf9e4967bbfd542cae690bc46df7307deca23c8d1e26cba81199e1112`, render
`1700f24c7bbd375c3e0e2b0b9015810d27a1ae3892d381f96926a6031365e813`).

## The acts, in order

`models.create` → `model_elements.create` / `model_relationships.create` → `model_views.create` →
`view_objects.create` / `view_connections.create` → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `architecture.artifacts_supersede` →
`architecture.artifacts_update` → `architecture.artifacts_link` → `architecture.artifacts_approve`.
First apply `writes=113 reads=31` (run `20261203T052944Z`, 113 acts, exit 0).

## Verified

- `--verify --project S01`: `OK solution_concept`, `OK business_capability_map`;
  `verify S01: ok`.
- Idempotence: second full apply `writes=0` (run `20261203T054848Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** `documents.create` stores the SVG
   byte-backed and the engine publishes text-bodied outputs only; documents
   `01a23a67-1a10-…` and `01a23a69-c98d-…` stay unpublished. The artefact metadata and entries are
   the public record (the same engine limitation named in P0 and S00).
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T085836Z) published both documents of this project. The statement above records the state at apply time.
