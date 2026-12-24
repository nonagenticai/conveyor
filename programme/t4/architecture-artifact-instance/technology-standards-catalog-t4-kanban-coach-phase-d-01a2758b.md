---
document_id: "01a2758b-4dec-75ff-9f00-5725a546a4b5"
version: 1
title: "Technology Standards Catalog — T4 Kanban coach (Phase D)"
project: "T4"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:39:06.903802+00:00"
---

# Technology Standards Catalog — T4 Kanban coach (Phase D)

## Metadata

Type catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-57ed-7267-ab06-1a3585f3acd8; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Nine standards. The database is deliberately simple: two coach tables, one partial unique index, closed text columns with CHECK backstops. The interesting guarantees are in process, not schema: the runtime cannot edit a remedy, the model cannot choose one, the effect precedes the row, and the policy row rather than a deploy controls the window, the floor and the systemic set. The gate instrument is a standard in its own right: a clause that no named test proves is a gate failure, and evidence that does not hash to the current HEAD is stale by construction.

## Links

Derives from SPEC_V2 §6.2, §6.3, §9.3–§9.4 and §12, the coach and kata modules, the store contract and grants, and the gate instrument. Realizes the Phase D standards view for the coach capability; reuses the repository's action-registry and RLS conventions.

## Document

The catalog records the standards the code embodies. It does not record a successful enforcement run: the compile and test verdict belongs to CI, and at this snapshot the project acceptance record is red on the governance checks enumerated in the evidence output.
