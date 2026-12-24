---
document_id: "01a27591-8ae8-763f-bfac-98c76178bd57"
version: 1
title: "Business Capability Map — S13 Process Engine (Phase B)"
project: "S13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:29.954352+00:00"
---

# Business Capability Map — S13 Process Engine (Phase B)

## Metadata

Type diagram; phase B; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S13; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The capability levels are the retrospective reading: each capability is delivered by a named module or action family and is proven by a named suite or generated file, not by an aspiration.

## Entries

Seven capabilities: process authoring and publish, process execution, judged acceptance, run-tree orchestration, durable bus delivery, map authoring and read, and flow-disposition parity. Each entry names the requirement it satisfies and the module or action family that delivers it. The set covers the whole of the plan's §5 deliverables without adding a capability the tree does not hold, and it leaves the unshipped workflow catalogue out of the capability list because it is not delivered.

## Links

Derives from the Solution Concept Diagram and the Requirements Catalog; realizes the Phase A drivers in the business view; depends on the Data Entity catalog for the rows each capability writes and reads. The source is the plan's §5 deliverable table and §7 gate, which pair each capability with the test or generated file that proves it at the snapshot.

## Document

The map is a value view, not an org view: it says what the platform can do for a tenant, not which team owns it. That distinction matters here because execution is engine code, the judge is an external action seam, the map is a document and the bus is a transport; a reader who conflates them will look for an executor in the map or a process in the bus. The capabilities are the seven the record supports today.
