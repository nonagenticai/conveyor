---
document_id: "01a27598-59d5-7034-a2a6-c19806600d80"
version: 1
title: "Data Entity/Data Component Catalog — S14 Cutover (Phase C)"
project: "S14"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:34.925316+00:00"
---

# Data Entity/Data Component Catalog — S14 Cutover (Phase C)

## Metadata

Type: data entity catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase C, HLD plateau, project S14.

## Entries

The conveyor's own rows are the data: projects, runs, documents and the programme cadences. No legacy entity is copied, because D7 refuses data migration; the seed and the programme's acts are the only writers.

## Links

Depends on the Technology Standards Catalog: the rows live in one Postgres primary reached through PgBouncer, and the standards catalogue fixes the version and the pooling rule.

## Document

The catalogue records that the cutover moved no data and therefore has no migration reconciliation. Its risk is the opposite one: a seed that diverges from the published register, which is why the snapshot's `git_sha` and the register are read together at every tranche review.
