---
document_id: "01a27597-ce4b-761b-8588-bc8b1a775169"
version: 1
title: "Architecture Artefact Index — S12 (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:41:55.696475+00:00"
---

# Architecture artefact index

## Metadata

Seven A–D artefacts for S12 UI Build-out, the UI build-out, at the 2026-11-28 retrospective snapshot. Phase A carries four PSA artefacts (a stakeholder matrix, two catalogs and a diagram); Phases B, C and D carry one HLD artefact each. Owner: the conveyor programme session; reviewer: the Architecture Board's standing delegation; the related project row is closed.
## Entries

| # | artefact | phase | plateau | kind | principal links |
|---|---|---|---|---|---|
| 1 | Stakeholder Map — S12 UI Build-out (Phase A) | a | psa | matrix | derivation → Driver/Goal/Objective Catalog |
| 2 | Driver/Goal/Objective Catalog — S12 UI Build-out (Phase A) | a | psa | catalog | dependency → Stakeholder Map; realization → Requirements Catalog |
| 3 | Requirements Catalog — S12 UI Build-out (Phase A) | a | psa | catalog | derivation → Driver/Goal/Objective Catalog; realization → Solution Concept Diagram |
| 4 | Solution Concept Diagram — S12 UI Build-out (Phase A) | a | psa | diagram | dependency → Requirements Catalog; realization → Business Capability Map |
| 5 | Business Capability Map — S12 UI Build-out (Phase B) | b | hld | diagram | derivation → Solution Concept Diagram; realization → Data Entity/Data Component Catalog |
| 6 | Data Entity/Data Component Catalog — S12 UI Build-out (Phase C) | c | hld | catalog | dependency → Business Capability Map; realization → Technology Standards Catalog |
| 7 | Technology Standards Catalog — S12 UI Build-out (Phase D) | d | hld | catalog | dependency → Data Entity/Data Component Catalog; reuse → Solution Concept Diagram |
## Links

The derivation chain is: driver catalog from stakeholder map, requirements catalog from driver catalog, solution concept realizing the requirements, capability map from the solution concept, data catalog realizing the capability map, and the technology catalog reused by the solution concept. An artefact with no link is an orphan and is refused before the create; every target above is a title in this pack.
## Document

This index is the `architecture-artifact` document of the pack and is published by the factory's batch at execution. The individual artefacts carry the substance; the closure review cites the requirements catalog for the gate status, and the record's two closure packages are named there rather than omitted.
