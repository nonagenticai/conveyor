# Proposed diffs — C1-baseline-model (conveyor#3342)

**NOT APPLIED.** Nothing in this file is committed, staged or written to the repository by this
pack. Only the owner's recorded decision (Option A or Option B) authorises applying one of the
two sets below, authoring `docs/decisions/0042-c1-baseline-model-decision-record.md` and writing
`scripts/ci/tests/c1_baseline_model_decision.sh` (the harness is not written yet).

---

## Option A — implement C1-D1 (baseline model + `improvements.*` actions)

### A1. `acceptance/programme/C1.toml` (description cites decision 0042; command unchanged)

```diff
--- a/acceptance/programme/C1.toml
+++ b/acceptance/programme/C1.toml
@@ -30,7 +30,7 @@
 id = "C1-baseline-model"
 kind = "command"
 severity = "P0"
-description = "a standing process-performance baseline exists for the configuration subjects: an improvements.* baseline action and the improvement_baseline row named by C1-D1"
+description = "a standing process-performance baseline exists for the configuration subjects: an improvements.* baseline action and the improvement_baseline row named by C1-D1 (decision 0042, Option A — docs/decisions/0042-c1-baseline-model-decision-record.md)"
 command = '''python3 -c '
 import json, pathlib
 acts = set(json.loads(pathlib.Path("docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"])
```

### A2. `migrations/0245_improvement_baseline.sql` (proposed new file — NOT created)

Migration 0245 is the next free number after `0244_waiver_review_calendar_tenant_fk.sql`; write it
only after C1-D1's composition proof.

```sql
-- 0245_improvement_baseline.sql — C1-D1: the standing process-performance baseline row.
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE TABLE improvement_baseline (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    subject_kind          text NOT NULL
                          CHECK (subject_kind IN ('role', 'job', 'process', 'procedure',
                                                  'prompt', 'tool')),
    subject_ref           text NOT NULL CHECK (btrim(subject_ref) <> ''),
    instrument_version_id uuid NOT NULL,
    instrument_kind       text NOT NULL
                          CHECK (instrument_kind IN ('eval', 'benchmark', 'contract')),
    baseline_measurement  double precision NOT NULL,
    noise_band            double precision NOT NULL CHECK (noise_band >= 0),
    split_digest          text NOT NULL CHECK (btrim(split_digest) <> ''),
    pinned_refs           jsonb NOT NULL DEFAULT '{}'::jsonb
                          CHECK (jsonb_typeof(pinned_refs) = 'object'),
    threshold_version     bigint NOT NULL CHECK (threshold_version >= 1),
    created_by            uuid,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT improvement_baseline_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT improvement_baseline_instrument_fk FOREIGN KEY (instrument_version_id)
        REFERENCES eval_version (id),
    CONSTRAINT improvement_baseline_unique
        UNIQUE (tenant_id, subject_kind, subject_ref, instrument_version_id)
);
CREATE INDEX improvement_baseline_subject_idx
    ON improvement_baseline (tenant_id, subject_kind, subject_ref, created_at DESC);

ALTER TABLE improvement_baseline ENABLE ROW LEVEL SECURITY;
ALTER TABLE improvement_baseline FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON improvement_baseline FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
```

Note: `improvement_baseline.instrument_version_id` FK target (`eval_version`) and `threshold_version`
referencing `metric_threshold(version)` are implementation details to settle in the C1-D1 unit;
the manifest check only proves the names exist.

### A3. Actions — `docs/design/data/actions.json` + Rust handlers (proposed, NOT edited)

`docs/design/data/actions.json` is the compiled registry dump
(`conveyor admin actions dump --json --out docs/design/data/actions.json`,
`scripts/build-coverage.py:34`), so it is regenerated after the handlers exist, not hand-edited:

```diff
--- a/docs/design/data/actions.json
+++ b/docs/design/data/actions.json
@@
     "kata.sustain",
+    "improvements.baseline_get",
+    "improvements.baseline_list",
+    "improvements.baseline_upsert",
```
(insert in sorted position; real change is the new Rust handlers, e.g.
`crates/actions/src/improvements.rs`, registered in the action registry/dispatch with existing
scopes `evals:read`/`evals:write` or `kata:read`/`kata:write`, plus action tests; Rust compile
verdict via preflight, never local cargo.)

### A4. `docs/plans/maturity/C1-measurement-and-improvement.md` §6 (lines 133-140)

```diff
--- a/docs/plans/maturity/C1-measurement-and-improvement.md
+++ b/docs/plans/maturity/C1-measurement-and-improvement.md
@@ -133,8 +133,7 @@
-**Proposed (not built; the name is the plan's).** `improvement_baseline` — one row per (tenant,
-configuration subject kind + ref, instrument version) carrying the baseline measurement, the noise
-band, the held-out split digest, the pinned configuration refs and the `metric_threshold` version.
-It is proposed because today a baseline is per instrument (a promoted benchmark run, an eval
-baseline run) and per kata, and no single row names *the process-performance baseline of this
-configuration subject*. **C1-D1 must first prove the live schema cannot express it by composition;
-if it can, C1 adds no row.** Any migration that adds it is forward-only and numbered from
-`ls migrations/` at build, never assumed.
+**Built (decision 0042, Option A).** `improvement_baseline` —
+`migrations/0245_improvement_baseline.sql` — one row per (tenant, configuration subject kind +
+ref, instrument version) carrying the baseline measurement, the noise band, the held-out split
+digest, the pinned configuration refs and the `metric_threshold` version. The migration is
+forward-only and was numbered from `ls migrations/` at build (0245); the row exists because
+C1-D1 proved the live schema cannot compose a baseline per configuration subject from the
+per-instrument rows.
```

### A5. Plan §7 (lines 148-151)

```diff
@@ -148,4 +148,3 @@
-**Proposed names (planned; no handler claimed).** `improvements.baseline_upsert`,
-`improvements.baseline_get`, `improvements.baseline_list` — only if C1-D1 proves the proposed row
-is needed. They would declare existing scopes (`evals:read`/`evals:write` or `kata:read`/
-`kata:write`) and add no private path.
+**Built names (decision 0042, Option A).** `improvements.baseline_upsert`,
+`improvements.baseline_get`, `improvements.baseline_list` — handlers declaring existing scopes
+(`evals:read`/`evals:write` or `kata:read`/`kata:write`) and no private path.
```

### A6. Proposed `docs/decisions/0042-c1-baseline-model-decision-record.md` (Option A variant; NOT authored)

Author only after the owner records the decision and date in place of `<YYYY-MM-DD>`.

```markdown
# 0042 — C1-BASELINE-MODEL: C1 baseline model decision record

**Status:** Accepted · Date: <YYYY-MM-DD> · Issue: #3342
- **Scope:** `acceptance/programme/C1.toml` `C1-baseline-model` and
  `docs/plans/maturity/C1-measurement-and-improvement.md` §6–§7
- **Owner decision:** <YYYY-MM-DD> — Option A: implement C1-D1 (baseline model + `improvements.*` actions)

## Context

`acceptance/programme/C1.toml:30-45` (`C1-baseline-model`) required an `improvements.*` action and
`improvement_baseline` in migrations while the C1 plan §6/§7 marked both proposed-not-built.

## Decision

Option A — implement C1-D1: add the `improvement_baseline` table (`migrations/0245_improvement_baseline.sql`)
and the `improvements.baseline_upsert|get|list` actions, and update plan §6/§7 to built.
`C1-baseline-model` keeps its command and cites this record in its description.

## Reason

C1-D1's per-configuration-subject baseline (six subjects, instrument version, held-out split
digest, noise band, pinned refs, metric_threshold version) cannot be composed from the existing
per-instrument rows in one record; the owner chose to build the C1-D1 row and action family now.
```

---

## Option B — re-pin `C1-baseline-model` to existing instruments

### B1. `acceptance/programme/C1.toml` (lines 30-45, description + command)

```diff
--- a/acceptance/programme/C1.toml
+++ b/acceptance/programme/C1.toml
@@ -30,16 +30,24 @@
 id = "C1-baseline-model"
 kind = "command"
 severity = "P0"
-description = "a standing process-performance baseline exists for the configuration subjects: an improvements.* baseline action and the improvement_baseline row named by C1-D1"
+description = "a standing process-performance baseline exists for the configuration subjects through the existing instruments (benchmark promote, eval baseline run, kata measurement, metric_threshold; decision 0042 — docs/decisions/0042-c1-baseline-model-decision-record.md)"
 command = '''python3 -c '
 import json, pathlib
 acts = set(json.loads(pathlib.Path("docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"])
 migrations = "\n".join(p.read_text(encoding="utf-8", errors="ignore") for p in sorted(pathlib.Path("migrations").glob("*.sql")))
 missing = []
-if not any(a.startswith("improvements.") for a in acts):
-    missing.append("no improvements.* baseline action in the registry")
-if "improvement_baseline" not in migrations:
-    missing.append("no improvement_baseline row in the migrations")
-assert not missing, "C1-D1 acceptance unmet: " + "; ".join(missing)
-print("C1-baseline-model: a standing process-performance baseline exists")
+if "benchmark_runs.promote" not in acts:
+    missing.append("no benchmark_runs.promote action in the registry")
+if not any(a.startswith("eval_runs.") for a in acts):
+    missing.append("no eval_runs.* action in the registry")
+if not any(a.startswith("kata.") for a in acts):
+    missing.append("no kata.* action in the registry")
+if not any(a.startswith("metrics.") for a in acts):
+    missing.append("no metrics.* action in the registry")
+for needle, label in (
+    ("baseline_run_id", "no benchmark_suite.baseline_run_id baseline pointer in the migrations"),
+    ("variant = 'baseline'", "no eval_run variant='baseline' CHECK in the migrations"),
+    ("noise_floor", "no eval_run noise_floor column in the migrations"),
+    ("CREATE TABLE kata_measurement", "no kata_measurement held-out table in the migrations"),
+    ("CREATE TABLE metric_threshold", "no metric_threshold versioned threshold table in the migrations"),
+):
+    if needle not in migrations:
+        missing.append(label)
+assert not missing, "C1 baseline instruments missing: " + "; ".join(missing)
+print("C1-baseline-model: the existing baseline instruments exist")
 '''
```

### B2. `docs/plans/maturity/C1-measurement-and-improvement.md` §6 (lines 133-140)

```diff
@@ -133,8 +133,8 @@
-**Proposed (not built; the name is the plan's).** `improvement_baseline` — one row per (tenant,
-configuration subject kind + ref, instrument version) carrying the baseline measurement, the noise
-band, the held-out split digest, the pinned configuration refs and the `metric_threshold` version.
-It is proposed because today a baseline is per instrument (a promoted benchmark run, an eval
-baseline run) and per kata, and no single row names *the process-performance baseline of this
-configuration subject*. **C1-D1 must first prove the live schema cannot express it by composition;
-if it can, C1 adds no row.** Any migration that adds it is forward-only and numbered from
-`ls migrations/` at build, never assumed.
+**Existing instruments only (decision 0042, Option B — re-pinned).** `improvement_baseline` is not
+built. A process-performance baseline is composed from the existing rows: a promoted
+`benchmark_run` named by `benchmark_suite.baseline_run_id`, an `eval_run` with
+`variant = 'baseline'` (its `eval_version.split_sha256` and `eval_run.noise_floor` carrying the
+held-out split digest and noise band), a `kata_measurement` at a pinned `instrument_version_id`,
+and the pinned `metric_threshold` version. If a later C1-D1 unit proves by composition that the
+live schema cannot express a baseline per configuration subject, it adds the row then, forward-only
+and numbered from `ls migrations/` at build, never assumed.
```

### B3. Plan §7 (lines 148-151)

```diff
@@ -148,4 +148,6 @@
-**Proposed names (planned; no handler claimed).** `improvements.baseline_upsert`,
-`improvements.baseline_get`, `improvements.baseline_list` — only if C1-D1 proves the proposed row
-is needed. They would declare existing scopes (`evals:read`/`evals:write` or `kata:read`/
-`kata:write`) and add no private path.
+**Existing families only; no `improvements.*` (decision 0042, Option B — re-pinned).** The C1
+baseline is written and read through the existing families named above: `benchmark_runs.promote`
+names a suite's baseline, `eval_runs.start` records a `variant='baseline'` run, `kata.measure`
+records the held-out measurement against it, and `metrics.threshold_get` names the threshold
+version. No `improvements.*` handler is added; any later baseline family requires its own unit and
+the C1-D1 composition proof.
```

### B4. Proposed `docs/decisions/0042-c1-baseline-model-decision-record.md` (Option B variant; NOT authored)

Author only after the owner records the decision and date in place of `<YYYY-MM-DD>`.

```markdown
# 0042 — C1-BASELINE-MODEL: C1 baseline model decision record

**Status:** Accepted · Date: <YYYY-MM-DD> · Issue: #3342
- **Scope:** `acceptance/programme/C1.toml` `C1-baseline-model` and
  `docs/plans/maturity/C1-measurement-and-improvement.md` §6–§7
- **Owner decision:** <YYYY-MM-DD> — Option B: re-pin `C1-baseline-model` to existing instruments

## Context

`acceptance/programme/C1.toml:30-45` (`C1-baseline-model`) required an `improvements.*` action and
`improvement_baseline` in migrations while the C1 plan §6/§7 (`:133-140`, `:148-151`) marked both
proposed-not-built and gated them on C1-D1 first proving the live schema cannot express the
baseline by composition. Measured at `lane/architecture-buildout@e7dcfc43d1b8ca15ae94c095b53197fa5d7f5568`:
1204 actions and 0 `improvements.*`; 240 migrations (max 0244, next free 0245) and 0
`improvement_baseline`; existing instruments `benchmark_suite.baseline_run_id`,
`eval_run.variant='baseline'` + `noise_floor` + `eval_version.split_sha256`, `kata_measurement`
(held-out `split='test'`), `metric_threshold` (versioned) and their action families exist.

## Decision

Option B — re-pin `C1-baseline-model`'s command to the existing baseline instruments
(`benchmark_runs.promote`, `eval_runs.*`, `kata.*`, `metrics.*`; `baseline_run_id`,
`eval_run.variant='baseline'`/`noise_floor`, `kata_measurement`, `metric_threshold`) and update
plan §6/§7 to state that no `improvement_baseline` row or `improvements.*` family is built.
`C1-baseline-model`'s description cites this record. No migration 0245 is created.

## Reason

The plan's own reuse rule (§6:138-139) requires C1-D1 to prove composition impossible before
adding a row; the baseline mechanism already exists at row and action level. Re-pinning makes the
manifest test only instruments the plan states exist and removes the permanently-red contradiction
without a schema/action-family change or a registry regeneration. The per-configuration-subject
gap (existing `subject_kind` covers `procedure` only across the six subjects) remains for a later
C1-D1 unit, which must run the composition proof and, if it fails, add `improvement_baseline`
then.
```
