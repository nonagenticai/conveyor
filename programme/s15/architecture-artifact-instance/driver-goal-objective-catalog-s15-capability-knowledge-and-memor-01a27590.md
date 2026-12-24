---
document_id: "01a27590-0c65-7544-a159-6b246b4bd2dd"
version: 1
title: "Driver/Goal/Objective Catalog — S15 Capability, Knowledge and Memory (Phase A)"
project: "S15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:20.924214+00:00"
---

# Driver/Goal/Objective Catalog — S15 Capability, Knowledge and Memory (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S15; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Four drivers. A capability must be a thing the record holds, not a word in a catalogue, or a run cannot be told what it is about to do. Readiness must be decided before a run starts, so a broken capability fails fast rather than half-way. Knowledge must be versioned, so a run's cited passage is reproducible. And memory must consolidate, so a card's working notes survive the card.

## Links

Derives from `docs/plans/slices/S15-capability-knowledge-memory.md` §1 and §9; feeds the Requirements Catalog; depends on the Stakeholder Map for ownership. The first driver is the one that changes the schema: it moves capability out of `catalogue_entry` and into its own table with its own versioning, which is a migration rather than a convention.

## Document

The catalogue records why readiness is a pre-run decision rather than a runtime fallback. A readiness check that runs after the first step produces a half-built run and an error that names the wrong cause; the drivers make the ordering explicit so a later optimisation cannot move it.
