---
document_id: "01a2758b-2d91-707e-bbe5-fd7606dd374e"
version: 1
title: "Architecture Design — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:35:07.557924+00:00"
---

# Architecture Design — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Context and boundary

Out of scope: the TOC API and screens and ArchiMate/UML/renders (S08), project CRUD (S05), `bulk` and RM's `promote`/`project-copy` (dropped), and the UI (S12). `outline` and `outline_node` were built by 0007 and dropped by 0011 after S00 measured zero usage, and this project does not recreate them. S07 must not filter in Rust, must not score quality inside the mutation transaction, and must not create a second writer of `trace_link` or a second lifecycle table.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: catalogue_entry, governed_asset, outline and outline_node, pg_trgm indexes, principle_conflict, project_request, quality_evaluation, revision, trace_link. The actions and read projections are the ones the Requirements Catalog scores (Sponsoring group, SRO, Programme architect (conveyor-e2e), Architecture Board, S03 owner, S04 owner), and every write is an action rather than a bespoke route.

## Decisions

- D1 One governed_asset lifecycle for requirements, principles and decisions
- D2 One revision per mutation with a working compare
- D3 An advisory rubric scored on an immutable revision
- D4 Ranked full-text plus trigram search measured against a baseline
- D5 An idempotent catalogue import and a governed project-request intake
- D6 Trace_links.* is the single writer and reads work both ways

## Acceptance

The relevance eval set beats the agreed baseline — 3 revisions with a dense sequence, an idempotent seed, both GIN indexes used, relevance targets met, traceability in both directions with 0 cross-tenant rows, quality read-only, and no orphan. The instrument is `acceptance/programme/S07.toml`; the expected state is `closed`.

## Architecture artefacts

Stakeholder Map — S07 Requirements and search (Phase A); Driver/Goal/Objective Catalog — S07 Requirements and search (Phase A); Requirements Catalog — S07 Requirements and search (Phase A); Solution Concept Diagram — S07 Requirements and search (Phase A); Business Capability Map — S07 Requirements and search (Phase B); Data Entity/Data Component Catalog — S07 Requirements and search (Phase C); Technology Standards Catalog — S07 Requirements and search (Phase D)
