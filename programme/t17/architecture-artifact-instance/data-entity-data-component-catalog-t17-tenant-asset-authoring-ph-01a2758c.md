---
document_id: "01a2758c-2b0f-73d3-bd64-a8f2bc725b9d"
version: 1
title: "Data Entity/Data Component Catalog — T17 Tenant Asset Authoring (Phase C)"
project: "T17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:58.007929+00:00"
---

# Data Entity/Data Component Catalog — T17 Tenant Asset Authoring (Phase C)

## Metadata

Type catalog; phase c; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d38-7db1-b685-d76bd4cebf47; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 7 entries. authoring_intake — the brief and documents that enter the lifecycle; authoring_asset — the draft/reviewed/published lifecycle, payload authority CHECKs and the one-published-row index; governed_asset, document — the published asset owns its lifecycle; the document model owns the source; department, job, procedure, policy — the target tables; T17 drafts them, the target publishes them; approval, approval_decision — the review gate reuses T3's decision ladder; tool_binding, tool grant — T13 owns the tools; T17 may request, never widen; migrations/0064_authoring.sql — the two authoring tables. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Technology Standards Catalog — T17 Tenant Asset Authoring (Phase D) (dependency). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Data Entity/Data Component Catalog — T17 Tenant Asset Authoring (Phase C) for T17. It is anchored in the inception set, the published evidence document and the merged delivery: the two authoring tables, the five actions, the human review gate, the dependency and tool-grant refusals and the real-app E2E are the build the record now governs. The artefact is authored for the retrospective active state; where the published record and the plan differ, the published record is carried and the difference is named in the Phase-G review.
