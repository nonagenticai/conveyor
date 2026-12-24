---
document_id: "01a2758e-9aab-7474-8eac-d890093bbe01"
version: 1
title: "Data entity catalog — UI stack"
project: "S01"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:04.795389+00:00"
---

## Metadata

Retrospective catalog artefact for S01, authored 2026-11-26 from ADR 0001's measured table, the slice plan and the rework note. Phase c, plateau hld, kind catalog. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.

## Entries

Nine rows. Metrics 1 to 4 and 8 carry their five-run sets, with metric 1 stating the median and range that decide the stack. Metric 2 is a deterministic bundle size; metric 5 is one CSR run and no SSR run; metric 6 is absent on both stacks; metric 7 is five CSR runs against two SSR runs. Each row pairs the two stack values with the key the number is identified by, so a reader can tell a measured pair from a single value at a glance. The ninth row is ADR 0001 itself, the entity that outlives the spike and the only place these numbers are now held.

## Links

The artefact carries two typed edges: Business capability map — UI stack and Solution concept — UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they tie each measured row to the capability it evidences and the component that produced it.

## Document

Purpose: record the measured table as data, with both stacks' values, the sample size and the key behind each number. Scope: ADR 0001's eight metrics across CSR and SSR, plus the ADR as the surviving entity. The catalogue was reconstructed retrospectively on 2026-11-26; it does not invent a value for a row whose set is incomplete, and it marks the partial and absent rows as the ADR does.
