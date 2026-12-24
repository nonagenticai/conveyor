---
document_id: "01a27598-0fcc-732b-9b56-e3a146ff9a44"
version: 1
title: "Architecture Artefact Index — T5 (retrospective, 2026-11-28)"
project: "T5"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:42:18.070535+00:00"
---

# Architecture artefact index

## Metadata

Seven A–D artefacts for T5 Kata, the kata capability, at the 2026-11-28 retrospective snapshot. Phase A carries four PSA artefacts (a stakeholder matrix, two catalogs and a diagram); Phases B, C and D carry one HLD artefact each. Owner: the conveyor programme session; reviewer: the Architecture Board's standing delegation; the related project row is closed.
## Entries

| # | artefact | phase | plateau | kind | principal links |
|---|---|---|---|---|---|
| 1 | Stakeholder Map — T5 Kata (Phase A) | a | psa | matrix | derivation → Driver/Goal/Objective Catalog |
| 2 | Driver/Goal/Objective Catalog — T5 Kata (Phase A) | a | psa | catalog | dependency → Stakeholder Map; realization → Requirements Catalog |
| 3 | Requirements Catalog — T5 Kata (Phase A) | a | psa | catalog | derivation → Driver/Goal/Objective Catalog; realization → Solution Concept Diagram |
| 4 | Solution Concept Diagram — T5 Kata (Phase A) | a | psa | diagram | dependency → Requirements Catalog; realization → Business Capability Map |
| 5 | Business Capability Map — T5 Kata (Phase B) | b | hld | diagram | derivation → Solution Concept Diagram; realization → Data Entity/Data Component Catalog |
| 6 | Data Entity/Data Component Catalog — T5 Kata (Phase C) | c | hld | catalog | dependency → Business Capability Map; realization → Technology Standards Catalog |
| 7 | Technology Standards Catalog — T5 Kata (Phase D) | d | hld | catalog | dependency → Data Entity/Data Component Catalog; reuse → Solution Concept Diagram |
## Links

The derivation chain is: driver catalog from stakeholder map, requirements catalog from driver catalog, solution concept realizing the requirements, capability map from the solution concept, data catalog realizing the capability map, and the technology catalog reused by the solution concept. An artefact with no link is an orphan and is refused before the create; every target above is a title in this pack.
## Document

This index is the `architecture-artifact` document of the pack and is published by the factory's batch at execution. The individual artefacts carry the substance; the closure review cites the requirements catalog for the gate status, and the open findings carried by the three code units are named there rather than omitted.
