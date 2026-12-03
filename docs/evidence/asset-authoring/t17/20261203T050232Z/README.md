# T17 — the tenant asset-authoring lifecycle, live

Unit: conveyor#1327 (part P39) · branch `issue/1327-retrofit-sweep`
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Id |
|---|---|
| Source asset (`governed_asset` SOP source) | `01a23a47-dbd4-7be7-a62c-0c33e65bd2d4` |
| Procedure (published) | `01a23a47-dc7b-71f4-9a41-c50da0a58458` |
| Process | `01a23a47-dce5-7bee-abc4-8b7c96481fbf` |
| Step-table document (published) | `01a23a48-b861-7009-bfa5-7f20544ffc26` |
| Typed artefact `process_flow` (approved) | `01a23a48-f5c8-7030-b122-775817c2e10e` |
| `procedures.publish` approval | `01a23a48-2f58-7705-ac9a-e26f68048a42` — approved, human decision |

The source is `docs/architecture/t17/processes/asset_authoring_lifecycle.bpmn`; the binding is
`processes/asset_authoring_lifecycle.json`. The act receipts are `01-…`–`07-…` in this directory.

## The acts, in order

`procedures.ingest_process` → `procedures.validate` (valid) → `procedures.review_source`
(approved by the designated seat under its standing delegation, with the binding's review note) →
the publish refused until the human gate → `approvals.request` (approved by the designated
`conveyor-approver` over the user-token route) → `procedures.publish` → `documents.compose`
(step table) → `documents.request_publish` → `documents.publish` → `architecture.artifacts_create`
(renderer `none`, one entry per step) → `architecture.artifacts_approve`. `writes=7`.

## Verified

- `--verify --project T17`: `OK solution_concept`, `OK business_capability_map`,
  `OK process_flow`; `verify T17: ok`.
- Second `--apply --process asset_authoring_lifecycle`: `writes=0` (the idempotence run).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   the live verify is the truth until the pack lane refreshes.
2. **The register's authored numerator mixes denominators.** The process binding counts in the
   numerator against the project's approved ArchiMate keys — the instrument display quirk first
   named in Unit 2.
3. **The step table's action text is the BPMN element id and every kind is `computed`.** The
   converter's documented gap; the ids are readable by design.
4. **The dependency refusal is at the draft attempt, not at publish.** T17's own evidence records
   this gap; the BPMN models the refusal where the design places it.
