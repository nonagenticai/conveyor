---
document_id: "01a27593-6beb-753f-a4ff-afbffe850297"
version: 1
title: "Data Entity/Data Component Catalog — T2 Decision ladder (Phase C)"
project: "T2"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:16.206611+00:00"
---

## Metadata

Type: data entity/data component catalog. Title: Data Entity/Data Component Catalog — T2 Decision ladder. Version 1. Owner: programme architect (`conveyor-e2e`). Reviewer: the Architecture Board (`conveyor-architecture-board`). Review date: 2026-11-21. Phase C, plateau HLD, related project T2.

## Entries

Ten data components: the five decision tables (`decision`, `decision_option`, `decision_policy`, `decision_policy_refinement`, `laya_inference_config`), the approval and inference ledgers they cite, the draft document, the outbox event and the two tenant-leading indexes. Each row names the owner, the table or index and the one invariant the schema enforces.

## Links

Derives from migration 0046 and the T0 decision tables in 0040_organisation.sql:216–360; realizes the solution concept's components; reuses the approval, document and outbox stores.

## Document

This is Phase C artefact `data_entity_catalog` under the T2 delivery contract; the Phase-D standards catalog fixes the DB, RLS and error conventions it depends on.
