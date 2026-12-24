---
document_id: "01a2758c-fa42-74f9-9864-2bf3667db85b"
version: 1
title: "Definition of ready — T18 The real V2 UI (retrospective, 2026-11-28)"
project: "T18"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:37:28.054541+00:00"
---

# Definition of ready — T18 The real V2 UI (retrospective, 2026-11-28)

## Independent

The slice's dependencies are T0, T1, T2, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T18's content pack, `acceptance/programme/T18.toml` and T18's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/T18.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 11 live v4 packages that name T18 The real V2 UI: std-delivery-acceptance-criteria-t18, std-delivery-definition-of-done-t18, std-delivery-definition-of-ready-t18, std-delivery-user-stories-t18, std-pmp-change-control-t18, std-pmp-closure-review-t18, std-pmp-project-baseline-t18, std-pmp-project-registers-t18, std-togaf-architecture-artifact-t18, std-togaf-compliance-review-t18, std-togaf-phase-g-t18-g. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T18.toml`; the work is the 11 packages the live audit derives. The WSJF inputs are business value 9, time criticality 7, risk reduction 10, job size 5, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 15 checks of `verify-project.py --project T18`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

Construction is blocked-by T0, T1, T2, T3 and P0 — the model and contracts, the plan spine, the decision ladder, the PM job and the programme definition. Acceptance is blocked-by T4, T5, T7, T9, T10, T11, T13, T16 and T17, because each destination's live scenarios wait on its owning slice, and by T12, whose organisation loop is driven from the UI as the final spec. Issue #526 is related: its generated record is rebased and regenerated, never hand-merged. While a slice is absent the destination renders not yet live and names the owner rather than inventing a fetch.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
