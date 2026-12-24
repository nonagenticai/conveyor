---
document_id: "01a2758c-8a0a-7383-a883-bc222c274559"
version: 1
title: "User stories — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)"
project: "T16"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:36:53.369579+00:00"
---

# User stories — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-28)

## Personas

The process owner who holds the SOP and signs the procedure; the procedure author whose drafting job writes the draft; the reviewer who decides under the tenant `approval_policy` row or a published P0-owned `category='decision'` delegation; the job author who binds a published procedure to a run; and the programme operator who must show that a real SOP, an OWL file and a BPMN diagram each travelled the whole path. The live closure review `01a21a17-6427-71c1-af30-f74e08021058` (2026-11-23) is written for the same readers.

## Stories

- As a process owner, I want `procedures.ingest_sop` to store my source as a `governed_asset` of kind `sop_source` and produce a draft SOP judge and a draft executable process, so that the original document remains the auditable source of record.
- As a knowledge engineer, I want an OWL file imported as a strata knowledge pack bound by `knowledge_pack_ref`, so that the ontology informs procedures without a runtime RDF store standing beside them.
- As a process author, I want BPMN, Visio and draw.io diagrams converted into PDDL procedure drafts, so that the diagram I already maintain becomes executable steps instead of a second document to keep in step.
- As a reviewer, I want `procedures.review_source` to resolve its decider from the tenant `approval_policy` row or a published P0-owned `category='decision'` delegation and to record the decision on the source's `meta.review`, so that the review is attributable and not the drafting session's own word.
- As the drafting job, I want `procedures.publish` to refuse me my own procedure, so that a human gate stands between draft and publication.
- As a batch operator, I want `procedures.ingest_batch` to accept 1..=200 sources with each on its own savepoint and land unpublished drafts with per-item results, so that one bad file neither sinks the batch nor publishes anything.
- As a job author, I want a job bound to a published procedure to run the PDDL steps, so that an unreviewed source never binds to a run.
- As the programme operator, I want a re-ingest to create the next draft version while the published row keeps its source and pack, so that revision never rewrites what was published.

## Scenarios

S1 a real SOP ingests end to end (`a_pdf_sop_becomes_a_pddl_procedure_draft`); S2 an OWL file ingests as a knowledge pack (`an_owl_file_becomes_a_knowledge_pack`); S3 a BPMN diagram becomes a procedure draft (`a_bpmn_diagram_becomes_a_procedure_draft`); S4 the draft publishes behind a human approval (`a_human_approval_publishes_the_procedure`) and the drafting job cannot publish its own (`the_drafting_job_cannot_publish_its_own_procedure`); S5 a re-ingest creates a new draft version (`a_reingest_creates_a_new_draft_version`) and the published row keeps its source and pack (`the_published_procedure_keeps_its_source_and_pack`); S6 a bound job runs the PDDL steps (`a_bound_job_runs_the_pddl_steps`) and an unreviewed source cannot bind (`an_unreviewed_source_cannot_bind`); S7 the reviewer resolves from the policy or the delegation and the decision lands on `meta.review`; S8 a batch of 1..=200 sources lands unpublished drafts with `published: 0`. The gate is the SPEC_V2 §12 T16 row.

## Verify

`cargo test -p conveyor-actions --test sop_ingestion` — `crates/actions/tests/sop_ingestion.rs`, suite 20/20 at lane commit `05450e279` (2026-11-28), covering S7 and S8 and the review-decider rules of SPEC §5.4/§5.6; the nine gate tests named in S1–S6, 25 passed and 0 skipped at lane head `46fc49e2`, per the closure review `01a21a17-6427-71c1-af30-f74e08021058`; and the action surface itself — `procedures.ingest_sop`, `procedures.ingest_process`, `procedures.ingest_rdf`, `procedures.validate`, `procedures.review_source`, `procedures.publish`, `processes.publish`. Delivery issues #85 and #448.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #85 — T16 — SOP, RDF/OWL and process-document ingestion
  - #448 — T16 — the Procedures destination live over the intake and its gates
  - #1101 — skills: ArchiMate, UML and BPMN modelling artefacts
  - #1103 — architecture: seed the Phase B UML use-case and BPMN process-flow types
- This document's published page: `docs/design/docs/output-01a22400-11ad-75f4-84ca-2fdf6ea261cf.html`.

## Notes

- Scope: the stories of T16 — SOP, RDF/OWL and process-document ingestion; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
