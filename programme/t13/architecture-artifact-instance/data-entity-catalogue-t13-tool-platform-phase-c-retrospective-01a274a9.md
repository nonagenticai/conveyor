---
document_id: "01a274a9-4eb0-7005-9171-f9d55a8440ec"
version: 1
title: "Data Entity Catalogue — T13 Tool platform (Phase C, retrospective)"
project: "T13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T13:13:23.132512+00:00"
---

# Data entity catalog — T13 tool platform

## Metadata

Retrospective catalog for T13, authored 2026-11-26 from SPEC_V2 §11.1–§11.10, the T13 row in SPEC_V2 §12 and the project transcript. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.

## Entries

Nine entities. Four are created: the tool operation, the immutable toolkit, the tenant-scoped binding and the call ledger. Four are reused rather than rebuilt: the sealed secret, the governed-asset draft, the event and the audit trail, and the MinIO object itself. The destination alias is its own record because it is the anti-SSRF control. Each line names the key that makes the row addressable, and the ledger row is explicitly not action_invocation.

## Links

This artefact carries two typed edges: Business capability map — T13 tool platform and Solution concept — T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: name the stored entities the tool platform creates or reuses and the key each carries. Scope: the four tables, the reused secret, governed-asset, event and audit rows, the alias and the storage object. It was authored retrospectively on 2026-11-26 from SPEC_V2 §11.8 and the tests, so it does not invent a table or a key the record does not carry.
