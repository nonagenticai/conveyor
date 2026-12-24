---
document_id: "01a2758c-231a-73d2-8f88-1ea3cb104434"
version: 1
title: "Definition of ready — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)"
project: "T10"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:36:17.883254+00:00"
---

# Definition of ready — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)

## Independent

The slice's dependencies are T1, T3, P0; no other unit's files are touched. The 2026-11-28 rework changes only T10's content pack, `acceptance/programme/T10.toml` and T10's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/T10.toml` and `docs/SPEC_V2.md#12`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 26 live v4 packages that name T10 SAFe cadence and MSP tranches: backlog_refinement_missing, pi_cadence_missing, std-delivery-acceptance-criteria-t10, std-delivery-definition-of-done-t10, std-delivery-definition-of-ready-t10, std-delivery-user-stories-t10, std-pmp-project-registers-t10, std-togaf-architecture-artifact-instance-01a20287-be6f-76c8-8024-2bf280f120e7, std-togaf-architecture-artifact-instance-01a20287-ef55-75a2-9520-b7cb2b48958a, std-togaf-architecture-artifact-instance-01a20288-20d5-713d-ac36-3f02673fdb32, std-togaf-architecture-artifact-instance-01a20288-525a-714d-98bc-69c7a43b3c86, std-togaf-architecture-artifact-instance-01a20288-849f-713b-890d-abd4806f8761, std-togaf-architecture-artifact-instance-01a20288-bb35-78b7-a45c-d75d52ff609a, std-togaf-architecture-artifact-instance-01a20288-ed42-7aec-b41d-800371d6d732. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T10.toml`; the work is the 26 packages the live audit derives. The WSJF inputs are business value 10, time criticality 13, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project T10`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

- blocked-by: T1 — the plan spine, whose wbs_node, project_baseline, project_register_item and shared_config T10 reads and never duplicates. - blocked-by: T3 — the PM job that owns charter, WBS, baseline, gate routing and closure. - blocked-by: P0 — the programme record set; the accepted P0 exception U3-EXC-T10 (01a1fbad-6dd5-75d9-83dc-c490d72c7375) records the out-of-sequence closure. - blocked-by: tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce, version 2, state authorised), authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb with decision continue. - blocks: T12's one-organisation-loop acceptance, which consumes a baselined and measured benefit; T18's programme destination; and §12's follow-up integration of the cadence with T19's meeting types.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
