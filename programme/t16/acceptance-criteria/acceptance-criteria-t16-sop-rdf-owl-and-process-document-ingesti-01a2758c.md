---
document_id: "01a2758c-88ac-7616-aea2-1a8eb2804120"
version: 1
title: "Acceptance criteria — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:36:52.337209+00:00"
---

# Acceptance criteria — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Scenarios

AC1 Given a real SOP, when `procedures.ingest_sop` runs, then a draft SOP judge and a draft executable process exist and the source is stored as a `governed_asset` of kind `sop_source`. AC2 Given an OWL file, when it is ingested, then it becomes a strata knowledge pack bound by `knowledge_pack_ref`, and no runtime RDF store is created. AC3 Given a BPMN, Visio or draw.io document, when imported, then it becomes a PDDL procedure draft. AC4 Given a draft, when publication is attempted, then the drafting job's own attempt is refused and a human approval publishes it. AC5 Given a published procedure, when its source is re-ingested, then a new draft version exists and the published row still carries its original source and pack. AC6 Given a published procedure, when a job binds and runs, then the PDDL steps execute; given an unreviewed source, the bind is refused. AC7 Given a source review, when it resolves, then the decider comes from the tenant `approval_policy` row or a published P0-owned `category='decision'` delegation, and is recorded on the source's `meta.review`. AC8 Given a batch of 1..=200 sources, when `procedures.ingest_batch` runs, then each item is on its own savepoint, results are per item, drafts are unpublished and the response carries `published: 0`.

## Verify commands

- `cargo test -p conveyor-actions --test sop_ingestion` — the 20-test file at `crates/actions/tests/sop_ingestion.rs`.
- The gate tests named in the closure review: `a_pdf_sop_becomes_a_pddl_procedure_draft`, `an_owl_file_becomes_a_knowledge_pack`, `a_bpmn_diagram_becomes_a_procedure_draft`, `a_human_approval_publishes_the_procedure`, `the_drafting_job_cannot_publish_its_own_procedure`, `a_reingest_creates_a_new_draft_version`, `the_published_procedure_keeps_its_source_and_pack`, `a_bound_job_runs_the_pddl_steps`, `an_unreviewed_source_cannot_bind`.
- `python3 scripts/verify-project.py --project T16` for the project's record checks.
- `documents.get 01a21a17-6427-71c1-af30-f74e08021058` — the published closure review.

## Results

AC1–AC6 PASS — the closure review of 2026-11-23 maps each clause to its named test at lane head `46fc49e2`, with "25 tests, 25 passed, 0 skipped": a real SOP, an OWL file and a BPMN diagram each ingest end to end; the draft is published behind a human gate while the drafting job cannot publish its own; a re-ingest creates the next draft version while the published row keeps its source and pack; a bound job runs the PDDL steps and an unreviewed source never binds. AC7–AC8 PASS — lane commit `05450e279` (2026-11-28): `procedures.review_source` resolves its decider from the tenant `approval_policy` row or a published P0-owned `category='decision'` delegation per SPEC §5.4/§5.6 and records it on `meta.review`; `procedures.ingest_batch` accepts 1..=200 sources, each on its own savepoint, and lands unpublished drafts with per-item results and `published: 0`; suite 20/20. Findings v1-p56-1 and v1-p56-2 are resolved by that work.

LIVE-TRUTH CORRECTION — the 2026-11-23 closure says the delivery contract is live with its Board decision and a compliant Phase-G review. The live record of 2026-11-28 carries no live delivery contract and no Phase-G review for T16. The 2026-11-28 retrospective rework requests the contract and records the Phase-G review under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, then re-closes the project so that the record and the evidence agree.

## Status

Closed; re-closed by the 2026-11-28 retrospective. T16 (`01a1d039-0d38-76fb-9394-b75934d16fcd`, programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`, tranche 4, ADM phase G, plateau capability, track v2) is closed against the SPEC_V2 §12 gate in repository `nonagenticai/conveyor`; issues #85 and #448 are its delivery. The rework keeps the 2026-11-23 verdict, adds the AC7/AC8 code results, and closes the one record gap: the contract request, the Phase-G review under `01a1ff1f` and the re-close are this rework's acts.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #85 — T16 — SOP, RDF/OWL and process-document ingestion
  - #448 — T16 — the Procedures destination live over the intake and its gates
  - #1101 — skills: ArchiMate, UML and BPMN modelling artefacts
  - #1103 — architecture: seed the Phase B UML use-case and BPMN process-flow types
- This document's published page: `docs/design/docs/output-01a22400-20ef-714f-aff5-b2c0051b9399.html`.
