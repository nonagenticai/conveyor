---
document_id: "01a27593-69c9-7616-9777-9ec8f4dcf691"
version: 1
title: "Solution Concept Diagram — T2 Decision ladder (Phase A)"
project: "T2"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:09.580178+00:00"
---

## Metadata

Type: solution concept diagram. Title: Solution Concept Diagram — T2 Decision ladder. Version 1. Owner: programme architect (`conveyor-e2e`). Reviewer: the Architecture Board (`conveyor-architecture-board`). Review date: 2026-11-21. Phase A, plateau PSA, related project T2.

## Entries

The diagram carries fourteen components and five edges. The ladder row, the policy, the refinement, the option table and the laya config are the data; `ladder.record`, `ladder.evaluate`, `ladder.apply_draft`, `refinements.publish`, `documents.compose` and `documents.update` are the write paths; approval, `inference_call` and `decision.changed` are the surrounding primitives. The two open edges are drawn explicitly: `documents.compose` to card (v1-t2-1) and a human record to an approval without gate identity (v1-t2-6).

## Links

Derives from SPEC_V2 §7.1–§7.5 and the T2 row of §12; realizes the requirements catalog; reuses the T0 decision tables, the approval primitive, the document store and the outbox.

## Document

This is Phase A artefact `solution_concept` under the T2 delivery contract; the Phase-C data catalog expands each row and the Phase-D standards catalog fixes each rule.
