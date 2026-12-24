---
document_id: "01a27590-6f1e-7213-bf23-780221866e03"
version: 1
title: "Requirements Catalog — S16 Inference Ledger and Prompt Audit (Phase A)"
project: "S16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:37.273209+00:00"
---

# Requirements Catalog — S16 Inference Ledger and Prompt Audit (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S16; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Six requirements, each with the check that proves it. R1 the three tables exist with row-level security forced. R2 a real external call's stored row matches the router's own usage field for field. R3 the cache status is a constrained set of three plus unknown, and a hit with no read tokens is refused. R4 the audit is deterministic and only a high finding blocks a publish. R5 no prompt action carries a process write. R6 the OpenAPI lock stays current.

## Links

Derives from the Driver/Goal/Objective Catalog; realized by the Solution Concept Diagram and the Data Entity catalog; sourced from `docs/plans/slices/S16-inference-audit.md` §7, which names the exact test target behind each requirement. The requirements are stated as observable properties so the manifest's checks and the catalogue cannot drift apart.

## Document

Each requirement carries one owning check in `acceptance/programme/S16.toml`; a requirement with no check would be a wish, and the manifest has none. The retrospective set therefore records four requirements as proved and two as proved-on-a-stub, which is the honest split the slice plan's gate already draws.
