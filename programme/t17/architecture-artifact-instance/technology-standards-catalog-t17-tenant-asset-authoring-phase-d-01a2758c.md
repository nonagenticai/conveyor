---
document_id: "01a2758c-3757-720d-9f3c-be68baebdd79"
version: 1
title: "Technology Standards Catalog — T17 Tenant Asset Authoring (Phase D)"
project: "T17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:58.237791+00:00"
---

# Technology Standards Catalog — T17 Tenant Asset Authoring (Phase D)

## Metadata

Type catalog; phase d; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d38-7db1-b685-d76bd4cebf47; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 8 entries. Language — Rust for the store, the five actions and the web screen; the E2E is Playwright; Registry — five authoring actions in the ActionSpec registry with parity samples; EXPECTED 513 → 518; RLS — both authoring tables carry tenant RLS; Lifecycle — draft → reviewed|rejected → published, one published row per (kind, key); Review gate — a human authoring.review decision; self-approval forbidden by the T3 policy; Payload authority — the store-side CHECKs refuse a payload that would widen a tool grant; Web — the /authoring route, four status tiles and kind/status filters; Evidence — the tests and the merges c29c7f52d, 38334552e, ca392a97d; actions:authoring = exists. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Stakeholder Map — T17 Tenant Asset Authoring (Phase A) (dependency). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Technology Standards Catalog — T17 Tenant Asset Authoring (Phase D) for T17. It is anchored in the inception set, the published evidence document and the merged delivery: the two authoring tables, the five actions, the human review gate, the dependency and tool-grant refusals and the real-app E2E are the build the record now governs. The artefact is authored for the retrospective active state; where the published record and the plan differ, the published record is carried and the difference is named in the Phase-G review.
