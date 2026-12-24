---
document_id: "01a2758c-7e43-71db-ad0b-4fcf187b1d60"
version: 1
title: "Technology standards — T16 procedure ingestion (retrospective, 2026-11-23)"
project: "T16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:41.362662+00:00"
---

# Technology standards — T16 procedure ingestion (Phase D)

## Metadata

Type catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d38-76fb-9394-b75934d16fcd; artefact 01a22213-6220-7dd4-971c-18664a9bbe89; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. Five standards binding the slice to the estate's one-store, unversioned-route conventions.

## Entries

Five standards: HTTP on unversioned /api routes such as /api/actions/procedures.*, with no version segment, per the programme convention; MCP as the same action registry through a second transport; PDDL as planner input, where procedure drafts compile to PDDL and bound jobs execute the steps; PostgreSQL 18 as the one store with tenant-scoped rows and psycopg 3.3 clients; and the stable Rust workspace carrying the action registry and the procedures capability.

## Links

Derives from docs/SPEC_V2.md §12, decision D53, the unversioned-route and one-store conventions recorded in the programme instructions and the approved solution concept 01a22213-11cf-7d68-bd9f-5f63486541e8; realizes the Phase D standards view; reuses the data entity catalogue 01a22213-4746-783f-8ad7-a4e2f6fc0bd1 and the business capability map 01a22213-2d11-7a71-abe8-aa099196cb1c.

## Document

The artefact sits in T16's approved Phase A–D set under scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d, taken 2026-11-24T16:58:21Z, and is published with the retrospective record: the project brief 01a21a13-56a6-7119-bc26-96d865079fd5, the acceptance evidence 01a21a17-3b84-74d9-a644-195ebdf00a64 and the project baseline 01a21a18-4ab3-750f-aa4f-15c3907bdec6 carry the narrative. This body renders the approved rows as authored prose and adds no row, no commitment and no scope. The standards introduce no second database, transport or runtime graph engine.
