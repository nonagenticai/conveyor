---
document_id: "01a2758b-870b-75fe-8ee4-c456d42f0b31"
version: 1
title: "Data Entity/Data Component Catalog — S09 Documents and integrations (Phase C)"
project: "S09"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:26.282812+00:00"
---

# Data Entity/Data Component Catalog — S09 Documents and integrations (Phase C)

## Metadata

Type catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d2d-71f1-a403-c9abe52c1888; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Twelve rows: the four tables document, repository, project_repository and secret, the ArtifactRef value, the MinIO object key, the purge job, the event outbox, run.external_ref, the app_licence read model, the sealed strata token and the billing source tables. Each names its owner and the one invariant that keeps the boundary intact.

## Links

Derives from 02-DATA-ARCHITECTURE section 2.10 and the slice plan sections 5.2 to 5.7; realizes the Phase C data view; reuses the S03 tenant, trace_link and revision and the S02 event and job primitives. The four-table cap is the plan's own rule.

## Document

The artefact sits under the slice plan and migrations/0013_documents.sql. The snapshot records the migration's existence through the plan but no applied run or catalog read; the entity set is the designed record, and the plan section 7 gate is its verification.
