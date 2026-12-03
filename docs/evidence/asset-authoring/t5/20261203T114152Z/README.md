# T5 — the kata's two diagrams and its improvement loop, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P33 (register row 48)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23bb8-dc8d-75d8-b639-42cd70ac346b` (approved) | `01a23bb8-bec4-7194-a884-e1aaf1675c58` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23bb9-c3ec-7cb9-8f8f-96b73e2a524d` (approved) | `01a23bb9-a546-7510-a399-7bdf3af83d0d` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23bbb-0f02-720a-957e-e38b50bc3dab` (approved) | procedure `01a23bba-1abd-7208-90d0-69a6a27791c5` (published) | `processes/kata_improvement_loop.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23bb9-dc41-7a22-9f31-137a8e99f5e8`). The process_flow binds the ordered improvement loop
(observe, open with an instrument and a pre-registered prediction, candidate, held-out measure, a
distinct person adopts or reverts, propagate, close).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T114152Z) stopped at the publication gate — nothing was
published. The re-apply under approval `01a23bba-7f71-7ffa-9518-952ab8e51cf5` wrote 7 acts (run
20261203T114657Z).

## Verified

- `--verify --project T5`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T5: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T114756Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23bba-7f71-7ffa-9518-952ab8e51cf5` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
