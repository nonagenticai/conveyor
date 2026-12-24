---
document_id: "01a2758e-9160-7289-a078-22ab6caaf0fb"
version: 1
title: "Solution concept — UI stack"
project: "S01"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:53.548780+00:00"
---

## Metadata

Retrospective diagram artefact for S01, authored 2026-11-26 from the slice plan, ADR 0001 and the rework note. Phase a, plateau psa, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.

## Entries

Seven rows: six components and one edge. The fixture is a single DB-free axum server; the shared tree is the same Rust components compiled into both packages, so the measurement compares stacks and not implementations. CSR and SSR are separate packages on separate ports, each served from its own built output. The harness is Playwright with CDP throttling, and Lighthouse is supplementary. ADR 0001 survives the spike, and the edge names the three metrics whose sets are incomplete.

## Links

The artefact carries one typed edge: Requirements catalog — UI stack as realization. The edge names another artefact this pack creates, so the set has no orphan, and it records which components realise the measurement requirements; the diagram claims no component beyond the spike's own deliverables.

## Document

Purpose: show how one fixture and one component tree produced two measured stacks, and which artefact survives. Scope: the fixture, the shared tree, the CSR and SSR packages, the harness, ADR 0001 and the unrecoverable metric set. It was drawn retrospectively on 2026-11-26 from the plan and the ADR, not from a design session, and it records the spike as deleted rather than as available to re-run.
