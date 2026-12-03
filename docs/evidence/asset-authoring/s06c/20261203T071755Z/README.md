# S06c — MCP tasks' two diagrams, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P8 (register row 23)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23ac8-d267-7be6-9e12-35cbe3547834` (approved) | `01a23ac8-b7a4-728f-99f5-534829e652b5` | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23aca-7b35-7481-911a-26a2bc77f56a` (approved) | `01a23aca-616d-751c-931d-b3eb7f589de5` | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23aca-b7a2-7ac4-b61c-16cf11a5e1ec`).

Models: `s06c-archimate-a-psa-v1` `01a23ac4-7646-7ad0-942f-8ca44a80bf55` (graph
`6c5f827440434ba89ad35700a974ec340b59d0006f5565e264aa4ed1a56f4f84`, render
`ae60f7a06472a973a8faf2e3ec081daee6741944761c8405298eff9b8bb326b6`); `s06c-archimate-b-hld-v1`
`01a23ac9-0611-759c-b8dd-3e8e4fc768a7` (graph
`271f104305da78ca8037b148ecb37b7b2b65862e9bfb02685eaaf0c0318048c9`, render
`4edbd6ad39a1da841e635d4b30b733c7a6937c3e506f103bdfa9c9ba98933d77`).

## Acts and verification

`models.create` → elements/relationships → views → `models.validate` → `models.publish` →
`models.render` → `documents.create` → `artifacts_supersede` → `artifacts_update` →
`artifacts_link` → `artifacts_approve`. First apply `writes=77 reads=35` (run
`20261203T071755Z`, exit 0). `--verify --project S06c`: OK ×2, `verify S06c: ok`. Second apply
`writes=0` (run `20261203T072557Z`).

## Discrepancies named (not repaired)

1. **The renders are attachments, not published pages.** The two documents
   (`01a23ac8-b7a4-…`, `01a23aca-616d-…`) stay unpublished; the engine publishes text-bodied
   outputs only. The artefact metadata and entries are the public record.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.

**Addendum (2026-12-03):** since #1352 the harness publishes the stored document; the `--publish-documents` heal (run 20261203T090026Z) published both documents of this project. The statement above records the state at apply time.
