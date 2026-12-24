---
document_id: "01a27590-8af7-7219-99cb-7394aa3409ba"
version: 1
title: "Business Capability Map — S16 Inference Ledger and Prompt Audit (Phase B)"
project: "S16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:41.294511+00:00"
---

# Business Capability Map — S16 Inference Ledger and Prompt Audit (Phase B)

## Metadata

Type diagram; phase B; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S16; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Three capabilities. Inference capture turns a call into a durable row and is the engine's, not a handler's. Prompt audit turns a prompt surface into findings and is a procedure. Cost attribution turns rows into an answer and is a read, never a write. Each capability names the action family it exposes and the requirement it satisfies.

## Links

Derives from the Solution Concept Diagram and the Requirements Catalog; feeds the Data Entity and Technology Standards catalogs. The capability view is the one the tenant sees: capture happens without the tenant asking, audit happens when a prompt is published, and attribution happens when someone asks what a run cost.

## Document

The map is a value view, not an org view: it says what the platform can do for a tenant, not which team owns it. That split matters here because capture is engine code while audit is a procedure, and a reader who confuses the two will look for a handler that records calls and not find one.
