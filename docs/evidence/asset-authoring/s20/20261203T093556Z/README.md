# S20 — the eval hillclimb's two diagrams and its round protocol, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P18 (register row 33)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b45-1cfb-7bdd-b21e-e12e87459800` (approved) | `01a23b44-fc08-70e3-8f22-8739d89f7d66` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b46-5621-7240-9090-5fabc36578f0` (approved) | `01a23b46-3690-7546-98c0-e6397f26a623` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23b47-cdd1-7ef6-9b40-60602f68668c` (approved) | procedure `01a23b46-ad69-7c5b-a6ae-1b14b331d47b` (published) | `processes/hillclimb_round.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23b46-6ee3-7d7d-bd92-1ab26849df02`). The process_flow binds the design's ordered round
protocol (plan sign-off before round 1, optional per-round approval, mandatory stall triage, a
person applies the winner).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. The first apply (run 20261203T093556Z) brought both ArchiMate keys live and stopped
at the publication gate — nothing was published. The re-apply under approval
`01a23b47-172d-7864-94aa-fcc9518854c2` wrote 7 acts (run 20261203T094102Z).

## Verified

- `--verify --project S20`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify S20: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T094203Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23b47-172d-7864-94aa-fcc9518854c2` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive; nothing was
   published before the decision.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
