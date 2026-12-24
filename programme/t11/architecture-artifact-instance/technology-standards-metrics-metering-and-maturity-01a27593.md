---
document_id: "01a27593-6645-73b2-aac2-f7d6fdffc9a6"
version: 1
title: "Technology standards — metrics, metering and maturity"
project: "T11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:00.505931+00:00"
---

# Technology standards — metrics, metering and maturity

## Metadata

Retrospective catalogue for T11, authored 2026-11-26 from the 2026-11-21 rework transcript and the delivered code. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; subject project 01a1d039-0d36-782b-8b18-ff07a64dedbe.

## Entries

Twelve standards. PostgreSQL 18 with forced row-level security holds both T11 tables; migrations are forward-only and numbered; the Rust workspace is edition 2024 with unsafe code forbidden, and the dependency direction runs from api through actions and store to domain. One ActionSpec declaration projects to HTTP, MCP and OpenAPI, and the served-spec lock pins the eight metrics actions. Measurement is derived at read time, with no stored metric and no stored cost; money is numeric(18,6) compared at six decimals; thresholds are versioned tenant rows over a closed nine-name vocabulary. Errors use stable problem slugs, cache classes follow V1 decision D23, routes are unversioned, and the console reads only the published snapshot.

## Links

This artefact carries one typed edge: Data entity catalog — metrics, metering and maturity as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: name the formats, disciplines and instruments T11 fixes for measurement, precision, configuration and the console. Scope: store, migrations, the action surface, precision, error slugs and the snapshot-only console rule. It was authored retrospectively on 2026-11-26 and names only standards that the delivered migration, code and tests actually apply.
