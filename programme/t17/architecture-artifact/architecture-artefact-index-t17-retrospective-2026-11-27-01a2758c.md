---
document_id: "01a2758c-7058-771a-9deb-4659c8a8878a"
version: 1
title: "Architecture Artefact Index — T17 (retrospective, 2026-11-27)"
project: "T17"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:35:00.364555+00:00"
---

# Architecture Artefact Index — T17 (retrospective, 2026-11-27)

## Metadata

The artefact set for T17 is the seven mandatory Phase A–D artefacts on the delivery track: the Stakeholder Map, Driver/Goal/Objective Catalog, Requirements Catalog and Solution Concept Diagram at phase A; the Business Capability Map at phase B; the Data Entity/Data Component Catalog at phase C; and the Technology Standards Catalog at phase D. All seven are authored under the 2026-11-27 retrospective rework for project 01a1d039-0d38-7db1-b685-d76bd4cebf47 (track v2), tranche 5, under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. T17 stays active after this rework; its manifest expects active, and the tranche review decides the final closure.

## Entries

The index names each artefact and its role: the stakeholder map fixes who decides and who is consulted; the driver/goal catalogue fixes the six decisions and six goals that bound the authoring lifecycle; the requirements catalogue carries ten executable requirements; the solution concept shows the intake-draft-review-publish-refuse-read-prove path; the capability map records six built capabilities; the data catalogue records the two authoring tables and the reused target tables; the technology catalogue names Rust, the registry, RLS, the state machine and the review gate.

## Links

Each artefact links to another artefact of this pack, so the set has no orphan: the stakeholder map depends on the capability map, the driver catalogue derives the requirements catalogue, the requirements realise the solution concept, and the capability, data and technology catalogues form the dependency chain back to the stakeholder map. These are the same edges the factory writes through architecture.artifacts_link.

## Document

This index is itself an architecture-artifact document, composed and published in the architecture-artifact category. It carries the retrospective provenance: T17's implementation landed on main through PRs #632, #659 and #687 (merges c29c7f52d, 38334552e, ca392a97d), and docs/evidence/v2-coverage.md reports actions:authoring = exists; the record carried no lifecycle set; this rework authored the seven artefacts, the charter, the Statement of Architecture Work, the delivery contract and the Phase-G review so the active state rests on evidence rather than on a status claim. The index does not attest contemporaneous intent.
