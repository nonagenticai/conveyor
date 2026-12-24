---
document_id: "01a27599-3a55-7573-84f5-4deddc428aed"
version: 1
title: "Data Entity/Data Component Catalog — T15 Tool authoring and BYO (Phase C)"
project: "T15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:39.860206+00:00"
---

# Data Entity/Data Component Catalog — T15 (Phase C)

## Metadata

Type catalog, version 1, owner the T15 project (#86), reviewer the Architecture Board at the 2026-11-28 retrospective, phase C, plateau HLD, related project T15 in tranche 12. The seven rows are the aggregates and stores the authoring front door writes or reuses.

## Entries

The catalog separates T15's extensions from T13's base: the tool, tool_call and broker tables are reused; the toolkit kind/scope/source columns, the binding scope, the tool_draft CHECK, and the approval-policy approver columns are T15's. The secret store is read by alias only, and the draft is never a published toolkit.

## Links

The catalog depends on the Business Capability Map's binding and audit rows and is realized by the Technology Standards Catalog's RLS and migration rules. Its toolkit and binding rows are the entities the Solution Concept Diagram's E5 and E6 traverse.

## Document

The source is `docs/plans/inception/T15/02-architecture-design.md` § Aggregates, tables and actions and § Migration and rollout; the delivered migration is PR #666. The tenant-scoped storage rule is SPEC_V2 §11.8.
