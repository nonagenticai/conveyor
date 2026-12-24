---
document_id: "01a2758b-e3c9-71cf-879b-df4135c16653"
version: 1
title: "Definition of ready — T9 TOGAF ADM capability (retrospective, 2026-11-28)"
project: "T9"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:39:29.662023+00:00"
---

# Definition of ready — T9 TOGAF ADM capability (retrospective, 2026-11-28)

## Independent

The slice's dependencies are T1, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T9's content pack, `acceptance/programme/T9.toml` and T9's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/T9.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 47 live v4 packages that name T9 TOGAF ADM capability: mandatory_artefacts, std-delivery-acceptance-criteria-t9, std-delivery-definition-of-done-t9, std-delivery-definition-of-ready-t9, std-delivery-user-stories-t9, std-pmp-project-registers-t9, std-togaf-architecture-artifact-instance-01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, std-togaf-architecture-artifact-instance-01a2027e-e784-7a23-9098-ca96a7610047, std-togaf-architecture-artifact-instance-01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, std-togaf-architecture-artifact-instance-01a2027f-4e4b-72dc-88de-d3ae876995c3, std-togaf-architecture-artifact-instance-01a2027f-835a-7682-922b-a5ed89a1c39e, std-togaf-architecture-artifact-instance-01a2027f-b71a-753f-adec-3d7c8185de80, std-togaf-architecture-artifact-instance-01a2027f-e9b2-7af9-9758-acc4947a9122. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T9.toml`; the work is the 47 packages the live audit derives. The WSJF inputs are business value 10, time criticality 13, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T9`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

- blocked-by: T1, T3 and P0, the three keys named in `meta.depends_on`. - sequencing: SPEC_V2 §12 states that T9 and T10 follow T1 and T3 and may run in parallel once T1 and T3 exist. - acceptance-blocked-by: the tranche-4 exit criteria, which require every project in tranche 4 — S05, S07, S09, T10, T14, T16, T4 and T9 — to meet its acceptance with published evidence before the review records continue, pause or stop. - blocks: the delivery projects that need a live contract and a compliance review before design and delivery, because T9 is where that obligation is defined.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
