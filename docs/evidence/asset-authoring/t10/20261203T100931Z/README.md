# T10 — the SAFe cadence's two diagrams and cadence lifecycle, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P22 (register row 37)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b64-0afb-7fe4-b832-dbb70da7bb7b` (approved) | `01a23b63-eb2e-71c4-9bd1-6256ecbb7b83` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b65-b212-7bf1-9588-28d20815e4de` (approved) | `01a23b65-9451-73f6-942b-5488756e9616` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23b67-0353-7251-9bf5-c86e1b0f2dc8` (approved) | procedure `01a23b66-1042-7b39-bdfa-a5f9ecd620cf` (published) | `processes/programme_cadence_lifecycle.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23b65-caf2-7f5b-8476-037c57cd9b54`). The process_flow binds the record's role-executed
cadence (person-approved PI plan gates materialisation, demo needs typed evidence, retro findings
become lessons, tranche review continues/pauses/stops on evidence).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T100931Z) brought both ArchiMate keys live and stopped at
the publication gate — nothing was published. The re-apply under approval
`01a23b66-7bb6-7dac-8e30-9253369fda27` wrote 7 acts (run 20261203T101512Z).

## Verified

- `--verify --project T10`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T10: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T101609Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23b66-7bb6-7dac-8e30-9253369fda27` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
