---
document_id: "01a2758c-cc1b-724e-bcf9-2ee3f608c9db"
version: 1
title: "Architecture Artefact Index — T7 (retrospective, 2026-11-27)"
project: "T7"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:35:14.956586+00:00"
---

# Architecture Artefact Index — T7 (retrospective, 2026-11-27)

## Metadata

The artefact set for T7 is the seven mandatory Phase A–D artefacts on the delivery track: the Stakeholder Map, Driver/Goal/Objective Catalog, Requirements Catalog and Solution Concept Diagram at phase A; the Business Capability Map at phase B; the Data Entity/Data Component Catalog at phase C; and the Technology Standards Catalog at phase D. All seven are authored under the 2026-11-27 retrospective rework for project 01a1d039-0d34-7f89-a0be-f3de3c9f540e (track v2), tranche 5, under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. T7 closes after this rework.

## Entries

The index names each artefact and its role: the stakeholder map fixes who decides and who is consulted; the driver/goal catalogue fixes the six decisions and six goals that bound the incident lifecycle; the requirements catalogue carries ten executable requirements; the solution concept shows detect-triage-mitigate-gate-postmortem-resolve; the capability map records six built capabilities; the data catalogue records the incident card, the approval and decision rows, the dry-run invocation, the postmortem asset and the kata run; the technology catalogue names the k8s client, the policy, the dry run and the dual control.

## Links

Each artefact links to another artefact of this pack, so the set has no orphan: the stakeholder map depends on the capability map, the driver catalogue derives the requirements catalogue, the requirements realise the solution concept, and the capability, data and technology catalogues form the dependency chain back to the stakeholder map.

## Document

This index is itself an architecture-artifact document. It carries the retrospective provenance: the operations delivery landed through PR #438 and the /operations console through #434; docs/evidence/record/evidence/T7-acceptance.md records 31 tests passing on 2026-11-24; and the two P1 findings v1-w1b-4 and v1-w3a-5 were fixed at ca155fada with the dual-control/dry-run gate and the zero-write mitigation. The record carried no lifecycle set; this rework authored it so the close rests on evidence.
