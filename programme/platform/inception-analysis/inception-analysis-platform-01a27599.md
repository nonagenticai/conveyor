---
document_id: "01a27599-f713-74c6-be2b-95754b880a4c"
version: 1
title: "Inception Analysis — PLATFORM"
project: "PLATFORM"
unit: "PLATFORM"
category: "inception-analysis"
published_at: "2026-12-14T17:45:10.974346+00:00"
---

# Inception Analysis — PLATFORM

## Current state

The audit of 2026-11-10 (`0ace3ee`, branch `lane/train-2026-11-09`) measured a ten-member Rust workspace with Rust 1.99.0 pinned in the toolchain file, manifest, Dockerfile and caller workflow; `.github/workflows/ci.yml` calls shared `rust-service.yml@main`, which calls `rust-library.yml@main`. Local hooks installed from `gitops-production/scripts/hooks` dispatch Python/Node checks and no Rust commands, so full Rust compilation in hooks does not explain commit latency. Shared CI already sets `CARGO_INCREMENTAL=0` and `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, while the root `[profile.dev]` uses `debug = 1` and the custom test command uses `0`; MinIO-backed sccache secrets were added on 2026-11-09 and the installation step runs, but cache hits remain unverified. The heavy-runner GitOps configuration sets `maxRunners: 2`, a 4-CPU/16-GiB runner and a 20-GiB work volume, while Cargo build jobs default to 8, and the four packages hold 164 integration executables (store 40, actions 51, API 51, server 22). Run 42680838271 took 102.2 minutes end to end — 75.1 minutes waiting for the heavy job, 27.1 minutes executing it, 18.9 minutes in the test step — and the 40-run snapshot held 25 cancelled, 13 failed, one queued and one running run, with no successes.

## Reuse sources

The shared workflows in `gitops-production` (`rust-service.yml`, `rust-library.yml`) are where the change belongs; the caller rules and developer commands live in `conveyor`. The existing optimization surface: MinIO-backed sccache, the Cargo registry/download restore logic, the `CARGO_INCREMENTAL=0` setting, and the pinned toolchain and Dockerfile. The existing test harness: a process-local `OnceCell` Postgres and a process-local setup mutex, the `TEST_DATABASE_URL` escape hatch, and a fresh database plus migrations per test. The measurement surfaces the plan relies on: `cargo test --no-run --timings`, Cargo timings, test logs, sccache statistics and disk usage. Upstream references: Cargo profiles, sccache's Rust limitations, nextest's execution model, the LLD default from Rust 1.90, and Docker cache persistence.

## Build vs reuse

Reuse the shared-workflow architecture and the existing caches; do not fork CI per repository or add a second pipeline. Build the changes the audit sequences: queue time recorded separately from execution; formatting and cheap checks moved to the light runner; an always-running change classifier with a final gate; explicit lane readiness for expensive validation; versioned local Rust commands kept to secrets and formatting; measured sccache effectiveness; one effective CI debug configuration; a Cargo jobs 4-versus-8 benchmark against real CPU limits; durable Docker caching; consolidated integration suites; one disposable Postgres 18 per CI job with a cross-process advisory lock; a template database and nextest only after shared setup is safe; and a simplified merge path after the full suite is reliable. Explicitly not bought: `rust-cache` as a solution by itself, blanket nightly frontend or Cranelift changes, `paths-ignore` skipping a required workflow, or removing gates to obtain a faster number.

## Risks

- **Queue time misread as compile time**: the 75-minute wait is capacity, not compilation. First check: rerun with queue and execution recorded as separate phases.
- **sccache installed but ineffective**: installation success is not the acceptance criterion. First check: two identical runs plus a small edit, reporting hit/miss counts, noncacheable reasons and errors.
- **Cache poisoning and disk pressure**: untrusted PR writes must not enter a release-trusted cache, and the target archive must fit the bounded work volume. First check: inspect cache scope and headroom on a failing run.
- **Runner contention**: splitting every compiler command or adding a shard matrix increases pressure on the two-slot heavy pool. First check: benchmark Cargo jobs 4 versus 8 against actual CPU throttling before adding parallelism.
- **Shared Postgres races**: a Rust mutex is insufficient across processes, and concurrent role updates corrupt setup. First check: run the tenancy, privilege and migration tests repeatedly under the selected parallelism with a database advisory lock held on the same connection.
- **Nextest changes the fixture model**: each test process would need its own container. First check: make shared server setup safe across processes and remove the custom `test_command` override before expecting the shared `test_runner` selection to apply.

Sources: docs/plans/development-process-speed.md
