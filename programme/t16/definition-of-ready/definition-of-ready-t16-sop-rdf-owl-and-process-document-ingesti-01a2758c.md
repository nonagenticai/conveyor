---
document_id: "01a2758c-88f7-7024-aea7-e9c145f0a34e"
version: 1
title: "Definition of ready — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:36:52.628311+00:00"
---

# Definition of ready — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Independent

One project in tranche 4, track v2, ADM phase G, plateau capability: `01a1d039-0d38-76fb-9394-b75934d16fcd` under programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`. Its interfaces are named, not shared mutable state — the strata knowledge pack bound by `knowledge_pack_ref`, the PDDL procedure runtime a bound job executes, and the approval chain of SPEC §5.4/§5.6. The 2026-11-28 rework changes T16's four retrospective documents, its verdict rows and the record acts of the re-close; it edits no other tranche-4 member's files.

## Negotiable

The outcome is fixed by the six accepted WBS deliverables and the SPEC_V2 §12 T16 gate clauses. The import formats (SOP, RDF/OWL/Turtle, BPMN/Visio/draw.io), the batch bound of 1..=200 and the review-decider rule were settled at delivery and are recorded rather than renegotiated here; the wording of this pack and the order of the record acts settle at delivery.

## Valuable

It removes the named gap between the record and the evidence: the 2026-11-23 closure says the delivery contract is live with a compliant Phase-G review, and the live record of 2026-11-28 carries neither. It also makes the ingestion claim auditable clause by clause — a real SOP, an OWL file and a BPMN diagram each proved end to end, a human publication gate the drafting job cannot pass, re-ingest versioning that preserves the published row, a bound job that runs the PDDL steps, and a review whose decider is policy or delegation, not the drafter.

## Estimable

Measured, not asserted in prose: suite 20/20 at `crates/actions/tests/sop_ingestion.rs` on lane commit `05450e279`; 25 passed and 0 skipped at lane head `46fc49e2`; six accepted WBS deliverables; seven actions (`procedures.ingest_sop`, `procedures.ingest_process`, `procedures.ingest_rdf`, `procedures.validate`, `procedures.review_source`, `procedures.publish`, `processes.publish`). The remaining work is one contract request, one Phase-G review and the re-close. Estimation is held in the tranche-4 refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e`.

## Small

One project, one content pack, one set of record acts on the #854 tranche-4 lane. The other nine tranche-4 members, the tranche review and the programme-level cadence `01a202a1-dbb9-7e49-b64a-cf97c3fab095` remain outside this slice; the pack is one JSON file plus these authored bodies, and the record acts are the one factory run.

## Testable

Every scenario in the user-stories and acceptance-criteria documents carries a verify: the `sop_ingestion` suite, the nine gate tests named in the closure review, `python3 scripts/verify-project.py --project T16`, and the closure document `01a21a17-6427-71c1-af30-f74e08021058`. The only open item in the record — the absent live contract and Phase-G review — is a record act with a named instrument (the delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`) and a named verifier, not a prose assertion.

## Dependencies

- blocked-by the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — the authority under which the retrospective requests the delivery contract, records the Phase-G review and re-closes.
- consumed: the strata knowledge pack, bound by `knowledge_pack_ref`; the record stores a pack reference, never a runtime RDF store.
- consumed: the PDDL procedure runtime that a bound job executes.
- consumed: the tenant `approval_policy` row or a published P0-owned `category='decision'` delegation (SPEC §5.4/§5.6) as the source of the review decider.
- issues #85 and #448 — T16's delivery, live status closed.
- related: the tranche-4 retrospective lesson `01a22211-c87c-797e-868c-0830442f078b`.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
