---
document_id: "01a27594-ffde-76c7-be04-199e4d8cb98b"
version: 1
title: "Definition of ready — S06 Control Plane (retrospective, 2026-11-27)"
project: "S06"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:45:26.744463+00:00"
---

# Definition of ready

## Independent

The rework lands as one pack under `docs/evidence/rework/tranche-5/` and the project's own records; it needs no other unit's files. The real orderings are typed in the Dependencies table.

## Negotiable

The outcome is fixed: every artefact-standard package for S06 closes and the project stays active until its gate runs. The pack's prose and the exact artefact bodies are settled at delivery.

## Valuable

The lifecycle record is what makes the control plane's decisions auditable (`B1`), and a green receipt at one pinned snapshot is what makes the tranche exit measurable (`B6`).

## Estimable

The baseline is `main@ea03b188a`; the pack names the seven artefact bodies, the registers, the review and the closure, and every acceptance command is a path or a test binary.

## Small

One issue, one branch and one PR: the tranche-5 pack set for S06 and the tranche's single review. The pack adds the lifecycle set this project was missing; it does not re-deliver the slice's code, and the two CODE findings on other members are their own units.

## Testable

Every criterion carries a `@verify` id and an exact command; `rework-content-check.py` validates the pack before any write and `verify-project.py` renders the receipt.

## Dependencies

| Relation | Edge | Why |
|---|---|---|
| blocked-by | #854 | the tranche-5 review requires the tranche-4 record |
| blocks | #755 | the tranche review reads S06's receipt and closure gate |
| related | #838 | the tranche-6 delivery; its packs are the pattern |
| related | #853 | the benefit status the review cites |

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
