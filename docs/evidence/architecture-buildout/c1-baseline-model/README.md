# C1-baseline-model decision pack (conveyor#3342)

**Status: OWNER DECISION RECORDED 2026-12-22 — Option A chosen; implemented locally in WP-A1;
resolved 2026-12-24 (session 30): the `C1-baseline-model` acceptance check exits 0 at HEAD
(measured) and PR #3449 carries `Closes #3342`; live migration/API and preflight verdict follow
the merge and deploy.**
The owner chose **Option A** on 2026-12-22: implement C1-D1 (`improvement_baseline` table +
`improvements.baseline_upsert|get|list`). The decision is recorded in
`docs/decisions/0042-c1-d1-improvement-baseline.md`; the plan §6/§7 and the manifest description
now state the built disposition. No owner/approval row is written here, no live migration/API/DB
action is claimed, and no Rust compile/runtime verdict is claimed (preflight pending). The
measurements below are the decision pack's 2026-12-22 baseline and are kept as measured; see
`## 6. Implementation status (WP-A1, 2026-12-22)`. The historical `proposed-diffs.md` is kept
unapplied as the decision-pack record.

Measured 2026-12-22 at `lane/architecture-buildout@e7dcfc43d1b8ca15ae94c095b53197fa5d7f5568`
(shared local worktree; read-only commands only). Evidence files: `measured-facts.json`,
`proposed-diffs.md`.

## 1. The contradiction (measured)

| Side | Location | What it says |
|---|---|---|
| Acceptance manifest | `acceptance/programme/C1.toml:30-45` (`C1-baseline-model`, P0) | Requires an `improvements.*` action in `docs/design/data/actions.json` **and** the literal `improvement_baseline` in `migrations/*.sql`; fails with `C1-D1 acceptance unmet: no improvements.* baseline action in the registry; no improvement_baseline row in the migrations` (exit 1, measured by running the manifest command directly). |
| Plan | `docs/plans/maturity/C1-measurement-and-improvement.md:133-140` (§6) and `:148-151` (§7) | `improvement_baseline` and `improvements.baseline_upsert|get|list` are **"Proposed (not built; the name is the plan's)"**, gated on C1-D1 first proving the live schema cannot express the baseline by composition. |
| Receipt | `docs/evidence/rework/C1.json:27-35,139` | Recorded verdict is red for the same reason. `docs/evidence/claims.json:3671` records `UNPROVEN` with that failure. |
| Plan's own reuse bias | `docs/plans/maturity/C1-measurement-and-improvement.md:22-24, 60, 126-131, 144-146` | "Reuse, no new store"; "Existing families only"; baseline rows are existing instruments. |

Measured counts at HEAD:

- `docs/design/data/actions.json` — 1204 actions total, **0 `improvements.*`** (grep for `improv`
  = 0). Present: `eval_runs.*` 7, `eval_climbs.*` 6, `evals.*` 6, `benchmark_runs.*` 7, `kata.*`
  14, `metrics.*` 10. The 3 `baselines.{get,list,take}` actions are the plan-spine
  project/programme baseline (`migrations/0044_plan_spine.sql`), unrelated to a
  process-performance baseline.
- `migrations/` — 240 files, highest prefix `0283_waiver_review_calendar_tenant_fk.sql`;
  **next free number 0245**. `improvement_baseline` = 0 matches; `improvements.` = 0 matches.
- `docs/decisions/` — highest is `0040-conversation-surface-decision-record.md`; next free 0041.
- `docs/evidence/rework/C1.json` — red on `C1-baseline-model`; `C1-plan` command exits 0.

`scripts/verify-project.py --project C1` runs each `kind = "command"` check with `shell=True`,
`cwd=ROOT`, env `VERIFY_PROJECT`/`VERIFY_SNAPSHOT`/`VERIFY_ROOT`, 300 s timeout, records
exit/stdout/stderr, and a P0 failure makes the verdict red
(`scripts/verify-project.py:1537-1561, 1814-1856`). It writes `docs/evidence/rework/<KEY>.json`
by default (`:1668-1669`), so this pack did **not** invoke `verify-project.py`; it ran the two
manifest command strings directly read-only.

## 2. Existing baseline instruments (measured in the tree)

| Instrument | Schema | Baseline mechanism | Actions |
|---|---|---|---|
| Benchmark | `benchmark_suite`, `benchmark_instance`, `benchmark_run`, `benchmark_case` (`migrations/0025_s17_benchmark.sql`) | `benchmark_suite.baseline_run_id` (`:35`) set by promote; `benchmark_run.arm ∈ gold\|empty\|baseline\|conveyor` (`:71-72`), `subject_kind ∈ suite\|capability_agent\|procedure` (`:73-74`); note `subject_kind` covers `procedure` only of C1's six subjects | `benchmark_runs.promote` (and start/get/list/compare/trend/cancel) |
| Eval | `eval`, `eval_version`, `eval_case`, `eval_metric`, `eval_run`, `eval_case_result`, `eval_climb` (`migrations/0026_s19_eval.sql`) | `eval_run.variant = 'baseline' \| 'vN'` CHECK (`:160`), `noise_floor numeric` (`:172`), `eval_version.split_sha256` + locked split pair (`:85-94`), `eval.subject_kind ∈ completions\|copilot\|procedure\|external\|agent_run` (`:57-58`, covers `procedure` only) | `eval_runs.*`, `evals.*`, `eval_climbs.*` |
| Kata | `kata`, `kata_get`, `kata_measurement` (`migrations/0066_kata.sql`), `kata_adoption`/`kata_revert` (`0067`), `kata_candidate`/`kata_propagation` (`0094`), instrument kinds `eval\|benchmark\|contract` (`0116`) | `kata.instrument_version_id` + `prediction` atomic pre-registration (`0066`); `kata.target_surface ∈ procedure\|prompt\|knowledge\|tool\|job_config\|code` (`:26-28`); `kata_measurement` held-out (`split` CHECK `'test'`), FK `baseline_run_id → eval_run(id)` (`:119`) | `kata.*` (14: open/observe/analyse/hypothesise/propose/measure/adopt/get/list/close/propagate/standardise/stretch/sustain) |
| Metrics | `metric_threshold`, `metric_reconciliation` (`migrations/0059_metrics.sql`) | `metric_threshold` versioned rows (`tenant, level, version`), read-time metrics (no stored metric, D37) | `metrics.*` (10) |
| Decision / run | `decision` (`0046`), `run`/`run_step` (`0002`) | adoption decision / outcome evidence | `decisions.*`, `ladder.*`, `runs.*` |

Gap measured: no single existing row names *the process-performance baseline of a configuration
subject* across all six subjects (roles, jobs, processes, procedures, prompts, tools) with the
instrument version, held-out split digest, noise band, pinned configuration refs and
`metric_threshold` version together. `benchmark_run.subject_kind` and `eval.subject_kind` cover
`procedure` (and `capability_agent`) but not roles/jobs/processes/prompts/tools; kata
`target_surface` covers procedure/prompt/knowledge/tool/job_config/code (lines 26-28) but
`instrument_version_id` FKs `eval_version`.
This is exactly the composition question plan §6 (`:138-139`) says C1-D1 must prove before adding
a row.

## 3. Options side by side

| | **Option A — implement C1-D1** | **Option B — re-pin `C1-baseline-model`** |
|---|---|---|
| Outcome | New `improvement_baseline` table (migration 0245) + `improvements.baseline_upsert/get/list` actions + plan §6/§7 updated to "built" + decision 0042 | Manifest check re-pinned to existing instruments (`benchmark_suite.baseline_run_id`, `eval_run` baseline/noise_floor/split, `kata_measurement`, `metric_threshold`, and the action families) + plan §6/§7 say "existing instruments; no new row" + decision 0042 |
| Scope / touched files | `migrations/0245_improvement_baseline.sql` (new), `crates/actions/src/improvements.rs` (new) + registry/dispatch + scopes, `docs/design/data/actions.json` regenerated (`conveyor admin actions dump`, `scripts/build-coverage.py:34`), `acceptance/programme/C1.toml` description, plan §6/§7, `docs/decisions/0042-…`, harness + tests | `acceptance/programme/C1.toml` (`C1-baseline-model` command + description), plan §6 and §7, `docs/decisions/0042-…`, harness |
| Acceptance evidence | `C1-baseline-model` command exits 0 after migration + registry contain the names; new action tests; Rust compile/lint verdict via preflight (no local cargo); plan/tests for C1-D1 baseline behaviour | `C1-baseline-model` command exits 0 against existing schema/actions; `C1BL.1`/`C1BL.2` harness once authored |
| Risks | Largest scope; violates the plan's own gate ("C1-D1 must first prove the live schema cannot express it by composition", §6:138-139) unless that proof is done first; new table + RLS + action family = schema and registry change requiring migration forward-only and Rust/preflight; manifest check is still only name-existence in text/JSON, not a live proof; issue's own out-of-scope says do not invent `improvements.*` handlers without owner decision | Check is weaker (asserts instruments exist, not a live baseline); does not deliver C1-D1's per-subject baseline record (roles/jobs/processes/prompts/tools remain uncovered by a single baseline row); the gap noted above stays open for a later C1-D1 unit under plan §6 |

## 4. Recommendation

**Recommend Option B (re-pin `C1-baseline-model` to existing instruments), with decision 0042
recording that C1-D1 is not built now and that any future `improvement_baseline` row still
requires the plan §6 composition proof in its own unit.**

Reasoning grounded in the measured tree: 1204 actions contain 0 `improvements.*`; 240 migrations
(max 0244) contain 0 `improvement_baseline`; the plan itself (§6:126-140, §7:144-151) says reuse
first and only adds the row if composition is proven impossible; the baseline mechanism already
exists at row/action level (`benchmark_suite.baseline_run_id`, `eval_run.variant='baseline'` +
`noise_floor` + `eval_version.split_sha256`, `kata_measurement` with held-out `split='test'`,
versioned `metric_threshold`). Option A is the larger change, requires preflight + action
registry regeneration, and reverses the plan's own sequencing. The honest counter-argument is
recorded above: existing instruments do not cover all six configuration subjects in one row
(benchmark/eval `subject_kind` cover `procedure`; kata `target_surface` covers procedure/prompt/
knowledge/tool/job_config/code, not roles/jobs/processes), so if the owner wants C1-D1's
per-subject baseline *now*, Option A is the route and
the composition proof belongs in that unit before migration 0245 is written.

## 5. Open owner question (#3342 Open question 1)

Does C1-D1 get built (`improvement_baseline` table migration 0245 + `improvements.*` actions) —
**Option A** — or is `C1-baseline-model` re-pinned to the existing instruments —
**Option B**?

No owner/approval row, manifest edit, plan edit, decision record or migration is applied here.

## 6. Implementation status (WP-A1, 2026-12-22)

Owner decision: **Option A** (2026-12-22) — build C1-D1. Local implementation only; no live
migration, API invocation, database write or Rust compile/runtime verdict is claimed here.

- Migration `migrations/0250_improvement_baseline.sql` (the fixed number for WP-A1; the pack's
  illustrative `0245` was superseded): `improvement_baseline` with the six subject kinds
  (role, job, process, procedure, prompt, tool), append-only `version` per tenant/subject,
  instrument kind/version, baseline measurement, noise band, split digest, pinned refs, pinned
  `metric_threshold` (`threshold_level`, `threshold_version`), reasoning, source evidence,
  ENABLE + FORCE RLS and the `tenant_isolation` policy.
- `crates/store/src/improvements.rs` — tenant-scoped `_tx` upsert/get/list and instrument/threshold
  lookups; `crates/actions/src/improvements.rs` — `improvements.baseline_upsert` (`kata:write`),
  `improvements.baseline_get` and `improvements.baseline_list` (`kata:read`).
- `crates/actions/tests/improvements.rs` — source-complete tests for versioning, filters,
  pagination, refusals, tenant isolation and scopes; compile/runtime pending preflight.
- `docs/decisions/0042-c1-d1-improvement-baseline.md`; plan §6/§7 updated to built with the
  composition proof; `acceptance/programme/C1.toml` description cites decision 0042.
- `scripts/ci/tests/c1_baseline_model_decision.sh` — static scenarios C1BL.1 and C1BL.2 (the
  C1-baseline-model command passes statically once the generated registry snapshot contains the
  three source-declared actions; negative fixtures refused).
- Main-thread wiring is present at HEAD: `pub mod improvements;` in `crates/actions/src/lib.rs:113`
  and `crates/store/src/lib.rs:270`; migration ledger entry `(250, "improvement baseline")` in
  `crates/store/src/migrate.rs:1005`; `improvement_baseline` in the append-only revoke list of
  `scripts/grants-runtime.sql:147`; registry mirrors `docs/design/data/actions.json`
  (`improvements.baseline_get|list|upsert`), `crates/actions/tests/registry.rs:862-864`,
  `crates/actions/tests/parity_http_mcp.rs:5564-5566` and the 1382-action pin at
  `crates/api/src/lib.rs:560`; the `crates/actions/tests/all.rs:1004-1005` module mount; and the
  data-architecture catalogue entry (`docs/design/architecture/data-architecture.md:523`,
  `docs/design/architecture/data-entities.json` `improvement_baseline`). The historical receipt
  `docs/evidence/rework/C1.json` is not rewritten; `C1-baseline-model` runtime/verify-project
  evidence remains to be re-run after preflight.

**Session 30 (2026-12-24) — resolution recorded.** The `C1-baseline-model` command in
`acceptance/programme/C1.toml` was run directly at the lane HEAD after merging `origin/main`
`0501b79945`: `C1-baseline-model: a standing process-performance baseline exists`, exit 0
(`improvements.baseline_get|list|upsert` in `docs/design/data/actions.json`; `improvement_baseline`
in `migrations/0250_improvement_baseline.sql`). The owner decision is ADR 0042 (Accepted
2026-12-22, Option A); the contradiction this pack recorded is closed and PR #3449 carries
`Closes #3342`. No live approval or ownership row is written by this pack; live migration and the
preflight compile verdict follow the branch push and deploy.
