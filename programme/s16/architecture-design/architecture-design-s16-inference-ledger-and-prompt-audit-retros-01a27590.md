---
document_id: "01a27590-bf30-75a2-9811-495eb2e8ccce"
version: 1
title: "Architecture Design — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)"
project: "S16"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:37:53.094022+00:00"
---

# Architecture Design — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)

## Context and boundary

The design puts the ledger at the engine's single seam so every model call is recorded once, by construction rather than by caller discipline. In scope are the three inference tables, the capture at the seam, the bounded audit procedure and the publish gate. Out of scope are provider billing, the model router's own metrics and any dashboard of its own.

## Aggregates, tables and actions

The ledger rows are the aggregate: one row per model call carrying the prompt's identity, the token counts and both prompt-cache classes, tenant-scoped and row-level-secured. The capture is the engine seam; the audit reads the same rows as a bounded procedure grouped by prompt sha; the publish gate refuses a high finding. No action invents a second write path.

## Decisions

One row per call at the seam; both cache classes recorded in three states plus unknown; the prompt sha is the identity that ties cost to the prompt version; and a high prompt-audit finding blocks the publish. The retrospective review records the live-router rehearsal as deferred, not met.

## Acceptance

The manifest's seventeen checks accept the design: the three tables, the engine seam as the only capture, the bounded audit and its grouping, the cost query, the closure set and the artefact standard. `crates/actions/tests/inference_capture.rs`, the live suite and `crates/store/tests/inference_cache.rs` are the executing half.

## Architecture artefacts

The seven Phase A–D artefacts sit in the pack and the record: the Stakeholder Map, the Driver/Goal/Objective Catalog, the Requirements Catalog and the Solution Concept Diagram at Phase A; the Business Capability Map at Phase B; the Data Entity/Data Component Catalog at Phase C; and the Technology Standards Catalog at Phase D. The Architecture Artefact Index documents their titles and edges.
