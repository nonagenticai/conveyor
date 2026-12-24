---
document_id: "01a27596-4614-77f8-93ed-d8668c6e0ccb"
version: 1
title: "Solution Concept Diagram — S19 Eval Builder (Phase A)"
project: "S19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:07.314603+00:00"
---

# Solution Concept Diagram — S19 Eval Builder (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S19; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

The concept has seven parts. An eval owns a frozen version; sign-offs are approval rows that gate a run; `eval.case.run` builds the subject input from the case's input alone and invokes through the engine; four jobs run and finalise the work; four grader kinds score it, and the two model graders call `completions.create` with structured output; the report and export read raw rows; and the audit reads the instrument itself. The entries deliberately show the seams the plan's traps defend.

## Links

Realizes the Requirements Catalog; depends on the Business Capability Map and the Data Entity catalog. The source is `docs/plans/slices/S19-eval-builder.md` §5, whose deliverable table is the component map, and the module list `crates/domain/src/eval`, `crates/store/src/eval` and `crates/actions/src/eval`. The diagram is textual because the record's artefact action carries entries rather than an image.

## Document

The diagram keeps the model call outside S19: the runner invokes a registered action and never reconstructs a request, which the plan names as the method's reimplementation failure. It is published as an architecture-artifact-instance by the rework factory, and its whole point is that the rows, the sign-offs and the jobs are the product, while the files are only an export.
