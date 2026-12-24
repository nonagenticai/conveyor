---
document_id: "01a2757e-a8fa-7210-b212-4bb841cfe00e"
version: 1
title: "T19 — Architecture artifact (the typed TOGAF set)"
project: "T19"
unit: "T19"
category: "architecture-artifact"
published_at: "2026-12-14T17:05:06.627560+00:00"
---

# Architecture artefact — T19 decision forums

The typed TOGAF artefact set for T19: seven artefacts, their links, the published 
document and the Statement of Architecture Work they sit under.

## Metadata

| Field | Value |
|---|---|
| Project | T19 — Decision forums (meetings) |
| Artefact type | architecture-artifact (TOGAF, §8.1) |
| Version | 1 |
| Owner | programme-architect |
| Reviewer | Conveyor Architecture Board |
| Review date | 2026-11-24 |
| Phase / plateau | A–D / PSA + HLD |
| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |

## Entries

| Artefact | Type | Phase / plateau | Entries | Status |
|---|---|---|---|---|
| T19 — Technology standards (01a20cde-d6bd-7cfe-88ad-42a1e6db30a7) | technology_standards | d/hld | 7 | approved |
| T19 — Data entity catalog (01a20cde-adbf-7626-9b2b-58faf7164755) | data_entity_catalog | c/hld | 7 | approved |
| T19 — Business capability map (01a20cde-86d7-7257-a45e-b4731ab423a4) | business_capability_map | b/hld | 8 | approved |
| T19 — Solution concept (01a20cde-5f86-7720-9a16-36a964ef255d) | solution_concept | a/psa | 11 | approved |
| T19 — Requirements catalog (01a20cde-371c-7d85-ae2d-780453958bef) | requirements_catalog | a/psa | 14 | approved |
| T19 — Drivers, goals and objectives (01a20cde-0f97-7f74-afd8-7cd74e0990e3) | driver_goal_objective | a/psa | 5 | approved |
| T19 — Stakeholder map (01a20cdd-e71f-7d06-8ca5-701ff6b7d69e) | stakeholder_map | a/psa | 9 | approved |

Every entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A–D mandatory set for a project at phase G.

## Links

| From | Kind | To |
|---|---|---|
| T19 — Drivers, goals and objectives | derivation | T19 — Requirements catalog |
| T19 — Requirements catalog | derivation | T19 — Solution concept |
| T19 — Solution concept | realization | T19 — Data entity catalog |
| T19 — Solution concept | realization | T19 — Business capability map |
| T19 — Stakeholder map | dependency | T19 — Business capability map |
| T19 — Business capability map | realization | T19 — Technology standards |
| T19 — Data entity catalog | realization | T19 — Technology standards |

The edges follow the design's §5: goals derive requirements, requirements derive the 
solution concept, the concept realizes the data entities and the capability map, the 
stakeholder map depends on the capability map, and both the capability map and the data 
entities are realized on the technology standards.

## Document

This output is the published `architecture-artifact` document for T19. The artefact set sits under the Statement of Architecture Work `Statement of Architecture Work — T19 decision forums (2026-11-24)` (01a20ce0-5183-776c-84bd-327f2301b19b), approved by the Architecture Board under the standing delegation; the board decision is `01a20ce0-644d-7340-a696-1af10fa8c61e`.
