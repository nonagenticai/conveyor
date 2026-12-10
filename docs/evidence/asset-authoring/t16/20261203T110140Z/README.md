# T16 — SOP and process-document ingestion's two diagrams and its lifecycle, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P28 (register row 43)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b93-2567-76b2-9679-6582021a7b4c` (approved) | `01a23b93-08bb-776b-9f2b-c26093806631` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b94-3835-7fc4-8233-44ea352bf8ea` (approved) | `01a23b94-1a85-77ce-bb59-252a615f1677` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23b95-b320-76f6-b541-b7eb6f4cfad5` (approved) | procedure `01a23b94-8ce6-74d4-a957-b166ef418993` (published) | `processes/procedure_ingestion_lifecycle.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23b94-4f99-7704-a04f-dad583e69176`). The process_flow binds the ordered ingest → validate →
draft → human review → publish lifecycle with re-ingest versioning and the rule that an unreviewed
source never binds.

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T110140Z) stopped at the publication gate — nothing was
published. The re-apply under approval `01a23b94-f0ee-7a76-b56b-5ea552c2c945` wrote 7 acts (run
20261203T110554Z).

## Verified

- `--verify --project T16`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T16: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T110717Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23b94-f0ee-7a76-b56b-5ea552c2c945` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
