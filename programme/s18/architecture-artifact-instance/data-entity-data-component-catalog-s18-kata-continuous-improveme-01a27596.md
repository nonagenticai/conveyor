---
document_id: "01a27596-7ccb-7594-bfe7-5ccffcb91d9c"
version: 1
title: "Data Entity/Data Component Catalog — S18 Kata Continuous Improvement (Phase C)"
project: "S18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:25.109419+00:00"
---

# Data Entity/Data Component Catalog — S18 Kata Continuous Improvement (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S18; tranche 9; retrospective under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. This artefact is authored by the tranche-9 viability rework and does not attest contemporaneous intent.

## Entries

Six entity groups and action components, with no new table. S17's `benchmark_run` and `benchmark_case` store the measurement; the subject columns `subject_kind`, `capability_agent_id` and `procedure_id` pin the version; `benchmark_runs.trend` is a read model over those rows; the improvement job is a row on S06's existing queue with a keep, revert or inconclusive verdict; screen 14 reads the trend; and the action surface gains `benchmark_runs.trend` and `benchmark.improvement.run` while reusing S17's start, get, compare and promote.

## Links

Derives from the Business Capability Map; realizes all five capabilities; depends on the Technology Standards catalog for the RLS, pinning and lock rules. The source is `docs/plans/slices/S18-kata-improvement.md` §2, §5 and §9 plus S17's slice for the stored rows. `adds_tables` is empty in the plan's frontmatter, which is why the trend is a query and the job is a queue row rather than a schema of its own.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. The choices are the architecture: a run names the version that produced it, the trend is recomputed from raw rows so it cannot drift, and the job's verdict is a record a person can read, not a mutation of the run's lifecycle.
