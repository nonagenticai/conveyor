---
document_id: "01a2758f-3976-74a0-a9ea-a10a00aae44d"
version: 1
title: "Technology Standards Catalog — T0 Model and contracts (Phase D)"
project: "T0"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:37.840387+00:00"
---

## Metadata

Retrospective technology artefact for T0, authored 2026-11-26 from SPEC_V2 §3, §4 and §10 and the rework note. Phase d, plateau hld, kind catalog. The approved row it re-versions is 01a20247-822f-74be-b5a6-0e0e160eb317, whose document is 01a20247-8e74-7417-82d4-1905cf26d80a, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.

## Entries

The catalog carries seven standards. S1 declares each action once; S2 pins the served document operation by operation in served-spec.lock.json; S3 makes the release an immutable artefact pinned like a lockfile; S4 keeps executor_kind an open slug with the registry as authority; S5 keeps routes unversioned; S6 fails closed with a named 409 class; S7 keeps policy values in versioned tenant rows. Each row names the mechanism that enforces it, so a standard is a checkable rule rather than an aspiration.

## Links

The artefact carries one typed edge: Data Entity/Data Component Catalog — T0 Model and contracts (Phase C) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that each standard applies to the entities and components named there.

## Document

Purpose: state the technology standards the organisation spine and the action contracts follow so a later slice inherits one set of rules. Scope: action declaration, lockfile pin, immutable release, open executor kind, unversioned routes, fail-closed refusals and tenant configuration. Each standard cites its enforcement point, and a standard the code does not enforce is not listed.
