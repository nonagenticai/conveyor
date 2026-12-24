---
document_id: "01a2758d-a15e-7140-b80a-b1efd515380e"
version: 1
title: "Solution Concept Diagram — S11 Processes, Steps and SOPs (Phase A)"
project: "S11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:52.599729+00:00"
---

# Solution Concept Diagram — S11 Processes, Steps and SOPs (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S11; tranche 6; retrospective under the standing delegation. The diagram is textual: the record's artefact action carries entries, so the nodes and edges are enumerated rather than drawn.

## Entries

Nine nodes and edges: the process author over the action registry, the process and SOP stores, the pure resolver, the process.step worker executor, the S06 approval park, the run and run_step trace, the frozen revision and event bus, and the S13 and S16 seams that stay outside this project.

## Links

Derives from the requirements and realizes them on one path. The source is `docs/plans/slices/S11-procedures.md` §5.3–§5.5, whose model, resolver and execution subsections are the component map, and `crates/actions/src/process/step.rs`, whose execute_step entry point carries the claim, resolve, invoke and record sequence the diagram shows.

## Document

The diagram is published as an architecture-artifact-instance by the rework factory. It shows the S13 and S16 seams as boundary nodes on purpose: the plan's traps warn that sub-processes need the run tree first and that the prompt audit changes a built publish action, so a reader sees the boundary rather than reconstructing it.
