---
document_id: "01a2758b-4d9f-707d-a47f-493112b740e2"
version: 1
title: "Definition of ready — T19 Decision forums (meetings) (retrospective, 2026-11-28)"
project: "T19"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:38:49.880682+00:00"
---

# Definition of ready — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Independent

The slice's dependencies are T1, T2, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T19's content pack, `acceptance/programme/T19.toml` and T19's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/T19.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 15 live v4 packages that name T19 Decision forums (meetings): std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T19.toml`; the work is the 15 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 13, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T19`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

T19 depends on T1, T2 and T3 for the typed primitives the meeting references — the approval and its decision rows, the card, the governed asset and the dependency edge — and on P0 for the acceptance and ledger discipline. Its tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The T9 governance_body and T10 programme_cadence bindings are follow-up integration units, not dependencies of this slice.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
