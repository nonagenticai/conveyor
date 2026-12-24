---
document_id: "01a27590-1a8b-753e-ab7f-f51e7e325054"
version: 1
title: "Solution Concept Diagram — S15 Capability, Knowledge and Memory (Phase A)"
project: "S15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:21.442767+00:00"
---

# Solution Concept Diagram — S15 Capability, Knowledge and Memory (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S15; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

The concept has three parts and one seam. A capability row carries the executor spec and a versioned knowledge binding; the run resolves it and checks readiness before its first step; retrieval goes to the strata pack the binding names, and memory is written hot, consolidated cold into `strata_rag`, and recalled by `source_id`. The seam is the start path, not a new scheduler.

## Links

Realizes the Requirements Catalog; depends on the Business Capability Map and the Data Entity catalog; reuses S11's `resolve_start_context` and `ensure_start_ready` seam and S09's ingest and retrieval actions. The diagram is prose because the artefact store holds text bodies; an image would be a second, unchecked source.

## Document

The concept keeps the model loop out of scope: a capability names an executor, it does not implement one. That is why the diagram shows a binding and a readiness check rather than an agent loop. A reader who expects S15 to run the loop will find the loop belongs to S13 and the capability merely configures it.
