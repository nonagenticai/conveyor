---
document_id: "01a2758f-5636-7350-b93f-0e59f425e706"
version: 1
title: "User Stories — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:36:46.267381+00:00"
---

# User stories — S11 Processes, Steps and SOPs (retrospective, Phase G)
## Personas

The programme owner who needs the tranche's record to be true before the review; the delivery team that maintains the member; and the reviewer who reads the receipt rather than the prose.

## Stories

- As the programme owner, I want Executable documentation — a published process of steps, a versioned SOP per step, and an immutable run trace, so that the member's contribution is a recorded, receipted fact.
- As the delivery team, I want the member's architecture, delivery and acceptance records to agree with the live record, so that a later change starts from a true baseline.
- As the reviewer, I want every claim in this set backed by a manifest check and a receipt row, so that `continue` is decided on evidence.

## Scenarios

The scenarios are the manifest's checks: the project row, the charter and baseline, the contract and its Phase-G review, the closure gate, the PI set, the WSJF, the demo credit, the lesson, the product findings, the artefact standard and the rework resolution.

## Verify

`python3 scripts/rework-content-check.py --project S11 --content docs/evidence/rework/tranche-6/rework-content-S11.json --snapshot /tmp/conv-deliver/tr6-pre2/data`, then the factory and `python3 scripts/verify-project.py --project S11 --snapshot /tmp/conv-deliver/tr6-post/data`; the receipt's rows are the result.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #5 — S11 — step 10: MCP projection and the served-spec lock
- This document's published page: `docs/design/docs/output-01a22899-e09c-77c1-99c2-e4d0b3603329.html`.

## Notes

- Scope: the stories of S11 — Processes, steps and SOPs — executable documentation; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
