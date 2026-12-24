---
document_id: "01a27593-ce3b-7411-bf83-ea855b70d395"
version: 1
title: "Project Context Diagram — DESIGN-PUBLISH (retrospective, 2026-11-26)"
project: "DESIGN-PUBLISH"
unit: ""
category: "project-context-diagram"
published_at: "2026-12-14T17:42:51.065989+00:00"
---

# Project Context Diagram — DESIGN-PUBLISH (retrospective, 2026-11-26)

## Context

The work package is DESIGN-PUBLISH's retrospective rework: the project that publishes the SPEC_V2 studio design. Its boundary is the programme record — projects, artefacts, documents, registers, baselines and contracts — together with the published-output index the public site reads. Runtime infrastructure belongs inside the boundary only where that index depends on it.

## Affected organisation

The programme office consumes the closure record and decides the closure gate. The programme architect owns the artefact set under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The public reader is an external actor who reads the live pages and never touches the record. The Architecture Board reviews the artefact set and the delivery contract.

## Affected systems

The record database (PostgreSQL 18, migration 0107 on this lane) holds the projects, artefacts, documents, registers and baselines. The document store (MinIO at minio.example.com:8389) backs published bodies; this box cannot reach it, so the replay base keeps the bodies in the database. The snapshot projection is the read model every receipt measures.
