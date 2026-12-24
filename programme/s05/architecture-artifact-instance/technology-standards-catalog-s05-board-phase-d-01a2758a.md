---
document_id: "01a2758a-8de4-7510-8bfa-b79026952f19"
version: 1
title: "Technology Standards Catalog — S05 Board (Phase D)"
project: "S05"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:13.845870+00:00"
---

# Technology Standards Catalog — S05 Board (Phase D)

## Metadata

Type catalog; phase D; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d29-796d-967b-1e819a4dd40a; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten standards: Postgres 18 FORCE RLS, text+CHECK enumeration, numeric positions, cursor pagination, the action-only unversioned write path, the internal event vocabulary, the key-referenced export, the deduped webhook job, the source discipline and the verification route.

## Links

Derives from the slice plan §5–§8, the S03 standards and the repository's current delivery rules; realizes the Phase D standards view; reuses the S04 registry and the S02 outbox.

## Document

The artefact sits under the slice plan; the standards are exercised by migrations/0004_board.sql, the four gate test binaries and tests/load/board.js, and the acceptance instrument is acceptance/programme/S05.toml.
