---
document_id: "01a2758d-6e62-73d1-81fd-890c92ec842e"
version: 1
title: "Technology Standards Catalog — S10 Copilot / AG-UI (Phase D)"
project: "S10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:47.261539+00:00"
---

# Technology Standards Catalog — S10 Copilot / AG-UI (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S10; tranche 6; retrospective under the standing delegation. The standards are the ones the tree actually uses; the catalog is a reading of the workspace, not a wish list.

## Entries

Eight technology standards: Postgres with forced row-level security, scoped store transactions, the one action registry, RFC 9457 problems, the outbox and SSE replay rule, the external completion action, the AG-UI frame vocabulary, and the no-expiry approval ruling. Each names the rule that makes it safe and the file that carries it; the AG-UI row records a serializer over the native stream rather than a second protocol.

## Links

Reuses the Solution Concept Diagram's node set and depends on the Data Entity catalog's writers. The source is `migrations/0018_copilot.sql`, `crates/store/src/copilot.rs`, `crates/actions/src/agent_surface.rs`, `crates/actions/src/integrations/inference.rs`, `crates/api/src/copilot/agui.rs` and `crates/api/src/copilot/turns.rs`.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It closes the Phase D view: a reader can see which standards the copilot rests on, which one is an explicit owner ruling, and where the external model boundary refuses rather than substitutes.
