---
document_id: "01a27596-7a18-770e-a473-2eaa7230622b"
version: 1
title: "Solution Concept Diagram — S18 Kata Continuous Improvement (Phase A)"
project: "S18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:24.668455+00:00"
---

# Solution Concept Diagram — S18 Kata Continuous Improvement (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S18; tranche 9; retrospective under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. This artefact is authored by the tranche-9 viability rework and does not attest contemporaneous intent.

## Entries

The concept has seven parts. The producer starts one conveyor run per instance through the public action and takes the patch from the run's output; the run row pins the subject; the trend is a query over stored runs and cases; the improvement job starts, waits, compares and records; the baseline is promoted and the regression rule reads McNemar with both controls; screen 14 presents the points and the flags; and S17's reaper owns the stale case. The entries deliberately show the seams the plan's traps defend.

## Links

Realizes the Requirements Catalog; depends on the Business Capability Map and the Data Entity catalog. The source is `docs/plans/slices/S18-kata-improvement.md` §5, whose deliverable list is the component map, and the module list `benchmark` with the read routes and the worker arm. The diagram is textual because the record's artefact action carries entries rather than an image.

## Document

The diagram keeps the measurement outside S18's own runtime: every run is a conveyor run through S13's `agent.run`, started by the same action a person uses, so the arm measures the product rather than a second implementation of it. It is published as an architecture-artifact-instance by the rework factory, and its whole point is that the trend, the baseline and the verdict are rows and calls, while the screen only displays them.
