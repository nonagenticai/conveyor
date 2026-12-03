# S00 — the usage inventory's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice C1 (register row 16)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23a58-1e5b-7240-8dd3-08447e725ecd` (v3, approved) | `01a23a58-0440-77ab-819e-0052a66f2fe4` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23a5e-442e-73e8-a65e-16cf20d17dac` (v3, approved) | `01a23a5b-3768-716b-ab9b-3b5479e119a3` | `models/b_hld.archimate.json` / `view-capability-map` |

Each row supersedes the approved prose row it replaces (`superseded` in the record, never
edited). The capability map carries a `derivation` link to the solution concept.

## The acts, in order

`models.create` → `model_elements.create` / `model_relationships.create` → `model_views.create` →
`view_objects.create` / `view_connections.create` → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `architecture.artifacts_supersede` →
`architecture.artifacts_create`/`update` → `architecture.artifacts_link` →
`architecture.artifacts_approve`. First apply `writes=138`; the link fix re-apply `writes=6`.

## Verified

- `--verify --project S00`: `OK solution_concept`, `OK business_capability_map`; `verify S00: ok`.
- Idempotence: second full apply `writes=0` (run `20261203T052430Z`).

## Discrepancies named (not repaired)

1. **The derivation link is part of the source, not an afterthought.** The first apply created both
   artefacts but `--verify` failed: *no derivation or realization link touches this artefact*.
   Declaring `business_capability_map → solution_concept` (`derivation`) in the binding and
   re-applying fixed it. Later slices carry the link from the start.
2. **The re-apply superseded its own approved row.** The link fix created v3 from the v2 the first
   apply had approved — the harness's update path, recorded here rather than presented as a clean
   first pass.
3. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
4. **The renders are attachments, not published pages.** `documents.create` stores the SVG
   byte-backed and the engine publishes text-bodied outputs only; the artefact metadata and
   entries are the public record.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T085811Z) published both documents of this project. The statement above records the state at apply time.
