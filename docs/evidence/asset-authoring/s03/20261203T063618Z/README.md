# S03 — the domain and schema's two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P5 (register row 19)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23aa4-b608-7628-b864-29898587924a` (approved) | `01a23aa4-9be7-7166-9d18-d5f92f2115c7` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23aa8-4281-7052-aab8-3a85797199cc` (approved) | `01a23aa8-2906-7203-88d9-cb78a7899cd2` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23aa8-8354-7d7c-ad39-556f09c2421b`).

The models: `s03-archimate-a-psa-v1` `01a23a9e-5d70-7d90-9bb0-1835fdfa7fef` (graph
`3a3a2bf239dde716fa4f1933c54b45d211cea7c2f263909ff4d56ae672972168`, render
`1387b6bcc00eba0f7b138f553e7ad19921036c5fde78e0666795282dbe2c1c98`); `s03-archimate-b-hld-v1`
`01a23aa4-eb1d-71a3-808d-27da4fbcf859` (graph
`1106bc70d2ecd4f2142f357e7fd7d183d1cef63959430f3a4e85c7179b5f28b0`, render
`4cec511119fd0cc175ae74e65883292cd2445959593b5ec26400d00534a6dadd`).

## The acts, in order

`models.create` → elements/relationships → `model_views.create` → view objects/connections →
`models.validate` → `models.publish` → `models.render` → `documents.create` →
`architecture.artifacts_supersede` → `architecture.artifacts_update` → `architecture.artifacts_link`
→ `architecture.artifacts_approve`. First apply `writes=135 reads=32` (run
`20261203T063618Z`, exit 0).

## Verified

- `--verify --project S03`: `OK solution_concept`, `OK business_capability_map`;
  `verify S03: ok`.
- Idempotence: second full apply `writes=0` (run `20261203T064838Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23aa4-9be7-…`, `01a23aa8-2906-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T085917Z) published both documents of this project. The statement above records the state at apply time.
