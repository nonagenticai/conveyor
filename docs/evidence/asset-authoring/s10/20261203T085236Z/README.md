# S10 — Copilot / AG-UI's two diagrams, live (after a rollout-killed first pass)

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P13 (register row 28)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## What was created

| Key | Artefact | Document | Source |
|---|---|---|---|
| `solution_concept` | `01a23b11-446b-737f-aa28-b858086e04cf` (approved) | `01a23b11-2260-778f-9601-5cf6818e8565` (published) | `models/a_psa.archimate.json` / `view-solution-concept` |
| `business_capability_map` | `01a23b1c-f51f-7cbb-965d-1a0bc55f443f` (approved) | `01a23b1c-b66f-75de-a6d3-59a808b966ca` (published) | `models/b_hld.archimate.json` / `view-capability-map` |

Both rows supersede the approved prose rows they replace. The capability map carries a
`derivation` link to the solution concept (`01a23b1d-1698-76fd-a08c-8ebc713dea86`).

Models: `s10-archimate-a-psa-v1` `01a23b06-5446-7f8a-b893-5c6da2f06150` (graph
`6bddccafc34a3c4e7814788f4306b894d0beea11a3f22db6abc6c444f78abaee`, render
`a96981ef7e52ae035114100950ab4b8aed85e5a1047e6eb7dade9b24915e4e8b`); `s10-archimate-b-hld-v1`
`01a23b11-8e61-7107-924a-d47663c9170d` (graph
`dd531aea9f70b26cc437aba8b0be32d4bfa52c06f001feabdbe37688b5527a88`, render
`e49cdb729ef7b4cd20051ce8aa0f370bf4b4b61808cb401b95ce9a7e33126262`).

## Acts and verification

The successful run (20261203T085236Z) wrote the remaining 27 acts: model B's view rebuild,
validate/publish, `documents.create` + **`documents.publish`** (the render is a public output), the
artefact supersede/update/link/approve for the capability map. `--verify --project S10`: OK ×2,
`verify S10: ok`. Second apply `writes=0` (run 20261203T085545Z).

## Discrepancies named (not repaired silently)

1. **Two conveyor deployment rollouts killed the apply.** At 08:28:49Z and 08:43:35Z (main's merge
   queue rolling the conveyor image) the `kubectl exec` recorder was killed — transport exit 137,
   `FAILED: models.create` / `view_objects.create`. The record held no partial model at the first
   kill; the second left model B's `view-capability-map` **partially placed** (4 of 7 objects).
2. **The partial view needed the destructive view gate.** The harness refuses to rebuild a placed
   view silently. Approval `01a23b1a-7a40-7ea6-81c5-bc14b21982d9` (gate `model_views.delete`,
   target `model_view/01a23b12-f66e-79e0-9f5f-c81b8a07abda`, evidence waiver naming this run's
   record) was decided by the designated `conveyor-approver`; the gated delete removed the partial
   view; the re-apply rebuilt it from the checked source. The earlier failed-attempt run dirs are
   kept as they are.
3. **The renders are public outputs now.** Since #1352 (merged 07:53Z) the harness publishes the
   stored document after the model loop; S10's two documents are published (S00–S09 predate the
   merge and heal on their next apply).
4. **The pack lags the live record.** The register's `backed` column follows the committed pack;
   `--verify` is the truth until the pack lane refreshes.
