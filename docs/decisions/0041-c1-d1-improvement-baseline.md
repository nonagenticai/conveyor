# 0041 — C1-D1: improvement baseline decision record

**Status:** Accepted · Date: 2026-12-22 · Issue: #3342
- **Scope:** `acceptance/programme/C1.toml` (`C1-baseline-model`),
  `docs/plans/maturity/C1-measurement-and-improvement.md` §6–§7, `migrations/0250_improvement_baseline.sql`
  and the `improvements.baseline_upsert|get|list` action family.
- **Owner decision:** 2026-12-22 — **Option A: implement C1-D1** (the `improvement_baseline`
  table and the `improvements.*` baseline actions), not Option B (re-pin `C1-baseline-model` to
  the existing instruments).

## Context

`acceptance/programme/C1.toml` (`C1-baseline-model`, P0) required an `improvements.*` action in
`docs/design/data/actions.json` and the literal `improvement_baseline` in `migrations/*.sql`,
while `docs/plans/maturity/C1-measurement-and-improvement.md` §6/§7 marked both proposed and
not built. The contradiction was measured in the decision pack
`docs/evidence/architecture-buildout/c1-baseline-model/README.md` (2026-12-22): 1204 actions with
0 `improvements.*`; 240 migrations with 0 `improvement_baseline`; the `C1-baseline-model` check
exited 1 with `C1-D1 acceptance unmet`.

## Composition proof

The decision pack §2 measured the existing baseline instruments against C1-D1's requirement: a
standing process-performance baseline per configuration subject (roles, jobs, processes,
procedures, prompts, tools) naming the instrument version, the held-out split digest, the noise
band, the pinned configuration refs and the `metric_threshold` version.

- `benchmark_run.subject_kind` / `benchmark_suite.baseline_run_id` cover `suite`,
  `capability_agent` and `process` (migration 0035 changed `procedure` to `process`), not all six
  subjects.
- `eval.subject_kind` covers `completions`, `copilot`, `process`, `external`, `agent_run` (and
  prompt after 0221), not all six subjects; `eval_run` carries the baseline variant,
  `noise_floor`, and `eval_version` the locked split digest.
- `kata` carries the improvement record and a partial baseline composition (locked split digest,
  `noise_band` and `threshold_version` in `prediction_payload`, `base_ref`, and `instrument_kind`
  `eval|benchmark|contract`), but its `target_surface` covers
  procedure/prompt/knowledge/tool/job_config/code and `instrument_version_id` FKs `eval_version`;
  it is not one typed baseline row covering roles, jobs and processes.
- `metric_threshold` is versioned per (tenant, level, version) and holds thresholds, not a
  baseline.

Therefore no single existing row composes the process-performance baseline of a configuration
subject across all six subjects. The owner chose Option A on 2026-12-22 to build the C1-D1 row
and action family now; the existing instruments remain the measurement sources and no metric is
stored (decision D-37).

## Decision

Option A — implement C1-D1:

1. `migrations/0250_improvement_baseline.sql` (the fixed number for this work package; the
   decision pack's illustrative `0245` was superseded by the build-out's numbering) creates
   `improvement_baseline`: a tenant-scoped, append-only versioned row per
   (tenant, subject_kind, subject_ref, version) covering the six subject kinds, instrument kind
   and version, baseline measurement, noise band, held-out split digest, pinned configuration
   refs, the pinned `metric_threshold` (`threshold_level`, `threshold_version`) and the
   reasoning/source evidence, with ENABLE + FORCE ROW LEVEL SECURITY and the `tenant_isolation`
   policy.
2. `crates/store/src/improvements.rs` provides tenant-scoped `_tx` upsert/get/list functions;
   an upsert appends the next version for the subject under an advisory lock and never edits an
   earlier version.
3. `crates/actions/src/improvements.rs` registers `improvements.baseline_upsert` (`kata:write`),
   `improvements.baseline_get` and `improvements.baseline_list` (`kata:read`), with fail-closed
   validation of the subject, instrument (eval version, benchmark suite or published contract
   tool), locked split digest, pinned refs and `metric_threshold` version.
4. Plan §6/§7 state the row and actions are built; `acceptance/programme/C1.toml`'s
   `C1-baseline-model` description cites this record. The historical C1 receipt is not rewritten
   as green; the statically runnable evidence is `scripts/ci/tests/c1_baseline_model_decision.sh`
   and the Rust test source `crates/actions/tests/improvements.rs` — compile, runtime and the
   live migration remain pending preflight/deploy.

This record is a decision record, **not an approval row**; no `owner`, `approved_by` or `SRO`
field is written on the owner's behalf.

## Consequences

- The C1 baseline is a typed versioned reference; `baseline_upsert` for a subject appends a new
  version and old versions remain readable by id or subject + version.
- The migration is forward-only; core wiring (`crates/actions/src/lib.rs`,
  `crates/store/src/lib.rs`, `crates/store/src/migrate.rs`, `scripts/grants-runtime.sql`, the
  registry mirrors and the data-architecture catalogue) is recorded in the work-package handoff
  and verified by preflight.
- Existing instruments and the kata composition path are unchanged; C1's loop remains a
  consumer of the public action registry.
