---
document_id: "01a27598-94c8-7788-9aa5-6fe8e8708c28"
version: 1
title: "Driver/Goal/Objective Catalog — T6 Development project (Phase A)"
project: "T6"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:49.554181+00:00"
---

# Driver/Goal/Objective Catalog — T6 Development project (Phase A)

## Metadata

Type: driver/goal/objective catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase A, PSA plateau, project T6.

## Entries

Four drivers: one governed record per delivery, gate independence for the implementer, a tested rollback on every deploy, and auto-merge off unless the tenant policy arms it. Each maps to a requirement and a named test.

## Links

Realises the Requirements Catalog: every requirement row names the driver it serves, and the catalogue's objectives are the acceptance the requirement rows are checked against in `development_project.rs`.

## Document

The catalogue records why the development project is a governance capability rather than a CI convenience. A green build is not the claim; the claim is that every step is recorded and that the builder cannot decide the gates that judge it.
