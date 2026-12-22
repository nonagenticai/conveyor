---
document: maturity/C1-measurement-and-improvement
version: 1
status: draft
owner: quality-manager
reviewer: SRO
review_date: 2027-01-15
project: C1
tranche: 15
spec_sections: ["§0.5", "§9.3", "§9.4", "§12 C1", "D85", "D86"]
depends_on: [T11, S17, S18, S19, S20, S21, T5, T12]
---

# C1 — Measurement and improvement (the CMMI-5 loop)

## 1. Objective

Make the conveyor's own configuration — roles, jobs, processes, procedures, prompts and tools — a
measured subject, and run the CMMI-5 improvement shape as a **standing programme capability**, not
an occasional campaign (SPEC_V2 §0.5, D85–D86): a process-performance baseline, a causal analysis
on the measured deviation, a versioned configuration change, and an adoption decision recorded
against the measurement. C1 adds no second instrument and no second metrics store; it makes the
existing instruments (`eval*`, `benchmark*`, `kata`, `metrics.*`) carry the loop continuously and
report it from rows.

## 2. Starting state

Measured 2026-12-13 from `docs/plans/slices/S18-kata-improvement.md`,
`docs/plans/slices/S20-eval-hillclimb.md`, and the subject table at
`docs/design/STUDIO-SPEC.md:633` ("Evaluation from every object"). The instruments exist at the
row and action level; this document does not claim any of them is proven live.

| Instrument | Rows | Actions | Notes |
|---|---|---|---|
| Benchmark harness | `benchmark_suite`, `benchmark_instance`, `benchmark_run`, `benchmark_case` (`migrations/0025_s17_benchmark.sql`) | `benchmark_runs.start\|get\|list\|compare\|promote\|cancel\|trend` (`crates/actions/src/benchmark/`) | exact McNemar in `crates/domain/src/benchmark/mcnemar.rs`; `promote` writes `benchmark_suite.baseline_run_id` |
| Eval builder | `eval`, `eval_version`, `eval_case`, `eval_metric`, `eval_run`, `eval_case_result` (`migrations/0026_s19_eval.sql`) | `evals.*`, `eval_runs.*`, `eval.audit.run`, `eval.grade` (`crates/actions/src/eval/`) | locked split and digest; read-time noise floor |
| Eval hillclimb | `eval_climb` (`0026`; `narrative_md` in `migrations/0029_s20_eval_climb_report.sql`) | `eval_climbs.start\|get\|list\|round\|compare\|stop`, `eval_runs.regrade` | one round returns to the caller; held-out keep/revert |
| Kata loop | `kata`, `kata_get`, `kata_measurement` (`migrations/0066_kata.sql`); `kata_adoption`, `kata_revert` (`migrations/0067_kata_gate.sql`); `kata_candidate`, `kata_propagation` (`migrations/0094_kata_union.sql`) | `kata.open\|observe\|analyse\|hypothesise\|propose\|measure\|adopt\|get\|list\|close\|propagate\|standardise\|stretch\|sustain` (`crates/actions/src/kata.rs`) | instrument kinds `eval`, `benchmark`, `contract` (`migrations/0116_kata_contract_instrument.sql`); `target_surface ∈ procedure\|prompt\|knowledge\|tool\|job_config\|code` |
| Metrics | `metric_threshold`, `metric_reconciliation` (`migrations/0059_metrics.sql`) | `metrics.flow\|job\|predictability\|programme\|usage\|maturity\|threshold_get\|threshold_update\|reconcile\|reconciliation` (`crates/actions/src/metrics/mod.rs`) | **no metric is stored** (D37); every value is computed at read time |
| Decision ledger | `decision`, `decision_option`, `decision_policy` (`migrations/0046_decision_ladder.sql`) | `decisions.*`, `ladder.*` | one decision store (§10.1) |
| Run evidence | `run`, `run_step` (`migrations/0002_domain.sql`) | `runs.*` | the outcome the loop reads |

The subject table already names what a tenant measures — knowledge extraction, retrieval,
procedural knowledge, memory, scope policies and job outcomes (`docs/design/STUDIO-SPEC.md:638`).
Those are the configuration subjects C1 must baseline; they are not yet a standing programme.

The gap, stated precisely: the loop is per instrument and per kata. There is no standing cadence
that (a) records a named process-performance baseline per configuration subject, (b) opens a causal
analysis when a metrics or instrument deviation crosses its band, (c) evaluates a configuration
change on a held-out instrument, and (d) records the adoption as a decision with the before/after
pair — for every subject, without a person remembering to start it. `seed/programme.json` now carries the C1 row (tranche 15) from the envelope registration #2450; the
sections below are its definition, not a proposal for a row that does not exist.

## 3. The CMMI-5 shape

Four elements, each mapped to an existing row. C1 wires them; it does not re-implement them.

| CMMI-5 element | Existing row / action | Where |
|---|---|---|
| Process-performance baseline | a promoted `benchmark_run` (`benchmark_suite.baseline_run_id`), an `eval_run` with `variant='baseline'`, and a `kata` measurement at a pinned instrument version; the metrics read at a pinned `metric_threshold` version | `0025`, `0026`, `0066`, `0059` |
| Causal analysis on the deviation | `kata.analyse` → `kata_get.get_key='analyse'`; `kata.problem` jsonb; status `analysed` | `0066`, `0094`, `crates/actions/src/kata.rs` |
| Versioned configuration change | `kata.propose` writes `kata_candidate` with a `target_surface` naming the changed subject; the version is applied through `procedures.update`, `processes.update`, `jobs.update`/`job_bindings.*`, `prompt_recipes.*` or `tools.*` | `0066`, `0094` |
| Adoption decision with before/after evidence | `kata.measure` (held-out, `split='test'` CHECK) + `kata.adopt` behind an approved gate decided by a different human; `kata_adoption`; a `decision` row | `0066`, `0067`, `crates/actions/src/kata.rs::kata_adopt` |

Two guardrails are already closed and C1 inherits them: a kata cannot approve its own adoption
(`kata_self_approval`), and an instrument change creates a new version and voids its sign-offs
(SPEC_V2 §9.3).

## 4. Scope

**In.**
- Configuration subjects: roles (`job_catalogue`/`job_release`), jobs (`job`/`job_binding`),
  processes (`process_map`), procedures (`procedure`), prompts (`prompt`), tools (`tool`).
- A process-performance baseline per subject, naming the instrument version, the held-out split,
  the noise band and the threshold version.
- The causal-analysis record on a measured deviation, reusing `kata.analyse` + `kata_get` +
  `kata.problem`.
- The versioned configuration change and its evaluation on a held-out instrument.
- The adoption decision with a before/after pair, recorded as a `decision` and gated by
  `kata.adopt`.
- A standing trigger: a metrics or instrument deviation crossing its recorded band opens the loop.

**Out.**
- A second metrics store, a second decision store, or a stored metric (D37; §10.1).
- A new model vendor, a second instrument implementation, or a second executor (S18/S20 decisions:
  one McNemar, one instrument, one runtime).
- Video and render production (D7; §0.6).
- CMMI appraisal or certification (see §11).

## 5. Deliverables

**C1-D1 — Standing process-performance baseline.** For each of the six subjects a baseline record
names the instrument (eval version, benchmark suite or contract), the held-out split and its
digest, the noise band, the threshold version, and the pinned configuration refs. It is written
before any change.
*Acceptance:* a change whose subject has no baseline is refused; the baseline names an instrument
version and a noise band; the metrics read behind it name the `metric_threshold` version they used.

**C1-D2 — Causal analysis on a measured deviation.** When a metrics read or an instrument
comparison crosses its recorded band, C1 opens a causal analysis that records the deviation, the
instrument version, the observed signal and a falsifiable hypothesis. The candidate cannot precede
the hypothesis.
*Acceptance:* `kata.open`/`kata.analyse`/`kata.hypothesise` carry the deviation and the instrument;
a candidate proposed before the hypothesis is refused; the observe/analyse Get separation holds.

**C1-D3 — Versioned configuration-change evaluation.** A change to any subject is versioned and
measured on the held-out instrument against the baseline. The comparison refuses a non-comparable
pair (different version, split or grader) and reports a paired delta with exact McNemar and the
noise band; a measured regression restores the pre-change version.
*Acceptance:* the evaluation pins the before and after versions and the instrument version;
`compare` returns `409 not_comparable` across instruments or splits; a regression records the
revert.

**C1-D4 — Adoption decision with before/after evidence.** The adoption is a `kata.adopt` behind an
approved gate decided by a different human, with the measurement attached and a `decision` row
recording the choice; the programme read model reports adopted / reverted / inconclusive counts per
subject from rows, not prose.
*Acceptance:* `kata_self_approval` is refused; an adoption without a before/after pair is refused;
the per-subject loop state is a read model over `kata`/`kata_measurement`/`decision`.

Each deliverable is one unit with its own issue, lane and PR at build; C1 is the standing project,
not a single feature.

## 6. Data model

**Reuse, no new store.** `eval`/`eval_version`/`eval_case`/`eval_metric`/`eval_run`/
`eval_case_result`/`eval_climb`; `benchmark_suite`/`benchmark_instance`/`benchmark_run`/
`benchmark_case`; `kata`/`kata_get`/`kata_measurement`/`kata_candidate`/`kata_propagation`/
`kata_adoption`/`kata_revert`; `run`/`run_step`; `decision`; `metric_threshold`/
`metric_reconciliation`. There is **no `metric` table and no stored metric**: the metrics are
computed at read time from these ledgers (D37).

**Built (decision 0041, Option A — owner choice 2026-12-22).** `improvement_baseline` —
`migrations/0250_improvement_baseline.sql` — one row per (tenant, configuration subject kind +
ref, instrument version), versioned per tenant and subject (`version`, append-only; an earlier
version is never updated), carrying the baseline measurement, the noise band, the held-out split
digest, the pinned configuration refs, the pinned `metric_threshold` (`threshold_level`,
`threshold_version`) and the reasoning/source evidence. It exists because the C1-D1 composition
proof failed: at the decision pack measurement (2026-12-22) no single existing row named *the
process-performance baseline of this configuration subject* across all six subjects —
`benchmark_run.subject_kind` and `eval.subject_kind` cover `process` only, while `kata`'s
`target_surface` covers procedure/prompt/knowledge/tool/job_config/code with
`instrument_version_id` pinned to `eval_version` (its composition path records noise band and
threshold version in `prediction_payload` and pins `base_ref`, but only on a kata's own
surfaces), so roles, jobs and processes had no typed baseline row (decision pack §2). The
existing instruments remain the measurement sources and no metric is stored (D37). The migration
is forward-only and was numbered from `ls migrations/` at build (0250).

## 7. Actions

**Existing families only.** `metrics.*`, `eval.*`, `evals.*`, `eval_runs.*`, `eval_climbs.*`,
`benchmark_runs.*`, `kata.*`, `procedures.*`, `processes.*`, `jobs.*`, `job_bindings.*`,
`prompt_recipes.*`, `prompt_audits.*`, `tools.*`, `decisions.*`, `ladder.*`, `approvals.*`.

**Built names (decision 0041, Option A).** `improvements.baseline_upsert`,
`improvements.baseline_get`, `improvements.baseline_list` — handlers over `improvement_baseline`
(`crates/actions/src/improvements.rs`, store `crates/store/src/improvements.rs`) declaring
existing scopes (`kata:write` for upsert, `kata:read` for get/list) and adding no private path.
The Rust compile/lint verdict and the live migration are pending preflight/deploy.

The loop is a **consumer of the public action registry** (S18 decision 1, S20): a C1 job invokes
the same actions a person does; it never reads a held-out case, writes a case verdict, or runs a
second executor.

## 8. Programme

| Field | Value |
|---|---|
| Project | C1 — Measurement and improvement (the CMMI-5 loop) |
| Tranche | 15 |
| Kind | standing project — its exit is a measured loop, not a feature (SPEC_V2 §12) |
| Benefits enabling | B1, B3, B7 |
| ADM | Preliminary phase / plateau HLD |
| Spec | §0.5, §9.3, §9.4, §12 C1; D85–D86 |

C1 is benefits-enabling, not a benefit: it measures the configuration that produces B1, B3 and B7;
the BCM owns the profiles and the SRO accepts them
(`docs/design/Program_Architecture_and_Benefits_Realization.md:63`). B7 is named
`Deliberated cross-department decisions` in `docs/plans/T19-decision-forums.md:349`; B1 and B3 are
identified by profile id, with their labels read from the live benefits map at registration. The
ADM Preliminary phase fixes the artefact standard and the baseline; the HLD plateau carries this
design (`docs/design/Program_Architecture_and_Benefits_Realization.md:102`).

## 9. Dependencies

- **T11** — metrics, metering and maturity: the read models and the versioned `metric_threshold`
  the C1 baselines read.
- **S17** — benchmark harness: suite, run, exact McNemar, promote.
- **S18** — kata continuous improvement: the improvement job and the trend.
- **S19** — eval builder: version, split, metrics, noise floor.
- **S20** — eval hillclimb: round, compare, keep/revert.
- **S21** — message construction and prompt budget: the prompt instrument.
- **T5** — the kata on the V2 spine: `kata.*`, the six Gets, the held-out measurement, the adoption
  gate.
- **T12** — the one-organisation acceptance loop; C1's findings feed it and every project's kata
  (SPEC_V2 §12).

C1 starts after T11 and S17–S21 (SPEC_V2 §12). It is not blocked by T12; T12 consumes it.

## 10. Acceptance

The project gate, verbatim from SPEC_V2 §12 C1:

> a configuration change names its instrument, held-out case and noise band; a measured deviation
> opens a causal analysis whose conclusion is a versioned change; adoption is a decision with
> before/after evidence; a change without an instrument is refused

Verify at build, per deliverable: the four C1-D acceptance lines above, each as a test named at its
unit's issue. No test is claimed to pass here.

## 11. Not claimed

- **No CMMI appraisal and no certification.** C1 implements the CMMI-5 *shape* (D86); it does not
  claim a SCAMPI appraisal, a maturity-level rating or any certification.
- No instrument is claimed proven live; existence is at the row and action level, cited above.
- No second metrics store, model vendor, or video/render capability.
- No tranche authorisation: registering C1 does not authorise tranche 15 or any unit; a human
  decides every gate.
