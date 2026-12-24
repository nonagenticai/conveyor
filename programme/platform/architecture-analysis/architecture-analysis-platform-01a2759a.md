---
document_id: "01a2759a-25e6-760f-9602-21d141ee92a3"
version: 1
title: "Architecture Analysis — PLATFORM"
project: "PLATFORM"
unit: "PLATFORM"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:23.243334+00:00"
---

# Architecture Analysis — PLATFORM

## Current state

The audit of 2026-11-10 at conveyor `0ace3ee` found the installed hooks dispatch Python/Node checks and no Rust commands, a ten-member workspace pinned to Rust 1.99.0, and CI that calls shared `rust-service.yml@main` → `rust-library.yml@main` with formatting, Clippy, tests and audit sequential inside one heavy check job. The workspace carries 164 top-level integration executables (store 40, actions 51, API 51, server 22), Postgres fixtures use a process-local `OnceCell` and mutex, and the cache API returned no saved caches while a MinIO-backed sccache step was already rolling out. Run 42680838271 measured 102.2 minutes end to end — 75.1 minutes from creation to heavy-job start, 27.1 minutes of job, 4.8 minutes of Clippy and 18.9 minutes of tests — and the 40-run snapshot had 25 cancellations, 13 failures, one queued, one running and no successes. The audit's own limits are recorded: cluster API access timed out, runner limits are desired GitOps configuration rather than verified live capacity, and branch-protection and ruleset endpoints returned HTTP 403.

## Options considered

The document reviews each proposed optimisation with its trade-off: fast hooks plus CI-owned full checks; changed-crate selection, which checks a crate and its dependencies but not downstream consumers; documentation-only filtering with unknown paths treated as full validation; Swatinem/rust-cache after verifying current cache policy; already-implemented CI incremental off and reduced debug info; parallel jobs only after light-runner extraction; nextest after shared-fixture work; linker measurement before switching; and parallel frontend/Cranelift as optional nightly experiments. Its implementation sequence is ordered: establish trustworthy feedback and stop unnecessary heavy runs, make existing caches effective and resource use predictable, reduce integration-test build and database costs, then simplify the merge path once the full suite is reliable. The acceptance targets are budgets rather than predictions — warm commit hooks under 5 seconds p95, documentation-only feedback within 2 minutes, heavy-runner queue under 2 minutes p95, and warm full Rust validation initially under 15 minutes.

## Risks

Queue time, not compile time, dominated the measured run (75.1 of 102.2 minutes), so the first check is to record queue time separately from execution and upload Cargo timings, test logs, sccache statistics and disk usage on failure. Cache effectiveness is unproven — installation success is not the acceptance criterion — so the first check is two runs of the same revision plus a small code edit, reporting hit/miss counts, noncacheable reasons and errors. Runner contention is a live hazard because the GitOps pool configures `maxRunners: 2`, a 4-CPU/16-GiB runner limit and 8 Cargo build jobs, and the first check is Cargo jobs 4 versus 8 against actual CPU limits and throttling. Stacked lanes and superseded revisions produced 25 cancellations in 40 runs, so same-PR supersession cancellation is retained and expensive lane validation is made explicit. Evidence must survive runner loss: pod termination evidence is collected outside the pod, and a failed or cancelled dependency fails the final gate.

## Dependency map

Ownership splits the dependency edges: shared CI changes in `gitops-production`, caller rules and developer commands in `conveyor`, harness and targets in `conveyor` before shared runner selection, and the merge path in repository settings plus the shared deployment workflow. Format and cheap-check extraction depend on a light runner tier and must preserve the existing parallel Docker/check structure, while the nested duplicate secret scan is removed through a shared-workflow option that keeps the outer scan for standalone Rust library consumers. sccache verification depends on the MinIO cache, and durable Docker caching depends on a persistence strategy because the current caller leaves registry build caching disabled and its Dockerfile copies all source before compiling. Pinning only the outer caller does not freeze nested `@main` references, so the shared workflows must be versioned consistently for comparisons to be repeatable.

Sources: docs/plans/development-process-speed.md
