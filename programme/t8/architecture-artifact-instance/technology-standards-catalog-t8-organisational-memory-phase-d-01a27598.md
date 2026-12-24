---
document_id: "01a27598-eab8-777c-8b99-0dcbc1d35551"
version: 1
title: "Technology Standards Catalog — T8 Organisational memory (Phase D)"
project: "T8"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:14.109255+00:00"
---

# Technology Standards Catalog — T8 Organisational memory (Phase D)

## Metadata

Type: technology standards catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase D, HLD plateau, project T8.

## Entries

The lifecycle runs on the repository's Rust workspace, Postgres 18 behind PgBouncer with a separate migrate role, the one approval primitive every gate uses, and the hosted preflight as the compile verdict.

## Links

Reuses the Business Capability Map: the standards exist so the memory is provable on the estate's own instruments, not a bespoke approval mechanism that could disagree with the programme's other gates.

## Document

The catalogue fixes the rule the capability depends on: a promotion is an approval row in the same store as every other gate, so a lesson's review can be audited by the same reader that audits a tranche review.
