---
document_id: "01a274a7-d77b-721a-b4c6-3f61ece18419"
version: 1
title: "S04 Data Entity Catalogue"
project: "S04"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T13:11:49.299162+00:00"
---

# S04 Data Entity Catalogue

## Metadata

Retrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.

## Entries

The catalogue lists the record S04 owns or relies on. The declaration is `ActionSpec`; the projection is `ActionManifest`; the tables are `action_registry`, `idempotency_key`, `action_invocation` and the S02 `audit_event`; the derived artefact is `served-spec.lock.json`; and the ingested external specification is pinned as its own record. S04 writes no event row; the outbox is S02's. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the §8.1 create action stores.

## Links

This artefact links to **S04 Technology Standards Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.

## Document

The artefact's published document is `S04 Data Entity Catalogue` — its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.
