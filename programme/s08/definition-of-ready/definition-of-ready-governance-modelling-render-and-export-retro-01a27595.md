---
document_id: "01a27595-3c42-73d7-8ffa-fd38091dcab3"
version: 1
title: "Definition of ready — Governance, modelling, render and export (retrospective, 2026-11-27)"
project: "S08"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:45:58.324700+00:00"
---

# Definition of ready

## Independent

The rework lands as one pack under `docs/evidence/rework/tranche-5/` and the project's own records; it needs no other unit's files. The real orderings are typed in the Dependencies table, and the pack re-opens no earlier tranche's file.

## Negotiable

The outcome is fixed: every artefact-standard package for S08 closes at one pinned snapshot and the receipt tells the truth. The pack's prose, the artefact bodies and the exact register rows are settled at delivery.

## Valuable

The lifecycle record is what makes governance, modelling, render and export auditable as a decision (`B1`), and a green receipt at one snapshot is what makes the tranche exit measurable rather than asserted (`B6`). The pack closes the project with a closure and a closure review, so the gate must be green at the factory snapshot.

## Estimable

The baseline is `main@ea03b188a`; the pack names the seven artefact bodies, five register kinds, the review and the closure, and every acceptance command is a path or a manifest check.

## Small

One issue, one branch and one PR for the tranche-5 pack set; the two CODE findings on other members are their own units and are not absorbed here.

## Testable

Every criterion carries a `@verify` id and an exact command; `rework-content-check.py` validates the pack before any write, `verify-project.py` renders the receipt, and `check-tranche-exit.py` is the tranche gate.

## Dependencies

| Relation | Edge | Why |
|---|---|---|
| blocked-by | #854 | the tranche-5 review requires the tranche-4 record |
| blocks | #755 | the tranche review reads S08's receipt |
| related | #838 | the tranche-6 delivery; its packs are the pattern |
| related | #853 | the benefit status the review cites |

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
