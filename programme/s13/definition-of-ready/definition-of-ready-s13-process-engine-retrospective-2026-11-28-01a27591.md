---
document_id: "01a27591-bf0f-7582-b945-166ea667fafb"
version: 1
title: "Definition of Ready — S13 Process Engine (retrospective, 2026-11-28)"
project: "S13"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:38:36.167814+00:00"
---

# Definition of Ready — S13 Process Engine (retrospective, 2026-11-28)

## Independent

S13's dependencies are typed on the project row as needs-edges to S03, S04, S11 and S15, and its gate is self-contained: the §7 command block runs the process, judge, run-tree, bus, catalogue and disposition checks without waiting on another member's closure. The retained workflow engine is inside this repository, so the tool-sequence limb needs no external service.

## Negotiable

The 280 processes are a default catalogue, not a fixed system set: D29 lets a tenant instantiate, override or design its own process, and the plan's open questions leave the map's live-status source and the tenant map node shape open with defaults rather than locking them. The rework's own scope is negotiable in the same way: the pack supplies the lifecycle record and does not rewrite the delivery decisions.

## Valuable

R4's value is that the conveyor executes processes rather than n8n graphs, so a card's work has a stated definition of ready and done, a judged output and a bounded failure path. The 348-flow ledger makes the migration auditable node by node, and the run tree lets the coach work under the same card's live root instead of being refused the root slot.

## Estimable

The work is estimated from three schema migrations, one executor seam, three inspection kinds, one bus crate and a generated catalogue of 70 type files, 280 processes and 350 SOPs. The manifest's 17 checks and the §7 command list give the size bounds without a separate estimate, and the one unshipped item is a named catalogue, not an open-ended research task.

## Small

The delivery divides into three sessions' build order plus one outstanding item: schema and validation; executor, judge and run tree; the computed set and bus; the catalogue; the session-2 executor defects; the session-3 contracts and install path; and the unshipped workflow catalogue as item 13. No part requires a second execution model or a new service.

## Testable

Every requirement in the Requirements Catalog names its test target, and the gate is executable: `process_step`, `judge`, `process_tree`, `bus_delivery`, `process_catalogue`, `n8n_migration` and the manifest and ledger counts. The bus test's CI-only nature and the judge's stub laya are stated up front so a green command is not mistaken for a live proof, and the dispositions count is a file check rather than a reading of prose.

## Dependencies

Typed needs-edges: S03 and S04 supply the run, procedure and executor surface; S11 the process and step tables; S15 the capability_agent readiness seam. S12 owns screens 7 and 22; S19's eval_runs carries the eval inspection; and `v1-s13-1` is the one build item that must be either shipped as a minimal catalogue or withdrawn from the built claim.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
