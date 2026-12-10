# T12 — the one organisation loop's two diagrams and its process, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P24 (register row 39)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b77-0229-731e-aa63-b1b1db3e0176` (approved) | `01a23b76-e422-7721-b30c-61cb2dd27253` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b78-5a62-7e64-9708-037135033d47` (approved) | `01a23b78-3ac4-70c5-830c-a0f01d999df1` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23b79-adda-7aaf-9a81-192dbd069f4e` (approved) | procedure `01a23b78-b64d-71e8-b8f1-15a5e7cab008` (published) | `processes/organisation_loop.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23b78-7263-7f02-8e77-4b3aeb051edb`). The process_flow binds the record's ordered organisation
loop (request → PM charter → bound run → coach card → kata → development project → deploy →
incident → lesson, audited and within budget).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T103028Z) stopped at the publication gate — nothing was
published. The re-apply under approval `01a23b79-1a0c-7da4-b34d-cce06dd42cfe` wrote 7 acts (run
20261203T103530Z).

## Verified

- `--verify --project T12`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T12: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T103632Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23b79-1a0c-7da4-b34d-cce06dd42cfe` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
