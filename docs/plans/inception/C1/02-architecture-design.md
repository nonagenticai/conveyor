# C1 — Architecture design

Project: C1 — Measurement and improvement (the CMMI-5 loop) · Track: v2 · Tranche: 15 · Plan: `docs/SPEC_V2.md` §12 C1
Baseline: 2026-12-13, measured against `docs/plans/slices/S18-kata-improvement.md`, `docs/plans/slices/S20-eval-hillclimb.md` and `docs/design/STUDIO-SPEC.md:633`.

- **Status:** draft
- **Version:** 1
- **Author / date:** conveyor programme session / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** C1 — Measurement and improvement · plan `docs/plans/maturity/C1-measurement-and-improvement.md` · tranche 15
- **Rationale:** define the to-be architecture for the CMMI-5 loop — aggregates, tables and actions, decisions, acceptance and the artefact set.
- **Published document:** pending — this file is the draft body.
- **Contract:** pending
- **ADM phase / plateau:** Preliminary / HLD
- **Entries:** context and boundary; aggregate/table/action rows; decisions; acceptance scenarios; artefact set.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0.5, §9.3–§9.4, §12 C1 and D85–D86; realizes the loop over the existing instruments; depends on T11, S17–S21, T5 and T12.
- **Links:** `docs/SPEC_V2.md` §0.5, §9.3, §9.4, §12; the project plan; sibling inception documents.

## Context and boundary

C1 is the measurement-and-improvement capability that sits above the existing instruments and
drives them as one standing loop. It owns no instrument, no metrics store and no decision store.
Every fact it reports is read from an owner row; every write is an existing action, or the one
proposed baseline family if C1-D1 proves it necessary.

The boundary is the six configuration subjects — roles, jobs, processes, procedures, prompts and
tools — and the four loop stages:

```
deviation (metrics / eval / benchmark) → causal analysis (kata.analyse)
  → versioned configuration change (kata.propose → procedures/processes/jobs/prompts/tools)
  → held-out evaluation (benchmark_runs.compare / eval_climbs.compare, exact McNemar)
  → adoption decision (kata.adopt gate + decision) → production version → metrics
```

C1 adds no second runtime and no private path. It is a consumer of the public action registry
(S18 decision 1, S20), so the UI and the loop call the same actions. A second instrument decision
— one McNemar, one instrument implementation — is inherited, not reopened.

## Aggregates, tables and actions

| Aggregate | Owner | Table or symbol | Actions driven | State |
|---|---|---|---|---|
| Roles and jobs | T0 | `job_catalogue`, `job_release`, `job_binding` (`migrations/0040_organisation.sql`); `job` (`migrations/0001_platform.sql`) | `jobs.*`, `job_bindings.*` | built |
| Processes | V2 spine | `process_map` | `processes.*` | built |
| Procedures | T16/spine | `procedure`, `procedure_step` | `procedures.*` | built |
| Prompts | S21 | `prompt` | `prompt_recipes.*`, `prompt_audits.*` | built |
| Tools | T13 | `tool`, `tool_binding`, `tool_call` (`migrations/0055_tool_platform.sql`) | `tools.*` | built |
| Benchmark instrument | S17 | `benchmark_suite`, `benchmark_instance`, `benchmark_run`, `benchmark_case` (`migrations/0025_s17_benchmark.sql`) | `benchmark_runs.*` | built |
| Eval instrument | S19/S20 | `eval*`, `eval_climb` (`migrations/0026_s19_eval.sql`, `0029`) | `evals.*`, `eval_runs.*`, `eval_climbs.*` | built |
| Kata loop | T5 | `kata`, `kata_get`, `kata_measurement` (`0066`); `kata_adoption`, `kata_revert` (`0067`); `kata_candidate`, `kata_propagation` (`0094`) | `kata.*` | built |
| Metrics | T11 | `metric_threshold`, `metric_reconciliation` (`migrations/0059_metrics.sql`) | `metrics.*` | built — no stored metric |
| Decision | T2 | `decision` (`migrations/0046_decision_ladder.sql`) | `decisions.*`, `ladder.*` | built |
| Process-performance baseline | C1 | `improvement_baseline` — **proposed, not built** | `improvements.baseline_*` — proposed | proposed |

C1's only writes are through existing action families, plus the proposed baseline family if the row
is confirmed. The proposed `improvement_baseline` exists only if a baseline cannot be composed from
a promoted `benchmark_run`, an `eval_run` and a `kata` measurement; the build must prefer reuse.

## Decisions

**D1 — The loop consumes the action registry, not SQL.** A C1 job calls the same actions a person
does (`metrics.*`, `kata.*`, `benchmark_runs.*`, `eval_climbs.*`, `decisions.*`). Alternative: a
private read of the ledgers. Consequence: the UI and the loop cannot drift; a held-out case is
never read by the loop.

**D2 — One instrument per measurement; one McNemar.** The kata pins an instrument version (eval,
benchmark or contract) and the comparison reuses `crates/domain/src/benchmark/mcnemar.rs`. A second
test implementation would be a silent divergence in a published number. Consequence: a
non-comparable pair is refused `409 not_comparable`, never averaged.

**D3 — The baseline is a versioned reference, not a stored metric.** A baseline names an instrument
version, the held-out split digest, the noise band and the `metric_threshold` version; the metrics
are computed at read time (D37). Consequence: nothing to drift; an old level can be re-derived
exactly.

**D4 — The causal analysis is the kata's analyse Get plus `kata.problem`.** No second causal
record. Consequence: the deviation, the instrument and the observed signal live on one immutable
Get; a second record would be a second truth.

**D5 — Adoption is a person's gate, recorded as a decision.** `kata.adopt` requires an approved gate
decided by a different human (`crates/actions/src/kata.rs::kata_adopt`), and the choice lands on a
`decision` row. Consequence: self-approval is refused (`kata_self_approval`); a machine cannot
adopt its own improvement.

**D6 — C1 is standing, not a campaign.** The trigger is a recorded deviation crossing its band; the
loop opens a causal analysis without a person remembering to. Consequence: the programme read model
must report the loop's state per subject from rows.

## Acceptance

The gate, verbatim from SPEC_V2 §12 C1:

> a configuration change names its instrument, held-out case and noise band; a measured deviation
> opens a causal analysis whose conclusion is a versioned change; adoption is a decision with
> before/after evidence; a change without an instrument is refused

| Clause (deliverable) | Scenario | Verify (to create at the unit) |
|---|---|---|
| C1-D1 baseline | a baseline names the instrument, split digest and noise band; a change with no baseline is refused | `*_baseline_names_instrument_and_band` |
| C1-D2 causal analysis | a deviation opens a causal analysis; a candidate before the hypothesis is refused | `*_deviation_opens_causal_analysis` |
| C1-D3 versioned change | a change pins before/after and the instrument; a non-comparable pair is refused; a regression reverts | `*_versioned_change_is_held_out` |
| C1-D4 adoption | adoption needs a before/after pair and a different human; self-approval is refused | `*_adoption_has_before_after_and_gate` |
| §9.3 guardrails | an instrument change voids its sign-offs; a kata cannot approve its own adoption | covered by the kata and eval gates |

No test is claimed to pass here; a grep is not evidence.

## Architecture artefacts

**PSA set at inception (ADM Preliminary).**

*Principles applied (SPEC_V2 §3).*

| Principle | Application |
|---|---|
| AP-11 one record per fact | joins owner rows; no second metrics or decision store |
| AP-01 rule → laya → generation → human | the adoption gate is a human gate; the loop never self-approves |
| AP-02 / AP-03 | card, action, evidence; the executor does not approve its own work |
| AP-08 / AP-09 | every call is ledgered and budgeted; the baseline is derived, never maintained |

*Requirements:* R1 baseline (§12 C1, D85); R2 causal analysis (§9.4); R3 held-out evaluation
(§9.3); R4 adoption decision (§9.3, D86); R5 no second store (§10.1, D37); R6 the loop consumes the
registry (S18/S20).

*Stakeholder map* (R responsible, A accountable, C consulted, I informed).

| Stakeholder | Baseline | Causal analysis | Change | Adoption | Report |
|---|---|---|---|---|---|
| SRO | A | I | I | A | A |
| quality manager | R | R | C | C | R |
| BCM | C | I | I | C | C |
| kata role | C | R | R | C | I |
| platform owners (roles/jobs/processes/prompts/tools) | C | C | R | I | I |

*Driver / goal / objective.*

| Driver | Goal | Objective |
|---|---|---|
| Configuration is not measured | one baseline per subject | C1-D1 green against one instrument version |
| Improvement is occasional | a standing CMMI-5 loop | a deviation opens a causal analysis from rows |
| Adoption could be self-served | a before/after adoption decision | `kata.adopt` gate + `decision` row |

*Solution concept — edges.*

| Source | Edge | Target |
|---|---|---|
| metrics / eval / benchmark deviation | opens | `kata.analyse` |
| causal analysis | proposes | `kata.propose` → versioned subject |
| versioned change | measured on | `benchmark_runs.compare` / `eval_climbs.compare` |
| measurement | decides | `kata.adopt` gate → `decision` |
| adoption | becomes | production version → `metrics.*` |

**HLD set.** The high-level design is the six-subject boundary, the four-stage loop and the reuse
table above. The typed catalogue, the data view (owner rows and the one proposed row), the
application view (action families) and the technology view (the existing ledgers) are drafted here
and published as this project's architecture documents at build. Common metadata for each artefact
follows the standard; a future claim in any of them is phrased as plan, and a current-state row
cites `path:symbol` only where the path exists.
