---
document_id: "01a27596-a425-7112-8075-f2b6ba4a81f3"
version: 1
title: "Architecture Design — S18 Kata continuous improvement (retrospective, 2026-11-28)"
project: "S18"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:40:37.226346+00:00"
---

# Architecture Design — S18 Kata continuous improvement (retrospective, Phase G)

## Context and boundary

The design keeps the measurement outside S18's runtime: every benchmark run is a conveyor run started through the action a person uses, with the patch taken from the run's output. In scope are the producer, the subject pinning, benchmark_runs.trend, benchmark.improvement.run, the baseline and regression semantics, and screen 14's declared data contract. Out of scope are a model loop, a private executor, a new table or event, and a second benchmark driver.

## Aggregates, tables and actions

S17's benchmark_run and benchmark_case remain the aggregate; a run pins subject_kind and the capability_agent or procedure id, and S17's CHECK refuses a suite subject with arm conveyor. S18 adds no table. The two new actions are benchmark_runs.trend and benchmark.improvement.run, reusing benchmark_runs.start, benchmark_runs.get, benchmark_runs.compare and benchmark_runs.promote; the job records keep, revert or inconclusive with the McNemar delta on an existing queue row.

## Decisions

The plan's §9 closes four decisions: the improvement loop is a consumer of the action registry with no private store or privileged path; the baseline is per suite and promoted explicitly, never because a newer run arrived; the trend is a query, not a table; and a trend point is only a run of the same suite and arm. A regression is McNemar p < 0.05 with a negative delta and both runs control_ok=true; the flag is recorded and the revert stays a decision.

## Acceptance

The plan's §7 gate names three targets: cargo test -p conveyor-api --test benchmark_arm, cargo test -p conveyor-api --test benchmark_trend and cargo test -p conveyor-server --test benchmark_improvement, plus the --print-openapi --check-lock command, the workspace suite and clippy. Re-measured 2026-11-28, the suites sit at crates/api/tests/benchmark_arm.rs, crates/api/tests/benchmark_trend.rs and apps/server/tests/benchmark_improvement.rs, and the web contract at apps/web/e2e/improvement.spec.ts.

## Architecture artefacts

The seven mandatory Phase A–D artefacts are the pack's architecture-artifact rows: the Stakeholder Map, the Driver/Goal/Objective Catalog, the Requirements Catalog and the Solution Concept Diagram at phase A; the Business Capability Map at phase B; the Data Entity/Data Component Catalog at phase C; and the Technology Standards Catalog at phase D. The Architecture Artefact Index document carries their titles, order and link kinds, so the set can be read without reopening the plan.
