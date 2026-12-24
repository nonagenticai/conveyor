---
document_id: "01a2758c-50e6-7520-8653-af0245fe3209"
version: 1
title: "Solution concept — T16 procedure ingestion (retrospective, 2026-11-23)"
project: "T16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:38.662879+00:00"
---

# Solution concept — T16 procedure ingestion (Phase A)

## Metadata

Type diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d38-76fb-9394-b75934d16fcd; artefact 01a22213-11cf-7d68-bd9f-5f63486541e8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. Six components and edges, approved in the 2026-11-24 rework cut; no RDF store, graph store or reasoner appears.

## Entries

Six diagram entries: the knowledge pack as a component bound by knowledge_pack_ref, not copied; the procedures capability writing capability, job and PDDL procedure drafts into the one store; the process engine running the PDDL steps of a reviewed, bound procedure; the publication gate where a human approval, never the drafting job, publishes; the three source families (SOP, RDF/OWL and BPMN/Visio/draw.io) entering through the intake actions with no side channel; and the source → draft → published-row edge where a re-ingest versions the draft and the published row stays stable.

## Links

Derives from docs/SPEC_V2.md §12, decision D53 and the requirements catalogue 01a22212-f6ff-7b22-b2da-39fce0615573; realizes the Phase A solution view for the procedure-ingestion slice; reuses the business capability map 01a22213-2d11-7a71-abe8-aa099196cb1c and the technology standards 01a22213-6220-7dd4-971c-18664a9bbe89.

## Document

The artefact sits in T16's approved Phase A–D set under scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d, taken 2026-11-24T16:58:21Z, and is published with the retrospective record: the project brief 01a21a13-56a6-7119-bc26-96d865079fd5, the acceptance evidence 01a21a17-3b84-74d9-a644-195ebdf00a64 and the project baseline 01a21a18-4ab3-750f-aa4f-15c3907bdec6 carry the narrative. This body renders the approved rows as authored prose and adds no row, no commitment and no scope. The concept deliberately contains no RDF store, graph store or reasoner, matching D53, and the data entity catalogue 01a22213-4746-783f-8ad7-a4e2f6fc0bd1 names the tables it touches.
