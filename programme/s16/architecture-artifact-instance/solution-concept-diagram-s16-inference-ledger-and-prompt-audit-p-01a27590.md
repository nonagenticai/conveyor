---
document_id: "01a27590-793f-72d7-b81a-7a1dea13dcc9"
version: 1
title: "Solution Concept Diagram — S16 Inference Ledger and Prompt Audit (Phase A)"
project: "S16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:40.746700+00:00"
---

# Solution Concept Diagram — S16 Inference Ledger and Prompt Audit (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S16; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

The concept has one seam. Every external call passes `invoke_external` in the engine, which records the call's row inside the same transaction, then returns the response whether or not the record succeeded. The audit is a procedure with one bounded model call that reads the prompt surfaces and writes findings, and the publish path refuses a high finding unless the author acknowledges it.

## Links

Realizes the Requirements Catalog; depends on the Business Capability Map and the Data Entity catalog for its two halves; reuses the engine seam and the action declaration pattern the platform already ships. The diagram is described in prose rather than as an image because the artefact store carries text bodies and a binary would be a second, unchecked source.

## Document

The concept deliberately has no second path: a handler that wrote its own ledger row would make the fact exist twice. The diagram therefore shows one writer, one table family and one reader, and the audit derives its findings from the same rows the ledger writes rather than from a parallel capture.
