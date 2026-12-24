---
document_id: "01a27590-25eb-75a5-ad3c-7cbc7ead830f"
version: 1
title: "Data Entity/Data Component Catalog — S15 Capability, Knowledge and Memory (Phase C)"
project: "S15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:25.045731+00:00"
---

# Data Entity/Data Component Catalog — S15 Capability, Knowledge and Memory (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S15; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Three conveyor entities and one external store. `capability` carries the executor spec and the version; `capability_agent` and `capability_relation` carry the configuration and the edges; `work_package_memory` carries the hot rows. The external store is `strata_rag`, which owns retrieval and receives the consolidated memory. Every new table carries `tenant_id` with row-level security forced.

## Links

Derives from the Business Capability Map; realizes all three capabilities; depends on the Technology Standards catalog for the RLS and immutability conventions. The split between the hot rows and the derived digests is the entity decision that makes consolidation possible without a second write path.

## Document

Hot rows are the record and the digests are derived, so a consolidation failure loses a digest rather than the memory. Retrieval is `strata`'s: the conveyor owns the binding, and a run that retrieved by any path other than `knowledge.query` would make the pinned pack a suggestion rather than a contract.
