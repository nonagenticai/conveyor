---
document_id: "01a27594-e497-75fd-8a0d-754eee11d3f5"
version: 1
title: "Data Entity/Data Component Catalog — S06 Control Plane (Phase C)"
project: "S06"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:14.622554+00:00"
---

# Data Entity/Data Component Catalog — S06 Control Plane (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2a-7007-bcd8-29bb24f36b54; tranche 5; retrospective under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.

## Entries

Fourteen rows: the six control-plane tables of plan §2.6 (with audience and audience_member explicitly PENDING-S0), the S03 card claim columns, run, approval, approval_decision and andon_state, the S02 job/schedule rows, the event outbox and the delivery.send job.

## Links

Derives from the slice plan §5–§7 and the data architecture's §2.6; realizes the Phase C data view; reuses the S03 tenancy and `_tx` conventions and the S02 event and job primitives.

## Document

The artefact sits under the slice plan and `migrations/0005_control_plane.sql`; the schema is the entity record and the plan §7 gate is its verification, which the snapshot does not record as run.
