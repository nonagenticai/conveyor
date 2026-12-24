---
document_id: "01a2758b-4d9f-7128-9993-7d74a7d5fc62"
version: 1
title: "Definition of ready — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:38:50.372122+00:00"
---

# Definition of ready — T4 Kanban coach (retrospective, 2026-11-28)

## Independent

The slice's dependencies are T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T4's content pack, `acceptance/programme/T4.toml` and T4's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/T4.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 13 live v4 packages that name T4 Kanban coach: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T4.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 9, job size 13, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 18 checks of `verify-project.py --project T4`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

T4 depends on T3 for the failed-run provenance that supplies the interruption signature, and on P0 for the board card, the process spine, the action registry and the approval primitive. It hands systemic classes to T5. Governance dependencies are the approved scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72, the tranche-4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
