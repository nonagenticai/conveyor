---
document_id: "01a27591-2041-7412-9ac9-942b7de50ac9"
version: 1
title: "Data Entity/Data Component Catalog — S06d Interaction Connector Standard (Phase C)"
project: "S06d"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:07.659180+00:00"
---

# Data Entity/Data Component Catalog — S06d Interaction Connector Standard (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06d; tranche 8; retrospective under the standing delegation. The entities are the tables migration 0038 adds and the rows the inbound, dispatch and close paths write or read.

## Entries

Seven entities and components: the binding, the grant matrix, the dispatch row, the delivery state, the service identity, the sealed secret names and the migration itself. Each names its writer and the rule that keeps it tenant-scoped; the dispatch row records that its primary key, not a scan, is the idempotency guard.

## Links

Depends on the Technology Standards Catalog for storage and secret rules and on the Business Capability Map for the capability each entity serves. The source is `migrations/0038_s06d_connector_standard.sql` and `crates/store/src/interaction.rs`, where the dispatch and delivery writers live.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view of the standard: the rows an operator or auditor would read after an approval was multicast and closed, and the module that writes each one.
