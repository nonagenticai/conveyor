---
document_id: "01a26618-5ef1-703f-b063-1cbbf3aa20bf"
version: 1
title: "Statement of Architecture Work — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T17:59:35.699351+00:00"
---

# Statement of Architecture Work — S07 Requirements, catalogues, revisions, quality scoring, search (retrospective, 2026-11-28)

## Assignment

The programme assigns S07 Requirements, catalogues, revisions, quality scoring, search the retrospective reconstruction of the slice in `docs/plans/slices/S07-requirements-search.md`, under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-4 authorisation.

## Scope

Out of scope: the TOC API and screens and ArchiMate/UML/renders (S08), project CRUD (S05), `bulk` and RM's `promote`/`project-copy` (dropped), and the UI (S12). `outline` and `outline_node` were built by 0007 and dropped by 0011 after S00 measured zero usage, and this project does not recreate them. S07 must not filter in Rust, must not score quality inside the mutation transaction, and must not create a second writer of `trace_link` or a second lifecycle table.

## Responsibilities

The Architecture Board approves this Statement and the delivery contract; the programme architect owns the record and the Phase-G review; the conveyor-approver decides the gates under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Acceptance criteria

the relevance eval set beats the agreed baseline — 3 revisions with a dense sequence, an idempotent seed, both GIN indexes used, relevance targets met, traceability in both directions with 0 cross-tenant rows, quality read-only, and no orphan

## Contract

The delivery contract for S07 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. At the 2026-11-24 snapshot S07 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the consistent Phase-G level is recorded, and the close gate is decided by an appro
