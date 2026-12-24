---
document_id: "01a274a7-748b-72e9-a08a-532168e71b27"
version: 1
title: "S04 Solution Concept Diagram"
project: "S04"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T13:11:22.275717+00:00"
---

# S04 Solution Concept Diagram

## Metadata

Retrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.

## Entries

The solution shape has six components and two flows. `crates/actions-derive` emits the spec value and the `inventory::submit!` from one `#[action]`; the `crates/actions` `Registry` collects and validates them once; the invocation path carries every call; the MCP surface serves the same registry at `/mcp`; the OpenAPI fold and lock project a literal path item per action; and the external ingester derives `kind: external` actions. The boot assertion fails startup before bind when the binary and the database disagree. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the §8.1 create action stores.

## Links

This artefact links to **S04 Business Capability Map** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.

## Document

The artefact's published document is `S04 Solution Concept Diagram` — its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.
