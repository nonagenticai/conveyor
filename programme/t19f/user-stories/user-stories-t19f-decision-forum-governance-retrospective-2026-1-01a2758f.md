---
document_id: "01a2758f-81c9-73f4-bcd5-1d4d61c7a66c"
version: 1
title: "User Stories — T19F Decision-Forum Governance (retrospective, 2026-11-29)"
project: "T19F"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:36:57.148589+00:00"
---

# User stories — T19F Decision-Forum Governance (retrospective, Phase G)
## Personas

The programme owner who needs the tranche's record to be true before the review; the delivery team that maintains the member; and the reviewer who reads the receipt rather than the prose.

## Stories

- As the programme owner, I want Decision-forum governance — versioned policy, bound board sittings and cadence materialisation, so that the member's contribution is a recorded, receipted fact.
- As the delivery team, I want the member's architecture, delivery and acceptance records to agree with the live record, so that a later change starts from a true baseline.
- As the reviewer, I want every claim in this set backed by a manifest check and a receipt row, so that `continue` is decided on evidence.

## Scenarios

The scenarios are the manifest's checks: the project row, the charter and baseline, the contract and its Phase-G review, the closure gate, the PI set, the WSJF, the demo credit, the lesson, the product findings, the artefact standard and the rework resolution.

## Verify

`python3 scripts/rework-content-check.py --project T19F --content docs/evidence/rework/tranche-6/rework-content-T19F.json --snapshot /tmp/conv-deliver/tr6-pre2/data`, then the factory and `python3 scripts/verify-project.py --project T19F --snapshot /tmp/conv-deliver/tr6-post/data`; the receipt's rows are the result.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #682 — plan: T19F — the meeting-policy authoring route and the T9/T10 binding (plan + MSP/TOGAF/SAFe artefacts)
  - #683 — add: T19F — forum-policy authoring, the board sitting and cadence materialisation
  - #684 — proof: T19F — the live gate, the published programme record and the closure review
  - #722 — proof: T19F close-out — the human authoring review, the 12/12 live gate and the refreshed record
- This document's published page: `docs/design/docs/output-01a2289c-800c-7513-ab4e-bfc7e1a6402d.html`.

## Notes

- Scope: the stories of T19F — Decision-forum governance (follow-on); the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
