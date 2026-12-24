---
document_id: "01a27590-a3a2-7747-a9bf-0ecbbe27ce7d"
version: 1
title: "User stories — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)"
project: "S16"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:37:45.088890+00:00"
---

# User stories — S16 Inference Ledger and Prompt Audit (retrospective, Phase G)

## Personas

An operator who must answer what a model call cost and whether it was cached, and an auditor who must prove which prompt produced a call and what the audit found. Both read the conveyor's own database, not a provider dashboard.

## Stories

- As an operator, I want every model call to be one durable, tenant-scoped row with token counts and both prompt-cache classes, so that cost is a query rather than a guess.
- As an auditor, I want the row to carry the prompt's identity, so that a cost line can be tied to the prompt version that produced it.
- As a release owner, I want a high prompt-audit finding to block the publish, so that an audited defect cannot ship behind a green build.

## Scenarios

S1 every call writes exactly one row through the engine's single seam; S2 both cache classes are recorded; S3 a high audit finding blocks the publish; S4 the report groups by prompt sha. The gate is the ledger and the blocking audit, not a dashboard.

## Verify

`python3 scripts/rework-content-check.py --project S16 --content docs/evidence/rework/tranche-7/rework-content-S16.json --snapshot /tmp/snap-7/data --wsjf 9,7,9,8 --closes true`, then the factory run and the receipt assertion; the product check reads the ledger and audit groups from the pinned snapshot.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #10 — S16 — ledger coverage, compiled prompt identity, audit sources and retention
- This document's published page: `docs/design/docs/output-01a22917-ec61-7707-bd70-da27419310e8.html`.

## Notes

- Scope: the stories of S16 — Inference ledger and prompt audit; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
