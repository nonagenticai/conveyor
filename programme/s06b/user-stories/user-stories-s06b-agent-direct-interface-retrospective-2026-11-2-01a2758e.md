---
document_id: "01a2758e-ed8c-742c-ae88-ddbbd0beb4ab"
version: 1
title: "User Stories — S06b Agent Direct Interface (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:36:23.938047+00:00"
---

# User stories — S06b Agent Direct Interface (retrospective, Phase G)
## Personas

The programme owner who needs the tranche's record to be true before the review; the delivery team that maintains the member; and the reviewer who reads the receipt rather than the prose.

## Stories

- As the programme owner, I want The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions, so that the member's contribution is a recorded, receipted fact.
- As the delivery team, I want the member's architecture, delivery and acceptance records to agree with the live record, so that a later change starts from a true baseline.
- As the reviewer, I want every claim in this set backed by a manifest check and a receipt row, so that `continue` is decided on evidence.

## Scenarios

The scenarios are the manifest's checks: the project row, the charter and baseline, the contract and its Phase-G review, the closure gate, the PI set, the WSJF, the demo credit, the lesson, the product findings, the artefact standard and the rework resolution.

## Verify

`python3 scripts/rework-content-check.py --project S06b --content docs/evidence/rework/tranche-6/rework-content-S06b.json --snapshot /tmp/conv-deliver/tr6-pre2/data`, then the factory and `python3 scripts/verify-project.py --project S06b --snapshot /tmp/conv-deliver/tr6-post/data`; the receipt's rows are the result.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22894-88f2-75ca-bc5b-29612532b6a6.html`.

## Notes

- Scope: the stories of S06b — Agent direct interface — the conveyor's own MCP surface; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
