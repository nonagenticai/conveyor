---
document_id: "01a27591-2947-7391-a992-40eee053030e"
version: 1
title: "Technology Standards Catalog — S06d Interaction Connector Standard (Phase D)"
project: "S06d"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:09.095106+00:00"
---

# Technology Standards Catalog — S06d Interaction Connector Standard (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06d; tranche 8; retrospective under the standing delegation. The standards are the ones the tree and the migration actually use; the catalog is a reading of the workspace, not a wish list.

## Entries

Seven technology standards: the schemars config schema, Postgres with forced row-level security, sealed secrets under CONVEYOR_SECRET_KEK, the rmcp wire from S06b, the Telegram Bot API, the JSON webhook gateway and the served OpenAPI lock. Each names the rule that makes it safe and the check or owner that holds it.

## Links

Reuses the Solution Concept Diagram's node set and depends on the Data Entity catalog's writers. The source is the workspace dependency set, `crates/actions/src/channel/connectors/telegram.rs` and `webhook.rs` for the two shipped kinds, and the plan's §3 decision 2 for the sealed-secret root key.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It closes the Phase D view: a reader can see which platforms the standard stands on, and that per-kind code is deliberately limited to parsing a platform payload.
