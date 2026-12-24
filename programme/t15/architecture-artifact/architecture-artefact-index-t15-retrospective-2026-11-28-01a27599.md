---
document_id: "01a27599-3a19-7753-9887-3c935960aae6"
version: 1
title: "Architecture Artefact Index — T15 (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:43:35.554087+00:00"
---

# Architecture Artefact Index — T15 (retrospective, 2026-11-28)

## Metadata

Type index, version 1, owner the T15 project (#86), reviewer the Architecture Board at the 2026-11-28 retrospective, phase A–D, plateau PSA–HLD, related project T15 in tranche 12. The index names the seven artefacts this pack creates and the order the standard seeds them in.

## Entries

- Stakeholder Map (Phase A, matrix): the six stakeholders and their publication, credential, ceiling, audit, version and tenancy concerns.
- Driver/Goal/Objective Catalog (Phase A, catalog): tenant tools without a platform release, under platform control.
- Requirements Catalog (Phase A, catalog): R-T15-1 to R7 with their carrying actions and merged test binaries.
- Solution Concept Diagram (Phase A, diagram): the nine derivation, dependency, realization and reuse edges from source document to audited call.
- Business Capability Map (Phase B, diagram): the front door, publication governance, binding and ceiling, credential sealing, call and audit, and promotion.
- Data Entity/Data Component Catalog (Phase C, catalog): the tool, toolkit, binding, call, draft, policy and secret rows.
- Technology Standards Catalog (Phase D, catalog): Postgres 18 RLS, one binary, rmcp as a client, openapiv3 parse-or-refuse, approval_policy and the four-rank Effect.

## Links

The index derives from the seven artefacts it names and is the document the close gate reads for the mandatory architecture-artifact category. Each artefact links to another artefact of the pack, so the set is a graph rather than seven orphans.

## Document

The artefacts are created by this pack through architecture.artifacts_create and linked through architecture.artifacts_link at the pinned 2026-11-28 snapshot. The source design is docs/plans/inception/T15/02-architecture-design.md; the delivered route is PR #666.
