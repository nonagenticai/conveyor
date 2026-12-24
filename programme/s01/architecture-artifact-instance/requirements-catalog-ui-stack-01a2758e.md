---
document_id: "01a2758e-91d2-76c4-9088-761af8968413"
version: 1
title: "Requirements catalog — UI stack"
project: "S01"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:03.847550+00:00"
---

## Metadata

Retrospective catalog artefact for S01, authored 2026-11-26 from plan §7, ADR 0001 and the rework note. Phase a, plateau psa, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.

## Entries

Nine requirements. R1 is the decision row: interaction TTI at median n=5, where CSR is 310 ms faster than SSR and the ranges do not overlap. R2 and R3 cover the bundle and the 500-card first render, where SSR's 1,444 ms first paint is real but does not survive hydration. R4 records a threshold both stacks missed, symmetrically. R5 and R6 are the partial sets the record carries as partial. R7 is context rather than a decision input, and R8 records auth as a pass on both stacks with the CSR SSE shim counted as work. R9 keeps the ADR and deletes the spike.

## Links

The artefact carries one typed edge: Driver/goal/objective — UI stack as derivation. The edge names another artefact this pack creates, so the set has no orphan, and it traces each requirement back to the goal it serves; no requirement is added beyond the plan's protocol and the ADR's measured table.

## Document

Purpose: state the measurement requirements the spike had to meet, each with the recorded value and the protocol behind it. Scope: the eight metrics of plan §7, the decision rule and the durable-artefact requirement. The catalogue was reconstructed retrospectively on 2026-11-26; the acceptance lines quote the ADR and deliberately show the rows whose sets are incomplete rather than smoothing them.
