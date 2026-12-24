---
document_id: "01a27599-f67a-711c-9345-0a6e6fd6ff87"
version: 1
title: "Inception Analysis — S17"
project: "S17"
unit: "S17"
category: "inception-analysis"
published_at: "2026-12-14T17:45:12.500762+00:00"
---

# Inception Analysis — S17

## Current state

S04's registry, invocation/audit/idempotency and `job` runner exist, and S09's `document` plus object store is the log sink (`log_document_id`). The banked artefacts are committed in `conveyor-bench/results/2026-09-17-full/artefacts/`: drive and grade run directories, per-instance eval logs and `results.jsonl` for the conveyor, baseline and control arms. The 17 runs that carry both a `results.jsonl` and an `eval-logs.tgz` are frozen into `crates/actions/tests/fixtures/benchmark/2026-09-17/` — 557 rows, 555 graded plus 2 harness-level k8s timeouts. No Kubernetes client exists anywhere in the workspace, and the conveyor pod has no sandbox RBAC. The slice absorbs `conveyor-bench` so the conveyor becomes the whole measurement loop, with no Python in the build or the image.

## Reuse sources

`conveyor-bench/src/conveyor_bench/grader.py` (47–241): `runner_script`, `job_name`, `build_manifests` and `grade_log`'s ladder, carried verbatim including the 1 MiB ConfigMap cap, but `make_test_spec` moves to the Rust port at seed time. `baseline.py`: `SYS_DEFAULT`, the edit contract (`parse_reply`, `apply_reply`, the difflib writer) and the zero/multiple-anchor refusals, carried byte-for-byte, not as Python or `urllib`. `tasks.py` and `data/`: the dataset pin, image lock and subset ids — the identities and lock digests, never a Hugging Face download at run time. `scripts/report-arms.py` (46–190): the arm derivation, exact `mcnemar` and its refusal rule with the two test vectors. The banked `results.jsonl`, `eval-logs.tgz` and `summary.json` are the parity fixtures; `crates/actions/src/integrations/ingest.rs` supplies a transport with a typed failure ladder (fail-closed config, 502/422 mapping), not its URL/token shape.

## Build vs reuse

Build the four benchmark tables, the hashed seed artifact and its seeder, the pure grader (verdict ladder plus the twelve repo parsers and exact McNemar), the k8s Job sandbox adapter, the `gold`, `empty` and `baseline` arms, the single run driver and reaper, the eight actions, two scopes and two events. The eval script is generated at seed time in Rust by the port of swebench 5.0.2's `make_test_spec` and pinned by a golden test; a new suite is a new hashed artifact, and Python never runs in the build, the image or the product. Do not build the `conveyor` arm (S18 owns it and S17 refuses it `409 arm_not_ready`), model hosting, a second service, the old harness CLI or any runtime Hugging Face call. The banked logs are the slice's oracle, not a dependency; the old repo is frozen after the port.

## Risks

- **The parser is the score**: a regex that silently matches nothing turns a testbed fault into a model failure. First check: the parity test compares every instance, and an unparseable case is `infra_error`, never `unresolved`.
- **Job naming**: `swb-<run8>-<slug>` can exceed 63 characters or collide on a re-run. First check: the harness's truncation is part of the port and a 409 on create is a reattach.
- **ConfigMap and patch caps**: the three files share k8s's 1 MiB ConfigMap cap and the patch cap is 256 KiB in domain and CHECK. First check: refuse before create and never truncate a patch.
- **Answer leakage**: `gold_patch`, `test_patch` and `FAIL_TO_PASS` are read only by the grader; a producer sees the problem statement and `oracle_files`. First check: no action returns them.
- **Control miss hidden**: gold 50/50 and empty 0/50 gate the grader; a missed control is recorded `control_ok=false` and never shown as a score. First check: `benchmark_runs.compare` reports `comparable=false` against a differing oracle or prompt.
- **Flaky driver**: a same-key re-enqueue is refused while the current job runs. First check: per-tick dedupe keys with `max_attempts=1`, and the reaper keys on `last_polled_at`, not case silence.
- **No FK across tenant tables**: a foreign key's RI check bypasses RLS. First check: forward references are resolved in-tenant at write.

Sources: docs/plans/slices/S17-benchmark-harness.md
