---
document_id: "01a274a9-8540-7216-8226-7fbdf0182f2e"
version: 1
title: "Technology Standards Catalogue — T13 Tool platform (Phase D, retrospective)"
project: "T13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T13:13:36.797754+00:00"
---

# Technology standards — T13 tool platform

## Metadata

Retrospective catalog for T13, authored 2026-11-26 from SPEC_V2 §11.1–§11.10, the T13 row in SPEC_V2 §12 and the project transcript. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.

## Entries

Eight standards. The workspace keeps tool code in one Rust repository. Postgres 18 holds the four tables and the reused rows under tenant-scoped writes. MinIO is reached directly by the adapter, with the tenant prefix as the separation rule. The closed schema subset decides input before egress. Destination aliases keep URLs out of a caller's hands, and the two BYO protocols are fixed at OpenAPI 3.1 and streamable-HTTP MCP. The counting stub makes each refusal a wire assertion, and idempotency keys with bounded polls keep retries safe.

## Links

This artefact carries one typed edge: Data entity catalog — T13 tool platform as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: name the formats, protocols and instruments the tool platform relies on. Scope: the workspace, the database, the object store, the schema subset, addressing, BYO protocols, instrumentation and idempotency. It was authored retrospectively on 2026-11-26 and names only standards that SPEC_V2 §11 and the proving suite actually apply, with no version pin asserted beyond what the sources state.
