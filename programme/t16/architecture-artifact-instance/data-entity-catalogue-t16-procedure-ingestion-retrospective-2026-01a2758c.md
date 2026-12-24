---
document_id: "01a2758c-72e6-7161-915d-fdd555b2302d"
version: 1
title: "Data entity catalogue — T16 procedure ingestion (retrospective, 2026-11-23)"
project: "T16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:41.325336+00:00"
---

# Data entity catalogue — T16 procedure ingestion (Phase C)

## Metadata

Type catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d38-76fb-9394-b75934d16fcd; artefact 01a22213-4746-783f-8ad7-a4e2f6fc0bd1; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. Five entity rows with their owning schema and table names; no row data is recorded.

## Entries

Five entity rows: the procedure row carrying source, version and status in the procedures schema; the draft row holding capability and job drafts in procedure_draft; the knowledge-pack row bound by reference in the knowledge schema; the approval rows (approval and approval_decision) owned by the gate and carrying the publication decision; and the evidence row spanning document and wbs_node.evidence, which carries the acceptance transcript and tests. All rows are tenant-scoped in the one PostgreSQL 18 store.

## Links

Derives from docs/SPEC_V2.md §12, decision D53 and the solution concept 01a22213-11cf-7d68-bd9f-5f63486541e8; realizes the Phase C data view for the procedure-ingestion slice; reuses the technology standards 01a22213-6220-7dd4-971c-18664a9bbe89 and the approved requirements catalogue 01a22212-f6ff-7b22-b2da-39fce0615573.

## Document

The artefact sits in T16's approved Phase A–D set under scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d, taken 2026-11-24T16:58:21Z, and is published with the retrospective record: the project brief 01a21a13-56a6-7119-bc26-96d865079fd5, the acceptance evidence 01a21a17-3b84-74d9-a644-195ebdf00a64 and the project baseline 01a21a18-4ab3-750f-aa4f-15c3907bdec6 carry the narrative. This body renders the approved rows as authored prose and adds no row, no commitment and no scope. The catalogue names ownership and table only and records no row data, which keeps live tenant state out of the governance record.
