---
document_id: "01a2759a-279f-7787-8983-237c50df5192"
version: 1
title: "Architecture Analysis — S17"
project: "S17"
unit: "S17"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:25.793400+00:00"
---

# Architecture Analysis — S17

## Current state

S04's registry, invocation/audit/idempotency and job runner existed, and S09's `document` plus object store were the log sink (`log_document_id`, §2.18); no Kubernetes client existed anywhere and the conveyor pod had no sandbox RBAC. The banked oracle is committed in `conveyor-bench/results/2026-09-17-full/artefacts/`: drive and grade run directories, per-instance eval logs and `results.jsonl` for the conveyor, baseline and control arms, with the 17 runs carrying both a `results.jsonl` and an `eval-logs.tgz` frozen into `crates/actions/tests/fixtures/benchmark/2026-09-17/` (557 rows; 555 graded plus 2 harness-level k8s timeouts). The slice absorbs `conveyor-bench` into four tables (§2.18), a hashed seed artefact, a pure Rust grader with the 12 repo parsers and exact McNemar, a k8s Job sandbox adapter, three arms, a single run driver plus reaper, eight actions and two events. The frontmatter records the slice as built 2026-11-09.

## Options considered

The slice ports the harness rather than depending on it: swebench 5.0.2's `make_test_spec` is ported byte for byte and the eval script is generated at seed time in Rust, after the owner resolved on 2026-11-09 that no Python runs anywhere in the seed path, the build or the image. The committed banked logs are the oracle and the central parity proof, not a live dependency: `benchmark_parity.rs` reproduces every banked grade run's `results.jsonl` row for row before any sandbox code is written. The baseline is the model control, measured and displayed, never an arm compared against a `conveyor` run whose oracle or prompt differs; the `conveyor` arm itself is out of scope and refuses `409 arm_not_ready` until S18. One writer per run (`benchmark.run.poll`), with no ingest action and no second driver, and no benchmark action in `AGENT_TOOLS`, so a model-driven principal cannot start a run or read an answer.

## Risks

The parser is the score: a regex that silently matches nothing turns a testbed fault into a model failure, so parity compares every instance and an unparseable case is `infra_error`, never `unresolved`. Sandbox mechanics carry their own limits: `swb-<run8>-<slug>` can exceed 63 characters or collide and a 409 on create is a reattach, the ConfigMap shares a 1 MiB cap across three files, and the patch cap is 256 KiB in both domain and CHECK because truncating a patch fabricates an `apply_failed`. Answers are not producer input: `gold_patch`, `test_patch` and `FAIL_TO_PASS` are read only by the grader, and an action that returns them is the bug. A control miss is data, not a failure to hide — gold 50/50 and empty 0/50 gate the grader, and a miss records `control_ok=false` with no score shown. The named gap is explicit: no live sandbox test exists (`apps/server/tests/sandbox_live.rs` is absent), so the live cluster proof stays NOT PROVEN until that test and the grading node exist.

## Dependency map

`depends_on: [S02, S03, S04, S09]`; S02/S03 supply the job runner and tenant tables, and S09 supplies the document/object log sink. The `conveyor` arm is S18's, which waits for S13 and S15; S17 ships the columns and refuses the arm with `409 arm_not_ready`. S12 owns screens 13 (benchmarks) and 14 (improvement, data contract only), and the eight actions are registered with scopes `benchmarks:read` and `benchmarks:write`. The old repo is frozen and its committed logs are the slice's oracle, so the edge is S04/S09 → S17 → S18 (arm) and S17 → S12 (screens), not a runtime dependency on `conveyor-bench`.

Sources: docs/plans/slices/S17-benchmark-harness.md
