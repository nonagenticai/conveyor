---
document_id: "01a2758e-439c-7139-8b66-8abe4c3ed69d"
version: 1
title: "Technology standards — usage inventory"
project: "S00"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:50.214281+00:00"
---

# Technology standards — usage inventory

## Metadata

Retrospective catalogue for S00, authored 2026-11-26 from the slice plan and the rework note. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d26-7573-9b0c-e0f60af92003.

## Entries

Eight standards. The schema fixes the row shape with nine required keys and closed enums. The contract is a JSON array with one documented row per surface. The SQL discipline is read-only and direct on master, because a session SET through PgBouncer would poison the next client. LogQL needs a quoted host field and a positive control, and it treats query_failed as a third state. Identity is P-NNNN over a normalised surface. Classification fixes the precedence and the contradiction rule. Acceptance strings exist only on used rows. The evidence standard retains two raw samples and binds the result to a hash.

## Links

This artefact carries one typed edge: Data entity catalog — usage inventory as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: name the formats, disciplines and instruments the inventory relies on. Scope: the JSON contract, the read-only SQL discipline, LogQL sampling, identity, classification, acceptance strings and the signed hash. It was authored retrospectively on 2026-11-26 and names only standards that the plan's steps and the signed record actually apply.
