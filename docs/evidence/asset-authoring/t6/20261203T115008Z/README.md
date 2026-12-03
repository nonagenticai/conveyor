# T6 — the development project's two diagrams and its lifecycle, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P34 (register row 49)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23bbf-e8e8-7a23-bce1-f7c46d6bfd34` (approved) | `01a23bbf-ca19-7100-a0bb-ebbba54b98f3` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bc0-84c1-711f-99d8-1295700b8dd5` (approved) | `01a23bc0-63c0-76df-8a4b-ee370a175cbf` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23bc1-e5e2-7419-ab08-49bc98c6d5bf` (approved) | procedure `01a23bc0-e29f-7d06-8b3c-be4dd5d654ea` (published) | `processes/development_project_lifecycle.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23bc0-9d44-722d-8b47-a68083e2ddeb`). The process_flow binds the ordered project lifecycle
(independent review, merge and deploy gates; SPEC_V2 §9.1 steps 1–9).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T115008Z) stopped at the publication gate — nothing was
published. The re-apply under approval `01a23bc1-4c8a-7339-a757-4a7a38fa353c` wrote 7 acts (run
20261203T115425Z).

## Verified

- `--verify --project T6`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T6: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T115524Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23bc1-4c8a-7339-a757-4a7a38fa353c` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
