---
document_id: "01a27590-f75d-76a3-8641-b304a6cbb897"
version: 1
title: "Driver/Goal/Objective Catalog — S06d Interaction Connector Standard (Phase A)"
project: "S06d"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:00.924422+00:00"
---

# Driver/Goal/Objective Catalog — S06d Interaction Connector Standard (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06d; tranche 8; retrospective under the standing delegation. The drivers are read from the slice plan's §3 decisions and the traps in §6, not invented for the rework.

## Entries

Five driver/goal/objective rows: one standard instead of three bespoke connectors, config as data, a machine floor that cannot be granted, first response deciding the gate, and thin adapters over a shared core. Each row names the measure the tree or a suite proves, and the owner accountable for holding it.

## Links

Derives from the slice plan sections §2 and §3; each objective is realized by a requirement in the Requirements Catalog, and the measurement column names the observable that carries it. The D3 row is the plan's decision 3, and D4 is decision 5's terminal `expired` edge.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It records why the connector standard exists at all: without it each new interaction app would rebuild parsing, identity, grants, retries and delivery state, which is precisely the cost S06d removes.
