# C1 — Measurement and improvement (project brief)

- **Status:** draft
- **Version:** 1
- **Author / date:** conveyor programme session / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** C1 — Measurement and improvement (the CMMI-5 loop) · plan `docs/plans/maturity/C1-measurement-and-improvement.md` · tranche 15
- **Rationale:** state the inception basis for C1 — the conveyor must measure its own configuration (roles, jobs, processes, procedures, prompts, tools) and run the CMMI-5 improvement shape as a standing capability, not an occasional campaign (SPEC_V2 §0.5, D85–D86).
- **Published document:** pending — this file is the draft body; publication is a separate act.
- **Contract:** pending
- **ADM phase / plateau:** Preliminary / HLD
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0.5, §9.3–§9.4, §12 C1 and D85–D86; realized by the C1 units at build (none authorised here); reuse sources below; depends on T11, S17–S21, T5 and T12.
- **Links:** `docs/SPEC_V2.md` §0.5, §9.3, §9.4, §12; `docs/plans/maturity/C1-measurement-and-improvement.md`; `01-inception-analysis.md`; `02-architecture-design.md`.

## Outcome

The conveyor measures its own configuration — roles, jobs, processes, procedures, prompts and tools
— with the instruments it already has, and runs the CMMI-5 loop as a standing capability: a
process-performance baseline, a causal analysis on the measured deviation, a versioned
configuration change evaluated on a held-out instrument, and an adoption decision with before/after
evidence (SPEC_V2 §12 C1).

## Boundary

**In:** the six configuration subjects; the baseline record per subject; the causal-analysis
record on a deviation; the held-out evaluation of a versioned change; the adoption decision and its
evidence; the standing trigger that opens the loop when a metrics or instrument reading crosses its
band.

**Out:** a second metrics store, a second decision store or a stored metric (D37); a new model
vendor; a second instrument, executor or McNemar implementation; video and render production (D7,
§0.6); CMMI appraisal or certification.

C1 adds no private path. It consumes the action registry, writes only through existing action
families (or the one proposed baseline family, if proved necessary), and adds no second runtime.

## Reuse sources

- `crates/actions/src/kata.rs` — the kata family; `kata.measure` held-out, `kata.adopt` gate.
- `migrations/0066_kata.sql`, `migrations/0067_kata_gate.sql`, `migrations/0094_kata_union.sql`, `migrations/0116_kata_contract_instrument.sql` — the kata rows, the candidate/propagation records and the instrument kinds.
- `migrations/0025_s17_benchmark.sql` + `crates/actions/src/benchmark/` + `crates/domain/src/benchmark/mcnemar.rs` — the benchmark and the one exact test.
- `migrations/0026_s19_eval.sql` + `crates/actions/src/eval/` — the eval version, split, metrics and noise floor.
- `migrations/0029_s20_eval_climb_report.sql` + `crates/actions/src/eval/climbs.rs` — the hillclimb round.
- `migrations/0059_metrics.sql` + `crates/actions/src/metrics/mod.rs` — read-time metrics and versioned thresholds.
- `migrations/0046_decision_ladder.sql` — the decision row.
- `migrations/0002_domain.sql` — the run and run_step evidence.
- `docs/design/STUDIO-SPEC.md` §"Evaluation from every object" (`:633`) — the subject table.
- `docs/plans/slices/S18-kata-improvement.md` and `docs/plans/slices/S20-eval-hillclimb.md` — the loop shape C1 makes standing.

## Inception units

1. `inception-analysis` — `01-inception-analysis.md` (this set; draft).
2. `architecture-design` — `02-architecture-design.md` (this set; draft).

Both are drafts. The inception gate is met only when they are published; this set authorises no
tranche and claims no completion.

## Dependencies

Typed from SPEC_V2 §12: **T11** (metrics, metering and maturity), **S17** (benchmark harness),
**S18** (kata continuous improvement), **S19** (eval builder), **S20** (eval hillclimb), **S21**
(message construction and prompt budget), **T5** (the kata on the V2 spine) and **T12** (the
one-organisation acceptance loop). C1 starts after T11 and S17–S21; T12 consumes C1's findings
rather than blocking it.

## Acceptance

The project gate, verbatim from SPEC_V2 §12 C1:

> a configuration change names its instrument, held-out case and noise band; a measured deviation
> opens a causal analysis whose conclusion is a versioned change; adoption is a decision with
> before/after evidence; a change without an instrument is refused

At inception, the acceptance is the published analysis and design pair, not yet satisfied. At
build it is the four C1-D acceptance lines in the project plan, each proved by a named test.

## Capabilities

`quality_manager` owns the project and the standard; the `kata` role improves; the SRO accepts the
adoption. Measurement stays with `metrics.*`; the loop is a consumer of the registry and owns no
second store.

## Plan

`docs/plans/maturity/C1-measurement-and-improvement.md`; deliverables C1-D1–D4 (baseline, causal
analysis, versioned change evaluation, adoption decision); tranche 15; ADM Preliminary / HLD. No
unit is authorised by this brief.
