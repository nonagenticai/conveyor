---
document_id: "01a2758e-e879-716e-814e-ce14a0238d52"
version: 1
title: "Technology standards — S02 Skeleton"
project: "S02"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:21.019347+00:00"
---

# Technology standards — S02 Skeleton

## Metadata

Retrospective catalog for S02, authored 2026-11-26. Phase d, plateau hld, kind catalog; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.

## Entries

Eight standards make the skeleton reproducible. Rust 2024 with unsafe forbidden and sqlx over Postgres 18 are the language and engine choices; forced row-level security is the policy standard the data catalog depends on. Redis Streams is deliberately a nudge rather than a record, and the OpenAPI lock is deliberately a gate rather than a document. Axum with RFC 9457, tracing and metrics, and a one-command compose loop complete the developer and operator surfaces.

## Links

The standards derive from the data entity catalog: the engine, the role model and the policy shape exist because the eleven tables require them. The solution concept realizes these standards in its components. This is the last artefact of the set, so it closes the chain that began at the stakeholder map; every earlier artefact is reachable from here through the links.

## Document

The document records the standards as the plan's §4 source material and §5 deliverables state them. The retrospective marks one standard as load-bearing for the proofs: the lease is a database row with an expiry, not an in-memory timer, which is why a killed worker's work can be reclaimed by another process. That is a technology choice with a testable consequence, not a preference.
