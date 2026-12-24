---
document_id: "01a27fd3-ff39-747c-874b-47912450a826"
version: 1
title: "Epic — T16 SOP, RDF/OWL and process-document ingestion"
project: "T16"
unit: "T16"
category: "epic"
published_at: "2026-12-16T17:09:23.445177+00:00"
---

# Epic — T16 SOP, RDF/OWL and process-document ingestion

## Epic

T16 delivers the procedure-ingestion slice of SPEC_V2 §12: a real SOP, an RDF/OWL/Turtle
knowledge pack and a BPMN process document are each ingested end to end; the derived procedure
draft is published only behind a human decision; a re-ingest creates the next draft version
while the published row keeps its source and pack; a job bound to the procedure runs the PDDL
steps; and an unreviewed source never binds.

The outcome is observable end to end: an operator ingests a PDF SOP, an OWL file and a BPMN
diagram through `procedures.ingest_sop`, `procedures.ingest_rdf` and
`procedures.ingest_process`; a distinct human approves and publishes the derived procedure; a
corrected source re-ingested produces the next draft version while the published row retains
its source and pack; a bound job executes the PDDL steps; and an unreviewed or false-precondition
source is refused. The live project row `01a1d039-0d38-76fb-9394-b75934d16fcd` records
`measured_status: built`, phase G, tranche 4, and the executable capability check
`T16-sop-gate` passes (5 clauses, 13 bound tests).

## Features

| Feature | Acceptance | Test / evidence |
|---|---|---|
| SOP intake as a governed asset: `procedures.ingest_sop` produces capability and job drafts | a PDF SOP becomes a PDDL procedure draft and yields capability and job drafts | `crates/actions/tests/sop_ingestion.rs::a_pdf_sop_becomes_a_pddl_procedure_draft`, `sop_ingestion.rs::an_sop_yields_capability_and_job_drafts` |
| RDF/OWL/Turtle imported as a strata knowledge pack bound by `knowledge_pack_ref` | an OWL file becomes a knowledge pack bound to the procedure, with no runtime RDF store, graph store or reasoner (decision D53) | `crates/actions/tests/sop_ingestion.rs::an_owl_file_becomes_a_knowledge_pack` |
| BPMN, Visio and draw.io converted into PDDL procedure drafts | a human BPMN diagram derives the SOP and no process; a call activity is a step or is refused | `crates/actions/tests/sop_ingestion.rs::a_bpmn_diagram_becomes_a_procedure_draft`, `sop_ingestion.rs::a_human_bpmn_diagram_derives_the_sop_and_no_process`, `crates/actions/tests/procedure_bpmn.rs::a_call_activity_is_a_step_or_refused` |
| Source review and human publication gates: the drafting job cannot publish its own procedure | a human approval publishes the procedure; the drafting job cannot publish its own; a draft with no judge is refused | `crates/actions/tests/sop_ingestion.rs::a_human_approval_publishes_the_procedure`, `sop_ingestion.rs::the_drafting_job_cannot_publish_its_own_procedure`, `crates/actions/tests/procedures.rs::publish_refuses_a_draft_with_no_judge` |
| Re-ingest versioning keeps the published row's source and pack | a re-ingest creates the next draft version; the published procedure keeps its source and pack; a corrected source supersedes the derived process draft in place | `crates/actions/tests/procedure_versioning.rs::a_reingest_creates_a_new_draft_version`, `procedure_versioning.rs::the_published_procedure_keeps_its_source_and_pack`, `sop_ingestion.rs::a_corrected_source_supersedes_the_derived_process_draft_in_place` |
| A bound job runs the PDDL steps; an unreviewed source never binds | a bound job runs the PDDL steps, a false precondition stops the run, and an unreviewed source cannot bind | `crates/actions/tests/sop_ingestion.rs::a_bound_job_runs_the_pddl_steps`, `sop_ingestion.rs::an_unreviewed_source_cannot_bind`, `sop_ingestion.rs::a_false_precondition_stops_the_run` |

## Enablers

- The stable Rust action registry: `procedures.ingest_sop`, `procedures.ingest_rdf`,
  `procedures.ingest_process` and the procedure publication gate over the single PostgreSQL
  store, on unversioned `/api/actions/procedures.*` routes.
- Decision D53: RDF/OWL/Turtle is a strata knowledge-pack import bound to the procedure by
  `knowledge_pack_ref`, with no runtime RDF store, graph store or reasoner.
- The human publication gate: every derived artefact is a draft behind a human decision, and the
  drafting job cannot publish its own procedure.
- The executable acceptance instrument: `acceptance/programme/T16.toml` with
  `scripts/check-t16-sop-gate.py --self-test`, mapping every clause of the declared gate to the
  named tests above.
- The delivery contract `01a27fd3-003b-7c66-a707-6c896cc1abf8` and its Phase-G review
  `01a27fd3-7b99-7932-9724-6093c5147f59` (level consistent), recorded under the published
  standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 7 |
| Job size | 8 |
| **WSJF** | **(10 + 8 + 7) / 8 = 3.125** |

The inputs are the tranche-4 refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e` record
for T16. Ordering: the tranche-4 PI plan `01a202a1-dbb9-7e49-b64a-cf97c3fab095` delivers T9 and
T10 first, then T4, T14, T16, S05, S07 and S09; T16 follows its prerequisites T2, T13 and P0 and
precedes T12 and T17.

## Dependencies

Upstream (blocks T16, kind `needs`): T2 Decision ladder (`01a1d039-0d33-7282-b7b0-6dde32c38ab1`,
dependency `01a2772d-1c54-7f88-86ab-437afa71fc7e`), T13
(`01a1d039-0d37-730f-8f8a-2f50e5a0933d`, dependency `01a2772d-1c54-7fce-84f2-31e041588ca9`) and
P0 Programme definition (`01a1dcb8-d24b-76de-b901-56fd56e001bc`, dependency
`01a2772d-1c55-7000-9dfb-e1e42e4c007e`).

Downstream (T16 blocks): T12 One organisation loop (`01a1d039-0d36-7de8-891c-4d3dcf110cf5`,
dependency `01a2772d-1c53-7200-aa9a-324ecf7c7e32`) and T17 Tenant asset authoring
(`01a1d039-0d38-7db1-b685-d76bd4cebf47`, dependency `01a2772d-1c50-7930-8efd-b6019e503279`).

## PI objectives

The tranche-4 PI plan cadence `01a202a1-dbb9-7e49-b64a-cf97c3fab095` commits T16 to:

- **O1** (committed, business value 10): "The tranche-4 record sets are evidenced and their
  manifests green: T9 and T10 first (PI plan, PI objectives, retro lesson), then T4, T14, T16,
  S05, S07 and S09."
- **O4** (committed, business value 7): "The CODE P0 and P1 bundles execute: every closed
  package names a commit and a test, and the register's open CODE count falls."

## Demo evidence

Six accepted WBS deliverables each carry a demo credit from the tranche-4 demo cadence
`01a202a1-f4ee-7acc-8e57-50ac6f0417fd`, credited 2026-11-28T12:14Z: credits `01a22213-bed0-7b22-8e49-a9c7a4649c73`,
`01a22213-c64b-79ee-babd-adc91fdd0169`, `01a22213-cdff-7c50-b4ef-8382a5528f19`,
`01a22213-d550-7e95-97d3-a773a142ff7b`, `01a22213-dce0-70db-8f0c-46e92516e48f` and
`01a22213-e4ed-794d-8d64-79d58f6f5a28`. The demonstration is the six feature scenarios in the
table above: SOP, OWL and BPMN ingestion into drafts, the human publication gate, re-ingest
versioning that preserves the published source and pack, and the bound PDDL job refusing an
unreviewed source. The published acceptance evidence is document
`01a2757f-7b39-777a-9422-64ba0a5569a6` ("T16 — Acceptance evidence"), and the executable gate
check `T16-sop-gate` exits 0 with 5 clauses and 13 tests mapped and bound.

## Inspect & adapt

The tranche-4 retrospective produced lesson `01a22211-c87c-797e-868c-0830442f078b`: a shared
target directory can serve a stale rlib from another worktree, so touch the source trees or
build from a clean target before trusting a compile verdict; evidence: `46f79dc4` merge of main,
`8bb124ab` merge of the lane, `bf41733f` board at the clean replay and
`docs/evidence/record/journal.jsonl`.

The 2026-12-16 acceptance repair (issue #2896) reopened T16 because the Phase-G review cited the
unpublished delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the repair re-issued the delivery
contract under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, recorded
the same consistent verdict on the new live contract, bound the executable `T16-sop-gate`
capability check into the manifest, published this epic, and reconciled the seed status to
`active`. The change produced: T16's acceptance now rests on the executable gate check and the
published delegation rather than retrospective document-only claims.

## Links

- Project: T16 `01a1d039-0d38-76fb-9394-b75934d16fcd` (active), programme
  `01a1d039-0d24-7d16-ae52-4841e96ccfac`, tranche 4 `01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce`.
- Plan and acceptance: `docs/SPEC_V2.md` §12, `docs/SPEC_V2.md#12`,
  `acceptance/programme/T16.toml`, `scripts/check-t16-sop-gate.py`.
- Contracts and review: delivery contract `01a27fd3-003b-7c66-a707-6c896cc1abf8` (supersedes
  `01a23ac6-8abf-7f32-a30c-f43bbeed3f99`), Phase-G review `01a27fd3-7b99-7932-9724-6093c5147f59`,
  published delivery-contract output `01a275ac-e724-7094-b023-0caec92a433e`, Statement of
  Architecture Work output `01a2757f-6d87-777b-9082-0c881788dd67`, Statement of Intent output
  `01a275b4-5373-75a6-b0a4-e179e0a88f50`.
- Published record: acceptance evidence `01a2757f-7b39-777a-9422-64ba0a5569a6`, project brief
  `01a2757f-15cb-7116-af9b-5ddea53d573e`, project dossier `01a2759c-196d-7270-b2b8-a6190862caea`,
  closure review `01a275aa-ea6e-7400-8b57-d2c609ee08f2`.
- Issues: #85, #448, #2896.
- Evidence: `docs/evidence/rework/T16.json` and `docs/evidence/rework/T16/`.
