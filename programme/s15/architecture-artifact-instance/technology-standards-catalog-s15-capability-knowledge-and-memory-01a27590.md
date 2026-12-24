---
document_id: "01a27590-2905-746c-8af0-d4c394bed355"
version: 1
title: "Technology Standards Catalog — S15 Capability, Knowledge and Memory (Phase D)"
project: "S15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:26.083561+00:00"
---

# Technology Standards Catalog — S15 Capability, Knowledge and Memory (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S15; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Four standards. Row-level security forced with a tenant column on every new table. Immutable documents: ingest a new version and prune the old, never update in place. One retrieval path per run: `knowledge.query`. And the placement rule that ships both new actions in the actions crate, never in the API crate, so the surface stays a transport.

## Links

Derives from the Data Entity catalog; realizes the technology half of the Solution Concept Diagram; reuses the platform's existing RLS, ingest and registry conventions rather than adding one. Each standard names the failure it prevents, so the catalogue is enforceable in review rather than aspirational.

## Document

The immutability entry is the one with a measured cost: a document updated in place would silently rewrite the passage a run cited, so the cited text would no longer be reproducible. The card-id header on ingested documents is the other half of the same guarantee, because cross-source dedupe on prune can otherwise delete a document two cards share.
