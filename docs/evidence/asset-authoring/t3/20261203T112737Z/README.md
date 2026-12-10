# T3 — the PM job's two diagrams and its lifecycle, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P31 (register row 46)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23baa-ca4a-72d9-9c78-788b2d65a653` (approved) | `01a23baa-aaaa-757f-b456-025cb88d2eb7` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bac-1728-7800-9bde-3a396c0d3432` (approved) | `01a23bab-f871-73f7-a62f-75988fe63f46` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23bad-7208-74a5-9dbf-2f8e85b7527e` (approved) | procedure `01a23bac-7032-7c32-8f84-d3d3f111806e` (published) | `processes/pm_job_lifecycle.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23bac-2e66-7552-beaf-f118928272e3`). The process_flow binds the record's solution-concept
edges: the ordered PM job (charter → WBS → baseline → gate → closure, with change requests
returning to the baseline).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T112737Z) stopped at the publication gate — nothing was
published. The re-apply under approval `01a23bac-d800-7283-90d8-23ebef91328b` wrote 7 acts (run
20261203T113203Z).

## Verified

- `--verify --project T3`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T3: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T113306Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23bac-d800-7283-90d8-23ebef91328b` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
