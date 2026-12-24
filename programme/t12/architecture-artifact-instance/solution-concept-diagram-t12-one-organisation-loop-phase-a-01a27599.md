---
document_id: "01a27599-77a2-7032-b2b0-6060ae330950"
version: 1
title: "Solution Concept Diagram — T12 One organisation loop (Phase A)"
project: "T12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:56.311444+00:00"
---

# Solution Concept Diagram — T12 One organisation loop (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect; reviewer the Architecture Board; review date 2026-11-28; project T12; tranche 13. The edges are the design's solution-concept catalogue, one ordered scenario per edge.

## Entries

Six edges. A tenant request becomes a project and decomposes into a charter approval and a `wbs_node`. A `wbs_node` or card is assigned, bound and executed through `job_binding`, `run` and `runner_artefact` or `inference_call`. An interruption becomes a coach card and escalates to a kata. A kata proposes a development project and a deploy. A deploy failure opens an incident card and promotes a lesson. Every transition is recorded in `audit_event`.

## Links

Realises the Requirements Catalog's R1 and R2. It is realised by the Business Capability Map and depends on the Data Entity/Data Component Catalog, which names each row the edges join.

## Document

Source: `docs/plans/inception/T12/02-architecture-design.md` § 'Solution concept — catalogue of edges', read at main@e9628d61a. No edge is added; each is the design's row in the create action's entry schema.
