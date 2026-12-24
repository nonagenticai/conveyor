---
document_id: "01a2757e-aeac-76e7-950d-f532f189d475"
version: 1
title: "T19F — Architecture artifact (the typed TOGAF set)"
project: "T19F"
unit: "T19F"
category: "architecture-artifact"
published_at: "2026-12-14T17:05:07.459051+00:00"
---

# Architecture artefact — T19F forum bindings

The typed TOGAF artefact set for T19F: seven artefacts, their links, the published
document and the Statement of Architecture Work they sit under.

## Metadata

| Field | Value |
|---|---|
| Project | T19F — Forum bindings (policy authoring, board sitting, cadence) |
| Artefact type | architecture-artifact (TOGAF, §8.1) |
| Version | 1 |
| Owner | programme-architect |
| Reviewer | Conveyor Architecture Board |
| Review date | 2026-11-25 |
| Phase / plateau | A–G / PSA + HLD + capability |
| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |

## Entries

| Artefact | Type | Phase / plateau | Entries | Status |
|---|---|---|---|---|
| T19F — Technology standards (01a210bc-b7e1-7a83-b322-81d74e0a903a) | technology_standards | d/hld | 4 | approved |
| T19F — Data entity catalog (01a210bc-92bd-71d7-964f-8d9761e78baa) | data_entity_catalog | c/hld | 6 | approved |
| T19F — Business capability map (01a210bc-6b09-7785-ab85-5e72fc64997a) | business_capability_map | b/hld | 3 | approved |
| T19F — Solution concept (01a210bc-465a-7d83-b9c6-7c7b089d8b02) | solution_concept | a/psa | 4 | approved |
| T19F — Requirements catalog (01a210bc-1f7b-7703-bb2d-a0d8695d12bd) | requirements_catalog | a/psa | 8 | approved |
| T19F — Drivers, goals and objectives (01a210bb-f6ea-7d99-b23f-4dc3dace459c) | driver_goal_objective | a/psa | 9 | approved |
| T19F — Stakeholder map (01a210bb-cfc9-72ec-85f5-619bf730fff9) | stakeholder_map | a/psa | 6 | approved |

Every entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A–D mandatory set for a project at phase G.

## Links

| From | Kind | To |
|---|---|---|
| T19F — Drivers, goals and objectives | derivation | T19F — Requirements catalog |
| T19F — Requirements catalog | derivation | T19F — Solution concept |
| T19F — Solution concept | realization | T19F — Data entity catalog |
| T19F — Solution concept | realization | T19F — Business capability map |
| T19F — Stakeholder map | dependency | T19F — Business capability map |
| T19F — Business capability map | realization | T19F — Technology standards |
| T19F — Data entity catalog | realization | T19F — Technology standards |

The edges follow the design's §Links: goals derive requirements, requirements derive the
solution concept, the concept realizes the data entities and the capability map, the
stakeholder map depends on the capability map, and both the capability map and the data
entities are realized on the technology standards.

## Document

This output is the published `architecture-artifact` document for T19F. The artefact set sits under the Statement of Architecture Work `Statement of Architecture Work — T19F forum bindings (2026-11-25)` (01a210bd-ba25-78c1-a363-3eea5aa71335), approved by the Architecture Board under the standing delegation; the board decision is `01a210bd-cdb2-7f2f-ac9a-c314fb1856af`.
