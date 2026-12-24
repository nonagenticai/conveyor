---
document_id: "01a274a8-e9aa-7732-b022-a1dd3ca6defe"
version: 1
title: "Solution Concept Diagram — T13 Tool platform (Phase A, retrospective)"
project: "T13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T13:12:54.477932+00:00"
---

# Solution concept — T13 tool platform

## Metadata

Retrospective diagram for T13, authored 2026-11-26 from SPEC_V2 §11.1–§11.10, the T13 row in SPEC_V2 §12 and the project transcript. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.

## Entries

Thirteen rows: nine components and four edges. The broker is one seven-step path with refusal before egress. The four tables hold the operation, the immutable bundle, the tenant-scoped binding and the ledger. Credential profiles put sealed secrets behind aliases; the adapter owns every tenant-prefixed key; the alias registry keeps the destination out of the caller's hands; verify-then-judge makes a write carry its read-back. The four edges record the path from authority to evidence, with a refusal at each step rather than a silent repair.

## Links

This artefact carries one typed edge: Requirements catalog — T13 tool platform as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: show the components and edges that turn a bound call into one governed destination call and one ledger row. Scope: the broker, the tables, credentials, the alias registry, the adapter and the write verification. It was drawn retrospectively on 2026-11-26 from the build order in SPEC_V2 §11.3 and the tests, not from a design session held before the work.
