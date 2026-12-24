---
document_id: "01a2758b-97d4-7628-89de-0ddd6691cdfc"
version: 1
title: "Definition of ready — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)"
project: "S09"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:35:39.364918+00:00"
---

# Definition of ready — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Independent

The slice's dependencies are S03, S04; no other unit's files are touched. The 2026-11-28 rework changes only S09's content pack, `acceptance/programme/S09.toml` and S09's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/S09.toml` and `docs/plans/slices/S09-documents-integrations.md`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 13 live v4 packages that name S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display: closed_without_closure_review, std-delivery-acceptance-criteria-s09, std-delivery-definition-of-done-s09, std-delivery-definition-of-ready-s09, std-delivery-user-stories-s09, std-pmp-change-control-s09, std-pmp-project-baseline-s09, std-pmp-project-registers-s09, std-pmp-project-wbs-s09, std-togaf-architecture-artifact-s09, std-togaf-compliance-review-s09, std-togaf-delivery-contract-s09, std-togaf-phase-g-s09-g. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/S09.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 5, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 17 checks of `verify-project.py --project S09`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

- blocked-by: S03 — tenant, trace_link, revision and the tenancy convention for the four new tables.
- blocked-by: S04 — the ActionSpec derive, action_registry, POST /api/actions/{name}/invocations and the OpenAPI and MCP projection.
- blocked-by: S02 — event, job, audit_event and the outbox that carries the nine S09 event types.
- blocked-by: the operators' MinIO endpoint and bucket policy for the deployed leg, and a live strata_ingest target for documents.ingest.
- blocks: S12's declared admin surface (actions, jobs, audit, licences, workers and billing reads) and S15's separation of retrieval.query from knowledge.query.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
