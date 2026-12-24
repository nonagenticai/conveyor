---
document_id: "01a27596-ae52-749c-900b-0c51ce748b2e"
version: 1
title: "Project Brief — S18 (retrospective, 2026-11-30)"
project: "S18"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:40:41.503242+00:00"
---

# Project Brief — S18 Kata Continuous Improvement (retrospective, 2026-11-28)

## Outcome

The benchmark becomes the kata loop's measuring instrument, so the question 'did this candidate version help?' gets an answer before it gets a process: a `conveyor`-arm run measures one pinned `capability_agent` or `procedure` version on the same 50 instances with the same suite hashes, grader and prompt/oracle pair; two runs are compared with S17's exact McNemar; the promoted baseline is the fixed point every later run is read against; and the improvement iteration records keep, revert or inconclusive with the delta. Screen 14 shows the version-to-version trend and flags a significant regression with its controls.

## Boundary

S18 owns the `conveyor` arm's producer, the version pinning on the run, `benchmark_runs.trend`, the improvement job `benchmark.improvement.run`, the baseline and regression semantics, and screen 14's data contract. It does not own a new agent runtime or a second model loop — the arm calls S13's `agent.run` exactly as a card run does — automatic code changes, any new table or event, or a second benchmark driver. S17 keeps the run, the compare, the promote, the arms and the reaper; S12 builds screen 14; S15 keeps `capability_agent` and readiness.

## Reuse sources

The plan's source table names `crates/actions/src/procedure/step.rs` for how a step invokes an action internally with a resolved template, `docs/plans/01-CONTRACT.md` §17 for the executor slot, the caps and the readiness rules, S15's slice for `capability_agent`, `prompt_ref` and readiness, and S17's slice for the arms, the compare refusal and `promote`. The producer is a consumer of that public surface: it may start a run, read a run and compare runs, and nothing else.

## Inception units

Six build-order steps. First the producer seam — given an instance and a subject, start the run through the action layer and return the patch — with unit tests for `no_attempt`, `fail` and a typed refusal. Second `benchmark_runs.trend`, the query and its read model with the regression rule. Third the improvement job: enqueue, wait, compare, record, reaping through S17's `benchmark.reap`. Fourth the arm wiring in S17's driver. Fifth screen 14's rows and spec plus the lock delta of one action and one operation. Sixth the gate.

## Dependencies

The plan's frontmatter declares `depends_on: [S13, S15, S17]`: S13 supplies `agent.run`, S15 supplies `capability_agent` and the readiness check that refuses an unusable binding before a run, and S17 supplies `benchmark_run`/`benchmark_case`, the driver, `compare`, `promote`, the arms and the reaper. The live kata proof is issue #12's and remains open at the snapshot; issue #30 is closed. The dependency edge on S12 is the declared screen 14, which S12 must build from the contract S18 sets.

## Acceptance

`acceptance/programme/S18.toml` carries the acceptance, and the plan's §7 gate is its content: `benchmark_arm` for the producer and its three failure classes, `benchmark_trend` for the exact McNemar delta between two versions of one subject, `benchmark_improvement` for the job performing the same calls a person does, `--print-openapi --check-lock` for the served surface, the workspace suite and clippy. The end-to-end proof is one real katas-tenant iteration with the screen showing the same numbers; a green product gate is the build lane's to report, not this pack's to claim.

## Capabilities

Five. Measure a subject version: a pinned `capability_agent` or `procedure` version becomes a suite run. Compare against the baseline: two runs become an exact McNemar delta with its direction. Promote the baseline: one run becomes the suite's fixed point by an explicit act. Run the improvement iteration: a candidate becomes a recorded keep, revert or inconclusive. Read the trend: stored runs become points with regression flags on screen 14. None of the five owns a model loop, a private store or a second state machine.

## Plan

The plan is `docs/plans/slices/S18-kata-improvement.md`. The project stays active: this brief accompanies the record set and the two declared outputs, and it does not close the project. The tranche-9 authorisation, the open kata proof on issue #12, the end-to-end katas-tenant iteration and S12's screen 14 stay open, and the tranche review reads them from the manifest's receipt rather than from this brief.
