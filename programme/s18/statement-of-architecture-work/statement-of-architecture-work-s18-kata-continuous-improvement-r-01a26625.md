---
document_id: "01a26625-2a8c-767f-8d3b-0df2c03d58e0"
version: 1
title: "Statement of Architecture Work — S18 Kata continuous improvement (retrospective, 2026-11-28)"
project: "S18"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:05:28.198450+00:00"
---

# Statement of Architecture Work — S18 Kata continuous improvement (retrospective, Phase G)

## Assignment

Assign S18 the kata loop's measuring instrument: the conveyor arm starts one conveyor run per benchmark instance through the public action surface, waits for the terminal state and takes the patch from the run's output; the run pins subject_kind and its version id; two runs are compared with S17's exact McNemar; and the improvement job records keep, revert or inconclusive with the delta. The statement is retrospective — it records the assignment the plan set and the state the 2026-11-28 snapshot carries.

## Scope

In scope are the conveyor arm producer, the version pinning, benchmark_runs.trend behind benchmarks:read, benchmark.improvement.run, the baseline and regression semantics, and screen 14's declared data contract. Out of scope are a new agent runtime or second model loop, automatic code changes, any new table or event, and a second benchmark driver. The trend is computed from stored benchmark_run and benchmark_case rows; nothing is rolled up into a table.

## Responsibilities

The programme architect authors the retrospective set; the Architecture Board reviews the Phase A–D artefacts and this statement; the SRO is accountable for the kata improvement capability and the tranche outcome; the kata coach or improvement procedure author chooses the candidate and reads the comparison. S15 owns capability_agent and readiness, S17 owns the run, compare, promote, arms and reaper, and S12 owns screen 14. The pack's author is not the accepting role.

## Acceptance criteria

The gate is the plan's §7 sequence: cargo test -p conveyor-api --test benchmark_arm proves the arm refuses before S13/S15 data exists and runs when it does; cargo test -p conveyor-api --test benchmark_trend proves two versions of one subject compare with an exact McNemar delta; cargo test -p conveyor-server --test benchmark_improvement proves the job performs the same calls a person does; the OpenAPI lock, the workspace suite and clippy close it. The end-to-end proof is one real katas-tenant iteration on issue #12.

## Contract

The contract commits to one measurement path: every run is started, read and compared through benchmark_runs.start, benchmark_runs.get and benchmark_runs.compare, and the producer may not read benchmark_instance, write a case verdict, or run an instance in a tenant other than the run's. It commits to the trend as a query, an explicit promote per suite, and a regression flag that records rather than reverts. S17's benchmark.reap owns the stale case, so a dead job never holds a run.
