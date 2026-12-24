---
document_id: "01a27599-368f-7491-bf67-4829d7dd65a6"
version: 1
title: "Technology Standards Catalog — T15 Tool authoring and BYO (Phase D)"
project: "T15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:32.195828+00:00"
---

# Technology Standards Catalog — T15 (Phase D)

## Metadata

Type catalog, version 1, owner the T15 project (#86), reviewer the Architecture Board at the 2026-11-28 retrospective, phase D, plateau HLD, related project T15 in tranche 12. The six standards are the storage, runtime, MCP client, OpenAPI parser, approval-policy and effect-rank rules the delivered route follows.

## Entries

The catalog fixes the platform choices the authoring front door must not re-litigate: Postgres 18 with forced RLS, one Rust binary and no new port, rmcp as a client, openapiv3 with parse-or-refuse for 3.1, approval_policy as the only publication gate, and the built four-rank Effect. Each row names its check so a standard is read against a test or a registry, not a preference.

## Links

The catalog is realized by the Data Entity/Data Component Catalog's seven rows and reuses the Solution Concept Diagram's E8 and E9 edges. Its effect-rank row is the standard the Requirements Catalog's R-T15-4 ceiling rule depends on.

## Document

The source is `docs/plans/inception/T15/02-architecture-design.md` § Decisions D6/D6a and § Migration and rollout; the merged proof is PR #666. The no-new-port rule is SPEC_V2 §10.6.
