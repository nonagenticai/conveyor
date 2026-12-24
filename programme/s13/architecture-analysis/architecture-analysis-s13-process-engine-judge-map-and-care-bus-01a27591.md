---
document_id: "01a27591-c53b-7220-ac2e-e69cdbd97ab8"
version: 1
title: "Architecture Analysis — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-29)"
project: "S13"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:38:39.218128+00:00"
---

# Architecture Analysis — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-29)
## Current state

In scope are the three migrations, the process and SOP publish validation, the step executor with agent, computed, gate and call kinds, the judge with its reject and outage ladder, the run tree's root-only live index and depth bound, `crates/bus` with the relay and dead-letter stream, the computed set that absorbs `conveyor.start`, `wip.pull` and `err.card`, the 280-process default catalogue, and the 348-row dispositions ledger. Out of scope are data migration D7, the map and stage editor beyond…

## Options considered

1. Record the delivered architecture as it stands and close the artefact gap through the standard's authored set (chosen; the retrospective's purpose).
2. Rebuild the member to a fresh design (refused: the product is delivered and its tests are the evidence).
3. Defer the artefact set to a later tranche (refused: the standard binds the close).

## Risks

- S13-R1 — The reusable workflow catalogue is unshipped, so the call step's workflow limb has no catalogue path
- S13-R2 — The bus delivery proof is CI-only in this environment, so a local green cannot carry it
- S13-R3 — The laya request shape is unpinned until the first live call

## Dependency map

- S13-D1 — S13 depends on S03, S04, S11 and S15
- S13-D2 — S12 owns screens 7 and 22
- S13-D3 — S19's eval_runs carries the eval inspection
- S13-D4 — The reusable workflow catalogue is the one build item with no dependency to wait on
