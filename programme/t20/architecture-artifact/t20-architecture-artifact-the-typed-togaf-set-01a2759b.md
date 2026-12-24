---
document_id: "01a2759b-5a07-7544-a4e6-7646f30c550e"
version: 1
title: "T20 — Architecture artifact (the typed TOGAF set)"
project: "T20"
unit: "T20"
category: "architecture-artifact"
published_at: "2026-12-14T17:46:47.966049+00:00"
---

# Architecture artefact — T20 org charts and the chain of command

The typed TOGAF artefact set for T20: seven artefacts, their links, the published
document and the Statement of Architecture Work they sit under.

## Metadata

| Field | Value |
|---|---|
| Project | T20 — Org charts, the chain of command and RACI |
| Artefact type | architecture-artifact (TOGAF, §8.1) |
| Version | 1 |
| Owner | programme-architect |
| Reviewer | Conveyor Architecture Board |
| Review date | 2026-12-07 |
| Phase / plateau | A–F / PSA + HLD |
| Authority | standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3 (published decision output under P0) |

## Entries

| Artefact | Type | Phase / plateau | Entries | Status |
|---|---|---|---|---|
| T20 — Technology standards (01a25034-f203-76fa-bdaf-31380cda2858) | technology_standards | d/hld | 6 | approved |
| T20 — Data entity catalog (01a25034-e2d0-7740-9f2e-85a75831a7a5) | data_entity_catalog | c/hld | 9 | approved |
| T20 — Business capability map (01a25034-d3c5-7b7d-bd0e-b6331fd116b7) | business_capability_map | b/hld | 7 | approved |
| T20 — Solution concept (01a25031-ca55-7cf3-b474-c57522374436) | solution_concept | a/psa | 13 | approved |
| T20 — Requirements catalog (01a25031-a276-7687-b3a0-c0ca52f1de96) | requirements_catalog | a/psa | 17 | approved |
| T20 — Drivers, goals and objectives (01a25031-4050-7675-8617-fde9cf974863) | driver_goal_objective | a/psa | 12 | approved |
| T20 — Stakeholder map (01a25031-00d1-7a2b-8ad4-4703fd7156c5) | stakeholder_map | a/psa | 9 | approved |

Every entry is a row in `architecture_artifact_entry`; the seven types are the standard's phase A–D mandatory set for a project at phase G.

## Links

| From | Kind | To |
|---|---|---|
| T20 — Drivers, goals and objectives | derivation | T20 — Requirements catalog |
| T20 — Requirements catalog | derivation | T20 — Solution concept |
| T20 — Solution concept | realization | T20 — Data entity catalog |
| T20 — Solution concept | realization | T20 — Business capability map |
| T20 — Stakeholder map | dependency | T20 — Business capability map |
| T20 — Business capability map | realization | T20 — Technology standards |
| T20 — Data entity catalog | realization | T20 — Technology standards |

The edges follow the design's Artefact links section: the objectives derive the
requirements, the requirements derive the solution concept, the concept realizes the
data entities and the capability map, the stakeholder map depends on the capability map,
and both the capability map and the data entities are realized on the technology standards.

## Document

This output is the published `architecture-artifact` document for T20. The artefact set sits under the Statement of Architecture Work `Statement of Architecture Work — T20 org charts and the chain of command (2026-12-07)` (01a25037-4b8c-7bbf-894f-a9a2f92bd3e3), approved by the Architecture Board under the standing delegation; the board decision is `01a25037-58f9-7000-9aab-3c25967bc344`.
