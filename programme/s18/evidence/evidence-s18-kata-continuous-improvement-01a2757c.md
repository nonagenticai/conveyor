---
document_id: "01a2757c-87dc-77cd-b79e-e4a5ebff459f"
version: 1
title: "Evidence — S18 Kata continuous improvement"
project: "S18"
unit: "S18"
category: "evidence"
published_at: "2026-12-14T17:02:53.377418+00:00"
---

# Evidence — S18 Kata Continuous Improvement (retrospective, 2026-11-28)

## Claim

S18 delivers the kata loop's measuring instrument on the conveyor's public surface: a `conveyor`-arm producer that starts one conveyor run per benchmark instance through the action a person uses and takes the patch from the run's output; a run row that pins `subject_kind` and the version id; `benchmark_runs.trend` computed from stored runs and cases with no table of its own; a regression rule that is McNemar p < 0.05 with a negative delta and both runs `control_ok=true`; and a durable improvement job that records keep, revert or inconclusive with the delta. A non-comparable run is refused rather than averaged into the trend.

## Evidence

The plan's §5 deliverable set is the object of the claim: the producer with `409 arm_not_ready` before the first case and `no_attempt` for scope, prompt or capability failures; the trend's request and response shape including `baseline_run_id` and `vs_baseline`; and `benchmark.improvement.run` invoking `benchmark_runs.start`, `benchmark_runs.get` and `benchmark_runs.compare`. The three test targets are `apps/server/tests/benchmark_arm.rs`, `crates/api/tests/benchmark_trend.rs` and `apps/server/tests/benchmark_improvement.rs`; §9 records the four decisions and §8 the five traps.

## Verification

The plan's §7 gate is the verification: `cargo test -p conveyor-api --test benchmark_arm`, `cargo test -p conveyor-api --test benchmark_trend`, `cargo test -p conveyor-server --test benchmark_improvement`, `--print-openapi --check-lock`, the workspace suite and clippy. The plan records these in their historical rbuild form, written before the 2026-11-20 owner direction retired local compilation; today the compile and lint verdict comes from the GitHub-hosted preflight and the PR's CI, and a piped command's exit status is not trusted. The manifest `acceptance/programme/S18.toml` is the acceptance of record.

## Links

The source of truth is `docs/plans/slices/S18-kata-improvement.md`; the acceptance is `acceptance/programme/S18.toml`; the artefact set is indexed by the architecture-artifact document in this pack; the project row is `01a1d039-0d30-7f95-9d93-30eaabfec6da`; and the live kata proof is issue #12, which is open at the snapshot. Issue #30 is closed. Nothing in this pack is a product receipt.

## Gap

The project stays active and this pack does not close it. The live kata proof — the plan's end-to-end demonstration of one real katas-tenant iteration, with a candidate version, the comparison against the promoted baseline and the screen showing the same numbers — is issue #12's, not this pack's. project_in_unauthorised_tranche:S18 needs the sponsoring group's authorisation of tranche 9, which no content pack can supply. Screen 14 is S12's and is not built here. No green product gate and no deployed receipt are claimed.
