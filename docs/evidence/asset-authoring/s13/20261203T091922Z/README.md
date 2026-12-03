# S13 — the process engine's two diagrams and its run lifecycle, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P16 (register row 31)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b36-ca46-726c-9d21-b6a440e9aa44` (approved) | `01a23b36-ac6c-70d7-8933-58ccfe44c983` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b38-20a2-7279-9c52-237f8d53fbec` (approved) | `01a23b37-ffb0-70c5-862d-0d7c8cf8a2cd` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23b39-a941-7dfb-b174-6eacbce7257c` (approved) | procedure `01a23b38-818d-72c9-8445-b50cb3c38542` (published) | `processes/process_execution_lifecycle.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23b38-3b3e-7c8b-baa0-26953f7bfa0a`). The process_flow binds the design's own run lifecycle
(execute by kind → judge → accept, or rerun with a reason max 2 then BLOCKED to the coach, or wait
on outage; a gate parks and resumes) — a required determination, not a duplicate of the 348
runtime flows, which are cited as catalogue data.

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T091922Z) brought both ArchiMate keys live and then stopped
at the publication gate — by design, nothing was published. The re-apply under approval
`01a23b39-128d-7e32-9558-d90aba0fe171` wrote 7 acts (run 20261203T092536Z).

## Verified

- `--verify --project S13`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify S13: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T092637Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** The process_flow stopped at
   `procedures.publish`; approval `01a23b39-128d-7e32-9558-d90aba0fe171` (gate
   `procedures.publish`, target = the procedure id) was opened with the evidence waiver and
   decided by the designated `conveyor-approver` under the 2026-11-30 directive. Nothing was
   published before the decision.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
