---
document_id: "01a27599-851d-75e5-b696-6e5db51cd421"
version: 1
title: "Data Entity/Data Component Catalog — T12 One organisation loop (Phase C)"
project: "T12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:56.397071+00:00"
---

# Data Entity/Data Component Catalog — T12 One organisation loop (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect; reviewer the Architecture Board; review date 2026-11-28; project T12; tranche 13. Every row is an owning slice's table; T12 creates none of them.

## Entries

Eight data components. The plan spine carries `project`, `wbs_node`, `project_baseline` and the benefit rows. The organisation tables carry the job catalogue, the job binding and the decision shape. The core domain carries `card`, `run`, `approval` and `audit_event`. The runner carries `runner_run` and `runner_artefact`. The call ledger carries `inference_call`, from which spend is summed. The benefit tables carry the profile, the transition and the measurements. `trace_link` joins them. The architecture tables carry the artefact and the contract that the capability clause reads.

## Links

Depends on the Business Capability Map, which names each component's owner, and on the Technology Standards Catalog, which names the store and the access layer. It is depended on by the Solution Concept Diagram, whose edges are these rows.

## Document

Sources are the migrations named in each entry and `docs/plans/inception/T12/01-inception-analysis.md` § 'Current state', read at main@e9628d61a. The catalog is a read map; it asserts no row T12 writes.
