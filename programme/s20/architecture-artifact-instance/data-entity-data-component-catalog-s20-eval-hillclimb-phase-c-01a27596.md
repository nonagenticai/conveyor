---
document_id: "01a27596-da54-74bb-91f5-966e538ef75c"
version: 1
title: "Data Entity/Data Component Catalog — S20 Eval Hillclimb (Phase C)"
project: "S20"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:52.304945+00:00"
---

# Data Entity/Data Component Catalog — S20 Eval Hillclimb (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect; reviewer the Architecture Board; review date 2026-11-28; project S20; tranche 9; retrospective under the standing delegation. The entities are the `eval_climb` row the migration extends and the round, usage, approval and job rows the climb's actions write or read.

## Entries

Seven entities and components: the climb state, its narrative_md column in 0029, the round columns on eval_runs, the usage rows the spend is summed from, the two approval gates, the eval.regrade job and the eval_version that scopes a regrade. Each names its writer and the rule that keeps it honest; the spend entry records that no counter is maintained.

## Links

Depends on the Technology Standards Catalog for the storage and job rules and on the Business Capability Map for the capability each entity serves. The source is `migrations/0029_s20_eval_climb_report.sql`, the plan's §5 column list, and `crates/store/src/eval/climb.rs`, where the round and state writers live.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view of the climb: the rows an auditor would read after a round was kept or reverted, and the module that writes each one.
