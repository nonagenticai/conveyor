---
document_id: "01a2758c-cd5d-75e4-a612-f407fb447e4e"
version: 1
title: "Data Entity/Data Component Catalog — T18 The real V2 UI (Phase C)"
project: "T18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:10.442239+00:00"
---

# Data Entity/Data Component Catalog — T18 The real V2 UI (Phase C)

## Metadata

Type catalog; phase C; plateau hld; owner the T18 lane under the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b734-748a-b299-879ea19be681; tranche 4 id 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The catalog records the data entities the UI consumes and the application components it adds; the decisive entry is that T18 adds no migration, table, action or event, so the data architecture is unchanged.

## Entries

Twelve rows: seven entity groups owned by T0–T17 and five component groups in apps/web and the measurement scripts. The entity rows name who owns the writes and which destination reads them; the component rows distinguish what T18 adds (the route registry, screen modules, specs) from what it reuses (the api, auth, state, SSE and shared components). No entity is new in T18, and the architecture rows are read-only from the UI while /design/adm remains a gate. The run and tool rows are the read-model gap the execution room names.

## Links

Derives from docs/plans/T18/architecture-design.md (aggregates, tables and actions), the SPEC_V2 §10.3 data model and §10.4 action registry, and the migration tree that T18 does not extend. Links apps/web/src/app.rs, apps/web/src/screens, apps/web/e2e, scripts/build-v2-coverage.py, docs/evidence/v2-coverage.json and acceptance/programme/T18.toml. The design pack is not a component of the production path.

## Document

The document this catalog sits under is the T18 retrospective pack of 2026-11-24, published by scripts/rework-project.py. It is the Phase C counterpart to the Phase A solution concept: the UI is a client of the registry and the rows, not a second store, and the catalogue shows that the project's data footprint is zero new entities. The dirty evidence is recorded: the coverage record is stale and the run read model does not yet expose the executor kind, binding pin or tool ledger. Project id 01a20c80-b734-748a-b299-879ea19be681.
