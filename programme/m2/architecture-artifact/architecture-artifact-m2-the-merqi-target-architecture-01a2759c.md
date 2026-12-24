---
document_id: "01a2759c-7992-726a-8e85-dc66e0439a25"
version: 1
title: "Architecture artifact — M2 the merqi target architecture"
project: "M2"
unit: "M2"
category: "architecture-artifact"
published_at: "2026-12-14T17:48:01.024912+00:00"
---

# Architecture artefact — M2 the merqi target architecture

The typed TOGAF artefact set for M2: the artefact views of the merqi consolidation increment's
target architecture, their recorded links, and the published document they derive from.

## Metadata

| Field | Value |
|---|---|
| Project | M2 — the merqi consolidation increment's target architecture |
| Plan | `docs/plans/merqi/M0/briefs/M2-target-architecture.md` |
| Artefact type | architecture-artifact (TOGAF §8.1) |
| Version | 1 |
| Owner | programme-architect |
| Reviewer | Conveyor Architecture Board |
| Phase / plateau | A–B / PSA |

## Entries

| Artefact | Type | Phase | Entries | Status |
|---|---|---|---|---|
| M2 — Stakeholder map (01a26171-bd78-7465-9a7d-3ee6adcae675) | stakeholder_map | A | 9 | approved |
| M2 — Drivers, goals and objectives (01a26171-c8dc-74c2-b9c9-4262f068335c) | driver_goal_objective | A | 16 | approved |
| M2 — Requirements catalog (01a26171-d450-7f9e-8a48-b726640d38c4) | requirements_catalog | A | 15 | approved |
| M2 — Solution concept (01a26186-9685-7403-97a9-3204ba512eae) | solution_concept | A | 16 | approved |
| M2 — Capability map and coverage partition (01a260fa-6e53-704a-96ce-2d3ef382b150) | business_capability_map | B | 183 | draft |

Every entry is a row in `architecture_artifact_entry`; the set is the increment's target-architecture
artefact views as its own record holds them.

## Links

| From | Kind | To |
|---|---|---|
| M2 — Stakeholder map | dependency | M2 — Drivers, goals and objectives |
| M2 — Drivers, goals and objectives | derivation | M2 — Requirements catalog |
| M2 — Requirements catalog | derivation | M2 — Solution concept |

The recorded approved edges run from the stakeholders' dependency on the drivers, through the
drivers' derivation of the requirements, to the requirements' derivation of the solution concept.
The capability map remains a draft and realizes the solution concept once approved; this document
records the set as it stands rather than the intended edge.

## Document

This output is the published `architecture-artifact` document for M2. It is the document that each
M2 artefact's Document section cites, so the set carries one published source rather than an
absent one.
