---
document_id: "01a2757d-8d4e-77d8-81be-9b641c9543b6"
version: 1
title: "Architecture artefact — the principles catalogue (PF-1)"
project: "T9"
unit: "#387"
category: "architecture-artifact"
published_at: "2026-12-14T17:03:55.594851+00:00"
---

# Architecture artefact — T9 TOGAF ADM capability (retrospective, 2026-11-24)

## Metadata

The artefact index covers the seven A–D records this pack publishes for project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d: the Stakeholder Map 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67 (phase a, plateau psa, matrix), the Driver/Goal/Objective Catalog 01a2027e-e784-7a23-9098-ca96a7610047 (a, psa, catalog), the Requirements Catalog 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 (a, psa, catalog), the Solution Concept Diagram 01a2027f-4e4b-72dc-88de-d3ae876995c3 (a, psa, diagram), the Business Capability Map 01a2027f-835a-7682-922b-a5ed89a1c39e (b, hld, diagram), the Data Entity/Data Component Catalog 01a2027f-b71a-753f-adec-3d7c8185de80 (c, hld, catalog) and the Technology Standards Catalog 01a2027f-e9b2-7af9-9758-acc4947a9122 (d, hld, catalog). The owner is the programme architect (conveyor-e2e), the reviewer is the Architecture Board (conveyor-architecture-board, row 01a1f2c0-b22a-7e27-a6cc-1a8e48db327e), the review date is 2026-11-24 and the typing standard is the published artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa.

## Entries

Every catalogue, matrix and diagram is a set of `architecture_artifact_entry` rows carrying axis_a, axis_b, value and position, and the pack's entries follow that schema. The Stakeholder Map has nine influence/interest/engagement cells, the Driver/Goal/Objective Catalog pairs eight drivers D1–D8 with their goals and checkable objectives, the Requirements Catalog states ten requirements R1–R10, the Solution Concept Diagram carries eight components and five edges, the Business Capability Map records ten capabilities with their maturity and evidence, the Data Entity/Data Component Catalog names fourteen record entities and the Technology Standards Catalog fixes ten standards. Each entry names the record id, file path or test that makes it verifiable, so an auditor can read a row without re-deriving its source.

## Links

The seven artefacts form one governing chain rather than a flat set. The Stakeholder Map depends on the Business Capability Map; the Driver/Goal/Objective Catalog derives from the SPEC_V2 §12 row and the gate in the project meta; the Requirements Catalog derives from the drivers and the solution concept realizes it as components and edges; the Business Capability Map and the Data Entity/Data Component Catalog reuse the Preliminary publications — the principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the tailored profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa — while the Technology Standards Catalog depends on the data catalog. Link kinds are limited to derivation, realization, reuse and dependency, and both ends must be artefacts of this pack or the checker refuses the edge as an orphan.

## Document

Each artefact is published as a typed `architecture_artifact` row whose body is the document, approved by the Architecture Board and sitting under the T9 contracts: the live Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2, the live delivery contract 01a20280-25ea-759d-8f96-51980017b97e and the scope baseline 01a20280-71de-7b06-9086-ae0158bfd36f. The published architecture-artefact page 01a1f2dd-3623-701c-b0ba-169d83d7907a carries the project's artefact index from the 2026-11-22 retrospective, and this pack re-issues the same typed set at 2026-11-24. An approved artefact is immutable and a supersede writes version 2; open finding v1-p81-5 on untyped links is carried in the compliance review 01a1f360-3420-73f4-8f42-b636a32c29c1.
