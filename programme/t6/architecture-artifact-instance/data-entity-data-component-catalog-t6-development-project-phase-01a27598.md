---
document_id: "01a27598-a440-7680-b98b-b614fc523ad3"
version: 1
title: "Data Entity/Data Component Catalog — T6 Development project (Phase C)"
project: "T6"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:53.484861+00:00"
---

# Data Entity/Data Component Catalog — T6 Development project (Phase C)

## Metadata

Type: data entity catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase C, HLD plateau, project T6.

## Entries

Four entities: the development project row, the approval rows that name each gate's approver, the runs attached to the project, and the rollback record carrying both digests and the schema generation. Migration 0068 creates the project and rollback tables.

## Links

Depends on the Technology Standards Catalog: the rows live in the one Postgres primary, are reached through PgBouncer, and the schema is migrated by the pipeline's migrate role — the standards the project's own deploy chain must obey.

## Document

The catalogue records why the project cannot be proved from CI logs: a green run is one input, and the capability's claim is that the row plus its approvals plus the deploy record agree. That is what a reviewer reads at closure.
