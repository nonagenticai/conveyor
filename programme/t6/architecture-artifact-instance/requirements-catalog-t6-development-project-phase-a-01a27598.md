---
document_id: "01a27598-9768-73d9-bec2-32f5aa69d985"
version: 1
title: "Requirements Catalog — T6 Development project (Phase A)"
project: "T6"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:50.533569+00:00"
---

# Requirements Catalog — T6 Development project (Phase A)

## Metadata

Type: requirements catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase A, PSA plateau, project T6.

## Entries

Six requirements: the step record on one row, a red CI refusing the merge gate, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification against the deployed digest. Each names its test or its evidence.

## Links

Derives the Business Capability Map: the requirements cluster into one capability — governed self-development — and the map records what the capability lets the programme do that a bespoke deploy script could not.

## Document

The catalogue is the trace from the SPEC_V2 T6 gate sentence to the tests. The two rollback tests prove the refuse-and-record behaviour; the live rollback on 2026-11-27 proved the behaviour against a database at a later migration than the binary.
