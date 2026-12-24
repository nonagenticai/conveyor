---
document_id: "01a2758a-8dde-70df-b9bf-742cdf00a924"
version: 1
title: "Data Entity/Data Component Catalog — S05 Board (Phase C)"
project: "S05"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:13.177539+00:00"
---

# Data Entity/Data Component Catalog — S05 Board (Phase C)

## Metadata

Type catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d29-796d-967b-1e819a4dd40a; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Thirteen rows: the nine board tables of plan §2.5 in the plan's order, plus the may_move function, the board-export/v1 format, the webhook delivery job and the event emitter.

## Links

Derives from the slice plan §5–§7 and data-arch §2.5; realizes the Phase C data view; reuses the S03 tenancy and `_tx` conventions and the S02 event and job primitives.

## Document

The artefact sits under the slice plan and migrations/0004_board.sql; the schema is the entity record and the plan §7 gate is its verification.
