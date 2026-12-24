---
document_id: "01a2757f-15cb-7116-af9b-5ddea53d573e"
version: 1
title: "T16 — Project Brief"
project: "T16"
unit: "T16"
category: "project-brief"
published_at: "2026-12-14T17:05:37.728762+00:00"
---

# Project brief — T16 SOP, RDF/OWL and process-document ingestion (retrospective, 2026-11-24)

## Outcome

T16 is the procedure-ingestion slice of SPEC_V2 §12: a real SOP becomes a PDDL procedure draft with capability and job drafts; an RDF/OWL/Turtle file becomes a knowledge pack bound to the procedure by knowledge_pack_ref; BPMN, Visio and draw.io exports become PDDL procedure drafts; the draft is published only behind a human decision; a re-ingest versions the draft while the published row keeps its source and pack; a bound job runs the PDDL steps and an unreviewed source never binds. The project row records meta.measured_status: built, and this brief completes the record rather than re-running the gate.

## Boundary

Out of scope: any runtime RDF store, graph store or reasoner — decision D53 (owner 2026-11-19) removed the PKO store and made RDF/OWL/Turtle a strata knowledge-pack import; T17's generalisation to every tenant asset; T19's meetings record set; the /procedures destination's live-over-intake work recorded by issue #448; and any new ingestion capability. No second draft path, no drafting-job publication and no unreviewed binding may exist.

## Reuse sources

- docs/SPEC_V2.md §12 — the T16 row and the Procedures destination row (capability → procedure → step, SOP intake, RDF/OWL and BPMN/Visio/draw.io intake, the PDDL step workspace, knowledge-pack pairing, the process map and publish).
- Decision D53 — the action space and procedural knowledge are two faces of one procedure, never a separate relational ontology, with every derived artefact a draft behind a review gate.
- The seven approved Phase A–D artefacts (01a22212-bfc8-7e03-9369-a979b5db3947, 01a22212-dc6e-7ddc-a3da-56bddcbdbcd1, 01a22212-f6ff-7b22-b2da-39fce0615573, 01a22213-11cf-7d68-bd9f-5f63486541e8, 01a22213-2d11-7a71-abe8-aa099196cb1c, 01a22213-4746-783f-8ad7-a4e2f6fc0bd1, 01a22213-6220-7dd4-971c-18664a9bbe89), the T16 acceptance manifest and the published retrospective documents listed in the evidence output.

## Inception units

The units are the two closed issues — #85 'T16 — SOP, RDF/OWL and process-document ingestion' and #448 'T16 — the Procedures destination live over the intake and its gates' — carried into the requirements catalogue R1–R6: SOP intake, RDF/OWL intake, process-document intake, the publication gate, versioning and bound execution, each with a must-priority acceptance line in the approved artefacts.

## Dependencies

T16 depends on T2, T13 and P0; SPEC_V2 places T16 after T2 and T13, with T17 after T16 and T3, and T16 follows the tool spine as the first authoring feature built on it. The slice sits in tranche 4 (01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce) of programme 01a1d039-0d24-7d16-ae52-4841e96ccfac; the tranche-4 PI cadence 01a202a1-dbb9-7e49-b64a-cf97c3fab095 lists T16 in its scope and capacity, and the refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records its WSJF inputs.

## Acceptance

The gate is carried by acceptance/programme/T16.toml: a real SOP, an OWL file and a BPMN diagram each ingested end to end; the procedure draft published behind a human gate; a re-ingest creating the next draft version while the published row keeps its source and pack; a job bound to the procedure running the PDDL steps; an unreviewed source never binding. The P0 checks cover project state, baseline, charter, closure outputs, contract, review, closure gate, waivers, PI cadence/plan/objectives, WSJF, demo credits, product findings and rework; lessons and artefact standard are P1. This retrospective validates the record, not a fresh live run.

## Capabilities

Five capabilities, each recorded live in the Phase B map 01a22213-2d11-7a71-abe8-aa099196cb1c: procedure governance (ingest and publish behind a gate), knowledge management (knowledge packs bound by reference), process execution (a bound job runs the PDDL steps), version management (re-ingest versions the draft) and assurance (an unreviewed source cannot bind). Together they cover the intake-to-execution path without a second store or a side channel.

## Plan

Reopen decision → charter and scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d → the seven Phase A–D artefacts → SoAW and delivery contract → this Phase-G retrospective review → publish the project brief 01a21a13-56a6-7119-bc26-96d865079fd5 and evidence 01a21a17-3b84-74d9-a644-195ebdf00a64. The WSJF inputs recorded by the tranche-4 refinement cadence are 10/8/7/8 with 14 open packages (0 P0, 1 P1, 13 P2). The project stays active; the tranche-4 review decides continue against its exit criteria, and any close is a separate gate decision.
