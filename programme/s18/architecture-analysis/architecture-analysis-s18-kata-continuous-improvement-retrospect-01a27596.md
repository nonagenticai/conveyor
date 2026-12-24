---
document_id: "01a27596-a3fa-76ea-b420-9670f2937eaa"
version: 1
title: "Architecture Analysis — S18 Kata continuous improvement (retrospective, 2026-11-28)"
project: "S18"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:40:35.183830+00:00"
---

# Architecture Analysis — S18 Kata continuous improvement (retrospective, Phase G)

## Current state

At the 2026-11-28 snapshot the benchmark is already one instrument on the conveyor's public surface: S17 stores benchmark_run and benchmark_case and offers start, get, compare and promote, while S18 adds the conveyor arm's producer, benchmark_runs.trend behind benchmarks:read and the durable job benchmark.improvement.run. The project row is active and measured built in tranche 9; the lifecycle record is what the 3 P1 packages and `wbs_absent` say is missing.

## Options considered

Three options were weighed. A second benchmark driver or a private executor was refused because it would measure a second implementation of the conveyor rather than the product. A roll-up table for the trend was refused because it would drift from the raw rows; the trend is a query. A job with its own state machine was refused because S17's benchmark.reap owns staleness and the run keeps its own lifecycle. The chosen design keeps one action surface, one statistical path and one promoted baseline per suite.

## Risks

The comparison is only as good as its pairing: the same 50 instances, suite hashes, grader and prompt/oracle pair, with a non-comparable run refused rather than averaged. The plan records that two byte-identical baselines can differ by four instances, so a small delta is not evidence. A run without a pinned subject measures nothing, and a wedged job must not hold a run; crates/api/tests/benchmark_trend.rs and apps/server/tests/benchmark_improvement.rs exercise the trend and the job.

## Dependency map

S13 supplies agent.run, the bounded internal loop that takes the resolved capability_agent in the step input; S15 supplies capability, capability_agent and the readiness check that refuses an unusable binding before a run; S17 supplies the run and case rows, the driver, compare, promote, the arms and the reaper. None is optional: without S17 there is no measurement, and without S13 and S15 the arm has nothing to invoke. The linked issue #12 is open and carries the live kata proof.
