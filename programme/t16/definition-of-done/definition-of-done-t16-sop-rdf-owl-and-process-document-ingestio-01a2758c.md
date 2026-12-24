---
document_id: "01a2758c-90c8-7337-b49f-eca23597c93a"
version: 1
title: "Definition of done — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:36:55.162299+00:00"
---

# Definition of done — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Acceptance criteria

The eight criteria in the acceptance-criteria document (AC1–AC8), each with its named verify: the real SOP as a `governed_asset` of kind `sop_source` with its draft judge and draft process; the OWL file as a strata knowledge pack bound by `knowledge_pack_ref` and no runtime RDF store; BPMN, Visio and draw.io converted into PDDL procedure drafts; the human publication gate that the drafting job cannot pass; re-ingest versioning with the published row keeping its source and pack; the bound job running the PDDL steps with an unreviewed source never binding; the review decider resolved from `approval_policy` or a published P0-owned `category='decision'` delegation onto `meta.review`; and the batch of 1..=200 sources landing unpublished drafts with `published: 0`.

## Evidence at completion

The closure review `01a21a17-6427-71c1-af30-f74e08021058` (2026-11-23) at lane head `46fc49e2`, with its nine named gate tests and "25 tests, 25 passed, 0 skipped"; `crates/actions/tests/sop_ingestion.rs`, suite 20/20 at lane commit `05450e279` (2026-11-28), which resolves findings v1-p56-1 and v1-p56-2; T16's six accepted WBS deliverables; and the rework's contract request and Phase-G review recorded under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

LIVE-TRUTH CORRECTION — the 2026-11-23 closure says the delivery contract is live with its Board decision and a compliant Phase-G review; the live record of 2026-11-28 carries no live delivery contract and no Phase-G review for T16. The completion evidence for this rework is therefore the contract request, the recorded Phase-G review and the re-close, not the closure's sentence; the project is re-closed so that the record and the evidence agree.

## Repo gate

The #854 tranche-4 lane's preflight is the compile and lint verdict, and the tranche PR's `ci` is the final gate when the whole tranche is green. Locally, `git diff --check` is clean, the content checker exits 0 against these four documents at the pinned snapshot, and `python3 scripts/verify-project.py --project T16` reports the project's record checks. No test is skipped and no scenario is waived.

## Merge and closure

One PR on the #854 tranche-4 lane carries T16's documents and record acts alongside the other nine members and is what closes #854. T16's own closure is the 2026-11-23 live closure review, kept rather than superseded; the 2026-11-28 retrospective rework re-closes the project under the delegation with the contract and Phase-G review in the record, and the tranche-4 retrospective lesson `01a22211-c87c-797e-868c-0830442f078b` carries what this unit taught.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #85 — T16 — SOP, RDF/OWL and process-document ingestion
  - #448 — T16 — the Procedures destination live over the intake and its gates
  - #1101 — skills: ArchiMate, UML and BPMN modelling artefacts
  - #1103 — architecture: seed the Phase B UML use-case and BPMN process-flow types
- This document's published page: `docs/design/docs/output-01a22400-3f07-778e-a965-8a71403bb70b.html`.
