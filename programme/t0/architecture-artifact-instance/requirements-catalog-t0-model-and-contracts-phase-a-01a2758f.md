---
document_id: "01a2758f-37ae-7675-9e31-63d31777ee84"
version: 1
title: "Requirements Catalog — T0 Model and contracts (Phase A)"
project: "T0"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:36.805139+00:00"
---

## Metadata

Retrospective catalog artefact for T0, authored 2026-11-26 from the snapshot and the rework note. Phase a, plateau psa, kind catalog. The approved row it re-versions is 01a20211-c0b6-7ec0-8104-90a52f26d58d, whose document is 01a20211-d85f-746e-9df3-7f3aceac6820, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.

## Entries

The catalog carries eight requirements, each with its acceptance carrier. R1 owns the organisation spine; R2 makes the release immutable and pinned; R3 refuses a stale binding with 409 job_binding_stale; R4 applies one record per fact; R5 puts two live executor kinds behind one contract and proves a third registers without editing the run path; R6 pins the served action contracts; R7 fails closed on missing configuration; R8 keeps policy values in versioned tenant rows. The eight together restate the §12 T0 gate as requirements.

## Links

The artefact carries one typed edge: Driver/Goal/Objective Catalog — T0 Model and contracts (Phase A) as derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edge traces each requirement to the goal it serves.

## Document

Purpose: state what the model and its contracts must meet so the seven artefacts and the delivery record can be checked against one list. Scope: organisation, immutability, ownership, executor extension and action-contract requirements. Each row names its acceptance carrier, so an auditor reads the requirement and the code or test that answers it without a second interpretation.
