---
document_id: "01a2758e-65bf-7621-98ff-0235281ee660"
version: 1
title: "Data Entity/Data Component Catalog — T19F Decision-Forum Governance (Phase C)"
project: "T19F"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:05.797350+00:00"
---

# Data Entity/Data Component Catalog — T19F Decision-Forum Governance (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project T19F; tranche 6; retrospective under the standing delegation. The entities are the rows the two bindings write; no new table is introduced, which is itself the design's commitment.

## Entries

Six data entities and components: the versioned meeting type, the authoring asset's published link, the body and cadence bindings, the approval and decision rows, and the meeting instance. Each names its writer; the constraints column records the checks the migration adds and the one rule (uq_meeting_live) it leaves alone.

## Links

Depends on the Technology Standards Catalog for the migration and locking standards. The source is `docs/plans/T19F-meeting-bindings.md` §6 (data model) and `migrations/0073_meeting_bindings.sql`; the migration is additive only, which the catalog records.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view: the columns the bindings add and the rows a board sitting or a cadence materialisation leaves behind, without a second store.
