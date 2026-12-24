---
document_id: "01a27591-a4e1-7353-b4ea-3450774b224c"
version: 1
title: "Technology Standards Catalog — S13 Process Engine (Phase D)"
project: "S13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:30.197438+00:00"
---

# Technology Standards Catalog — S13 Process Engine (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S13; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The standards are the ones the tree and the plan actually use; the catalog is a reading of the workspace and the §5 deliverables, not a wish list.

## Entries

Seven standards: PostgreSQL with row-level security forced; the three sqlx migrations; the Redis Streams care-bus port with its groups and dead-letter stream; the action registry's external-action client for `laya.judge`; the serde_yaml and include_dir catalogue loader; the idempotency key; and the `pg_notify` relay wake whose source remains the event row. Each names the rule that makes it safe and the failure it prevents, so a review can test the rule rather than admire the choice.

## Links

Reuses the Solution Concept Diagram's node set and depends on the Data Entity catalog for the writers each standard governs. The source is the plan's §5.1, §5.7 and §8, the workspace dependency set, and `crates/bus` for the stream shape. The retention of `crates/workflow` is a standard in its own right: it stays the tool-sequence executor and is never called by the process executor's graph planner.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It closes the Phase D view: a reader can see which standards the process engine rests on, which failure each rule prevents, and which build item the standards do not yet cover. The care-bus row records the trap that has already cost sessions elsewhere: a handler that writes Redis-only state loses it on restart, so the envelope is a nudge and the Postgres outcome is the record.
