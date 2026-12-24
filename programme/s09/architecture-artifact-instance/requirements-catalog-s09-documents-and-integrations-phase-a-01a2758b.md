---
document_id: "01a2758b-59eb-7475-a1e3-577053667e0d"
version: 1
title: "Requirements Catalog — S09 Documents and integrations (Phase A)"
project: "S09"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:22.663008+00:00"
---

# Requirements Catalog — S09 Documents and integrations (Phase A)

## Metadata

Type catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d2d-71f1-a403-c9abe52c1888; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten requirements: the seven gate properties (round-trip, cap, secret, workers, reports, externals, billing), the four tables with FORCE RLS, the 27 declared actions of which 26 are registered, and the nine event types. Each row names its executable proof in the plan's gate or its test targets.

## Links

Derives from SPEC section 8 S9 and the slice plan sections 5, 6, 7 and 8; realizes the Phase A requirements view; reuses the S03 schema conventions and the S04 registry with its OpenAPI and MCP projection. The acceptance instrument is acceptance/programme/S09.toml.

## Document

The artefact sits under the slice plan. The snapshot contains no run of properties a to g and no evidence that the deployed MinIO leg or the live strata_ingest call was exercised; the catalogue therefore states the required proof without claiming it was observed.
