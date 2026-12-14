# C1 — Inception analysis

Project: C1 — Measurement and improvement (the CMMI-5 loop) · Track: v2 · Tranche: 15 · Plan: `docs/SPEC_V2.md` §12 C1
Baseline: 2026-12-13, measured against `docs/plans/slices/S18-kata-improvement.md`, `docs/plans/slices/S20-eval-hillclimb.md` and the subject table at `docs/design/STUDIO-SPEC.md:633`.

- **Status:** draft
- **Version:** 1
- **Author / date:** conveyor programme session / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** C1 — Measurement and improvement · plan `docs/plans/maturity/C1-measurement-and-improvement.md` · tranche 15
- **Rationale:** establish what exists and what is reused for the CMMI-5 loop — current state, build-versus-reuse decisions and the risks the architecture must answer.
- **Published document:** pending — this file is the draft body.
- **Contract:** pending
- **ADM phase / plateau:** Preliminary / HLD
- **Entries:** current-state rows, reuse sources, build-vs-reuse decisions, risks.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0.5, §9.3–§9.4, §12 C1 and D85–D86; reuses the instruments below; depends on T11, S17–S21, T5 and T12.
- **Links:** `docs/SPEC_V2.md` §0.5, §9.3, §9.4, §12; the project plan; sibling inception documents.

## Current state

C1 adds no instrument. Its current state is the state of the instruments and seams it assembles.

**built (row and action level).**

- Kata loop: `migrations/0066_kata.sql` (`kata`, `kata_get`, `kata_measurement`); `migrations/0067_kata_gate.sql` (`kata_adoption`, `kata_revert`); `migrations/0094_kata_union.sql` (`kata_candidate`, `kata_propagation`, `kata.problem`); `migrations/0116_kata_contract_instrument.sql` (the `contract` instrument kind). Actions `kata.*` in `crates/actions/src/kata.rs`; `kata.adopt` is a person's gate with a different-human check (`crates/actions/src/kata.rs::kata_adopt`). Target surfaces: `procedure`, `prompt`, `knowledge`, `tool`, `job_config`, `code`.
- Benchmark harness: `migrations/0025_s17_benchmark.sql` (`benchmark_suite`, `benchmark_instance`, `benchmark_run`, `benchmark_case`); actions `benchmark_runs.*` in `crates/actions/src/benchmark/`; the one exact McNemar in `crates/domain/src/benchmark/mcnemar.rs`.
- Eval builder: `migrations/0026_s19_eval.sql` (`eval`, `eval_version`, `eval_case`, `eval_metric`, `eval_run`, `eval_case_result`, `eval_climb`); actions `evals.*`, `eval_runs.*`, `eval_climbs.*` in `crates/actions/src/eval/`; the hillclimb report column in `migrations/0029_s20_eval_climb_report.sql`.
- Metrics: `migrations/0059_metrics.sql` (`metric_threshold`, `metric_reconciliation`); actions `metrics.*` in `crates/actions/src/metrics/mod.rs`. No metric is stored (D37); every value is a read-time aggregate.
- Decision ledger and run evidence: `migrations/0046_decision_ladder.sql` (`decision`); `migrations/0002_domain.sql` (`run`, `run_step`); actions `decisions.*`, `ladder.*`, `runs.*`.
- Configuration subjects: `job_catalogue`/`job_release`/`job`/`job_binding` (`jobs.*`, `job_bindings.*`); `process_map` (`processes.*`); `procedure`/`procedure_step` (`procedures.*`); `prompt` (`prompt_recipes.*`, `prompt_audits.*`); `tool`/`tool_binding` (`tools.*`).

**absent or not yet standing.**

- A named process-performance baseline per configuration subject: today a baseline is per instrument (a promoted benchmark run, an eval baseline run) and per kata; no single row names the baseline of a subject.
- The standing trigger from a metrics or instrument deviation to a causal analysis.
- A programme read model reporting the loop's state per subject.
- A C1 row in `seed/programme.json` (57 projects, no C1). C1 is registered in SPEC_V2 §0.5 and §12 only; registration is a separate act.

The instrument and configuration rows exist; the loop is not yet wired to run on its own.

## Reuse sources

| Source | What it supplies | Analysis question |
|---|---|---|
| `crates/actions/src/kata.rs` | the six Gets, `kata.propose`, `kata.measure`, `kata.adopt` | Does `kata.analyse` + `kata.problem` carry the causal analysis without a second record? |
| `migrations/0066_kata.sql`, `0067`, `0094`, `0116` | the kata rows, candidate/propagation, instrument kinds | Which surfaces can a configuration change name today? |
| `migrations/0025_s17_benchmark.sql`, `crates/actions/src/benchmark/`, `crates/domain/src/benchmark/mcnemar.rs` | suite, run, promote, exact test | Is `promote` the baseline fixed point, and is there one McNemar? |
| `migrations/0026_s19_eval.sql`, `crates/actions/src/eval/` | version, split, metrics, noise floor | Can a baseline name the split digest and the noise band? |
| `migrations/0029_s20_eval_climb_report.sql`, `crates/actions/src/eval/climbs.rs` | the hillclimb round and compare | Does the round return to the caller, or can C1 drive it? |
| `migrations/0059_metrics.sql`, `crates/actions/src/metrics/mod.rs` | read-time metrics, versioned thresholds | Which metric crosses a band to open the loop? |
| `migrations/0046_decision_ladder.sql` | the decision row | Does the adoption map to a `decision` without a second store? |
| `migrations/0002_domain.sql` | run/run_step evidence | Is the run outcome the deviation source? |
| `docs/design/STUDIO-SPEC.md:633` | the subject table | Are the six subjects the table's rows plus roles/processes? |
| `docs/plans/slices/S18-kata-improvement.md`, `S20-eval-hillclimb.md` | the loop shape | Which decisions are already closed and must not be reopened? |

## Build vs reuse

- **Reuse:** the instruments (`eval*`, `benchmark*`, `kata`, `metrics.*`), the one McNemar, the kata family, the decision row and the run evidence. A change is measured on the instrument the kata names; the comparison refuses a non-comparable pair. The loop is a consumer of the public action registry (S18 decision 1, S20), not a privileged path.
- **Build:** the standing wiring — the baseline record per subject (only if composition cannot express it), the trigger from a deviation, and the per-subject read model. The one candidate new row is `improvement_baseline`, **proposed and not built**; C1-D1 must first prove the live schema cannot express it. Any migration is forward-only and numbered at build.
- **Refuse:** a second metrics store or stored metric (D37), a second decision store (§10.1), a second executor or McNemar, a new model vendor, video/render, and CMMI appraisal or certification. A kata that changes its own instrument is void for that measurement (SPEC_V2 §9.3).

## Risks

- **Instrument drift.** A change to an instrument voids its sign-offs (§9.3); comparing across versions is refused. Mitigation: pin the version on every baseline and comparison; surface the refusal, never average over it.
- **A baseline chosen after the fact.** A measurement cannot name an instrument chosen after it ran. Mitigation: the kata's instrument/prediction pair is atomic (`migrations/0066_kata.sql`); C1 keeps the baseline pre-registered.
- **A win inside the noise.** A one-instance "win" is not a win. Mitigation: the baseline declares the noise band and the held-out split; S18's control must hold.
- **A maintained metric.** A stored metric or spend counter drifts from the rows it counts (D37). Mitigation: read-time aggregates only.
- **Self-approval.** The machine must not adopt its own improvement. Mitigation: `kata.adopt` requires an approved gate decided by a different human (`kata_self_approval`).
- **A phantom registration.** C1 is not in `seed/programme.json`; an earlier draft must not cite it as an existing project row. Mitigation: register it as its own act; until then cite only SPEC_V2 §0.5 and §12.
- **Benefit labels.** B1, B3 and B7 are enabling benefit profiles; only B7 is named in a cited document (`docs/plans/T19-decision-forums.md:349`). Mitigation: read B1/B3 labels from the live benefits map at registration; do not invent them.
