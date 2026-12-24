---
document_id: "01a27599-8e87-7607-ab8e-4f6327a8a26d"
version: 1
title: "Technology Standards Catalog — T12 One organisation loop (Phase D)"
project: "T12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:56.550262+00:00"
---

# Technology Standards Catalog — T12 One organisation loop (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect; reviewer the Architecture Board; review date 2026-11-28; project T12; tranche 13. The standards are the workspace's pinned stack plus the public rules the repository adopted on 2026-11-20.

## Entries

Seven standards. Rust, the pinned workspace toolchain with no new crate. sqlx and Postgres 18, using the existing migrations and query macros. axum and tokio, the existing server and action invocation path. `conveyor_actions::invoke`, the registry entry the harness calls, the same path `organisation_gate.rs` uses. serde and the actions derive for spec projection and fixtures. The test-crate harness under `apps/server/tests/`, with the fixture pattern reused unchanged and no second database harness. The compile verdict is the repository's GitHub-hosted preflight; no local compiling command and no retired `rbuild` invocation is claimed.

## Links

Reuses the Solution Concept Diagram it serves. It depends on the Data Entity/Data Component Catalog for the store and the query layer, and the closure review cites it when it states that the retired rollout command is not claimed as run.

## Document

Sources: `Cargo.toml` and `Cargo.lock` at main@e9628d61a, `apps/server/tests/organisation_gate.rs`, and the owner direction of 2026-11-20 on the Rust preflight. The catalog records the stack the harness already uses; it adds no dependency.
