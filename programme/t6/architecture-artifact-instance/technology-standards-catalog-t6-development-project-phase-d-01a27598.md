---
document_id: "01a27598-a694-7566-9c08-86cabadde783"
version: 1
title: "Technology Standards Catalog — T6 Development project (Phase D)"
project: "T6"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:54.283876+00:00"
---

# Technology Standards Catalog — T6 Development project (Phase D)

## Metadata

Type: technology standards catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase D, HLD plateau, project T6.

## Entries

The chain runs on the repository's Rust workspace and its GitHub-hosted CI, the merge queue, Postgres 18 behind PgBouncer with a separate migrate role, and the image deploy path with a tested rollback.

## Links

Reuses the Business Capability Map: the standards exist so the governed capability is provable on the estate's own instruments rather than a bespoke script that could bypass them.

## Document

The catalogue fixes the two rules the capability depends on: the compile verdict comes from the hosted preflight, never a local build, and no deploy path may skip the rollback record. A future change that breaks either breaks the project's claim.
