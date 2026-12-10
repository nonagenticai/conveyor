# S19 — the eval-authoring lifecycle, live

Unit: conveyor#1327 (part P39) · branch `issue/1327-retrofit-sweep`
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Id |
|---|---|
| Source asset (`governed_asset` SOP source) | `01a23a44-4aae-71bf-b3df-43c5f323522e` |
| Procedure (published) | `01a23a44-4b4d-76c7-bed8-a035c2e882b2` |
| Process | `01a23a44-4bb6-7533-9c6d-ac45fad57e75` |
| Step-table document (published) | `01a23a46-17a5-7624-958c-9a9d5899ed3f` |
| Typed artefact `process_flow` (approved) | `01a23a46-52ba-7b44-be41-a9b00c7383b9` |
| `procedures.publish` approval | `01a23a45-4be1-74be-b03a-f3a44b467642` — approved, human decision |

The source is `docs/architecture/s19/processes/eval_authoring_lifecycle.bpmn`; the binding is
`processes/eval_authoring_lifecycle.json`. The act receipts are `01-…`–`07-…` in this directory.

## The acts, in order

`procedures.ingest_process` → `procedures.validate` (valid) → `procedures.review_source`
(approved by the designated seat under its standing delegation, with the binding's review note) →
the publish refused until the human gate → `approvals.request` (approved by the designated
`conveyor-approver` over the user-token route) → `procedures.publish` → `documents.compose`
(step table) → `documents.request_publish` → `documents.publish` → `architecture.artifacts_create`
(renderer `none`, one entry per step) → `architecture.artifacts_approve`. `writes=7`.

## Verified

- `--verify --project S19`: `OK solution_concept`, `OK business_capability_map`,
  `OK process_flow`; `verify S19: ok`.
- Second `--apply --process eval_authoring_lifecycle`: `writes=0` (the idempotence run).

## Discrepancies named (not repaired)

1. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   the live verify is the truth until the pack lane refreshes.
2. **The register's authored numerator mixes denominators.** The process binding counts in the
   numerator against the project's approved ArchiMate keys — the instrument display quirk first
   named in Unit 2.
3. **The step table's action text is the BPMN element id and every kind is `computed`.** The
   converter's documented gap; the ids are readable by design.
4. **No BPMN image renderer.** The artefact carries `renderer: none`; the XML and the step table
   are the record (#1235 is a separate lane).
