---
document_id: "01a2758e-9fea-779b-a3d2-6343e25302de"
version: 1
title: "Technology standards — UI stack"
project: "S01"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:06.646203+00:00"
---

## Metadata

Retrospective catalog artefact for S01, authored 2026-11-26 from the slice plan's measurement protocol, ADR 0001 and the rework note. Phase d, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.

## Entries

Seven standards. The version triad is a hard constraint: three Leptos crates on one minor, or the build fails with a type error that names neither crate. cargo-leptos is the build route, with release and wasm-opt and the built output served directly. The throttling protocol is what makes the numbers comparable, and Lighthouse is only a cross-check. Chrome 156 through Playwright is the browser of record. The last two standards are the report itself: gzip-9 bundle bytes, and the ADR's eight-by-two table with an explicit not-recoverable note where the set is incomplete.

## Links

The artefact carries one typed edge: Data entity catalog — UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it records that every measured entity is produced under one of these standards.

## Document

Purpose: name the versions, tools and measurement standards the spike pinned, and where each is enforced. Scope: Leptos 0.9.0-rc1, cargo-leptos 0.3.11, Playwright, Chrome and Lighthouse, the throttling protocol and the ADR's own standard. Authored retrospectively on 2026-11-26, it names only versions and settings the plan and the ADR actually record.
