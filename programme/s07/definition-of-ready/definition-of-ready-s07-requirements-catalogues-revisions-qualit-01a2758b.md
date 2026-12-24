---
document_id: "01a2758b-1f19-77c6-ba51-23662ed8bf6b"
version: 1
title: "Definition of ready — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:35:02.543476+00:00"
---

# Definition of ready — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Independent

The slice's dependencies are S03, S04; no other unit's files are touched. The 2026-11-28 rework changes only S07's content pack, `acceptance/programme/S07.toml` and S07's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/S07.toml` and `docs/plans/slices/S07-requirements-search.md`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 13 live v4 packages that name S07 Requirements, catalogues, revisions, quality scoring, search: closed_without_closure_review, std-delivery-acceptance-criteria-s07, std-delivery-definition-of-done-s07, std-delivery-definition-of-ready-s07, std-delivery-user-stories-s07, std-pmp-change-control-s07, std-pmp-project-baseline-s07, std-pmp-project-registers-s07, std-pmp-project-wbs-s07, std-togaf-architecture-artifact-s07, std-togaf-compliance-review-s07, std-togaf-delivery-contract-s07, std-togaf-phase-g-s07-g. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/S07.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project S07`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

- blocked-by: S03 — `governed_asset`, `revision`, `catalogue_entry`, `trace_link`, the fixed catalogue kind vocabulary and `card.tsv`.
- blocked-by: S04 — the ActionSpec derive, the registry and the OpenAPI/MCP projection every one of the 32 actions ships through.
- blocked-by: S02 — `migrate` (the binary that re-applies runtime grants), `event` and `job`.
- blocks: S08 — requirement-to-`model_element` trace links and the outline drop decision; S12's requirements editor, revision diff and ranked search.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
