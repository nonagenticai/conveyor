---
document_id: "01a2758d-275d-7083-aba5-d0455cb7dec0"
version: 1
title: "Data Entity/Data Component Catalog — S06b Agent Interface (Phase C)"
project: "S06b"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:31.117410+00:00"
---

# Data Entity/Data Component Catalog — S06b Agent Interface (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S06b; tranche 6; retrospective under the standing delegation. The entities are the rows the agent path writes or reads; the cache is the one non-database component and is listed because it is on the security path.

## Entries

Six data entities and components: the agent user, the licence cache, the standalone approval, the attributed decision, the invocation audit row and the channel policy. Each names its writer and the module that owns it; the policy row records that S06d made the tool list a stored policy whose default is compiled.

## Links

Depends on the Technology Standards Catalog for the storage and wire standards. The source is `crates/store/src/approval.rs` for the approval writers and `crates/actions/src/channel.rs` for the channel policy; the plan's §5 table is the mapping from requirement to component.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view of the agent interface: the rows an audit would read after an agent task, and the component that writes each one.
