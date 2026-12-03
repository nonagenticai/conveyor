# T15 — tool authoring's two diagrams and its lifecycle, live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P27 (register row 42)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b8b-f98a-7502-90fd-bd31a6288828` (approved) | `01a23b8b-d93f-7666-8d14-962f3cd459ca` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b8d-32ce-7540-89e6-3d8bbdd04d3c` (approved) | `01a23b8d-1665-7151-ba87-054a55bde703` (published) | `models/b_hld.archimate.json` / `view-capability-map` |
| `process_flow` | `01a23b8e-92d5-7d1e-83fb-5a4f53dd24f8` (approved) | procedure `01a23b8d-90d6-737f-a046-28230cd47bb3` (published) | `processes/tool_authoring_lifecycle.json` + `.bpmn` |

The capability map carries a `derivation` link to the solution concept
(`01a23b8d-4bf6-75f3-9e55-89bd46516b73`). The process_flow binds the design's ordered authoring
lifecycle (draft → validate/replay → security review with a named approver for a destructive tool →
publication behind a human-default policy → binding → one audited call → promotion request).

## The acts

`models.create` → elements/relationships → views → validate → publish → render → `documents.create`
→ **`documents.publish`** → artefacts → link → approve for both ArchiMate keys;
`procedures.ingest_process` → `procedures.validate` → `procedures.review_source` →
**`procedures.publish`** (human gate) → `architecture.artifacts_create` + approve for the
process_flow. First apply (run 20261203T105224Z) stopped at the publication gate — nothing was
published. The re-apply under approval `01a23b8d-fc64-7db4-a47d-3f33ac2bca62` wrote 7 acts (run
20261203T105821Z).

## Verified

- `--verify --project T15`: `OK solution_concept`, `OK business_capability_map`, `OK process_flow`;
  `verify T15: ok`.
- Idempotence: second full apply `writes=0` (run 20261203T105922Z).

## Discrepancies named (not repaired)

1. **The converted SOP's publish is a human gate.** Approval
   `01a23b8d-fc64-7db4-a47d-3f33ac2bca62` (gate `procedures.publish`, target = the procedure id)
   was decided by the designated `conveyor-approver` under the 2026-11-30 directive.
2. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
