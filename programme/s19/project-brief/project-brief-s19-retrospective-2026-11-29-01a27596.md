---
document_id: "01a27596-716b-76ec-b17b-cc60710e9854"
version: 1
title: "Project Brief — S19 (retrospective, 2026-11-29)"
project: "S19"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:40:19.814504+00:00"
---

# Project Brief — S19 Eval Builder (retrospective, 2026-11-28)

## Outcome

A person defines one flow, builds an input set, signs off the inputs, chooses metrics and a grader, signs off the grading, runs a pilot and then a baseline, and reads a report — all against rows, rather than against a `.claude/hillclimb/<flow>/` directory of `results.jsonl`, `traces/` and `report.html`. The outcome is that "did this prompt, model or procedure change help?" has a number with a confidence interval, a per-case transcript behind every score, and a health audit that says whether the number can be believed at all.

## Boundary

S19 owns the eval instrument: cases, metrics, graders, sign-offs, runs, results, traces, reports, audits and interop. It does not own any UI — screens 15–20 are declared for S12 — a model call of its own, model or embedding hosting, the hillclimb loop and cost search (S20), the benchmark instrument (S17/S18), `inference-router` or `billing_service`, or grading paths rather than outcomes for agentic subjects. It also does not own the approval or job primitives it extends: those stay S06's, with one additive nullable column.

## Reuse sources

The plan's source table names S04's `invoke` and `record_bookkeeping` as the one invocation path, S06's `approval` with `uq_appr_pending` and `job` with its dedupe, lease and attempt columns, S10's `completions.create`, S11's `procedure` and `run_step` as trace sources, and S09's `document` and object store as the export sink. From the skill it carries the method and field set verbatim, the audit's checks as construction requirements, and the report schema's column and turn shapes, including the label length rule; it carries none of the file layout as a requirement.

## Inception units

Part A, steps 1–7: the migration and its ledger proof, the domain state machine, the store, the eval and version actions, the case actions with write-only `expected`, the seeded split, and the sign-off actions. Part B, steps 8–12: the case driver, the four runner properties, the jobs and finaliser, the four graders, the served-model assertion and human labelling. Part C, steps 13–17: the report, the audit, the interop round trip, the scope and lock sites, and the gate. Each step names its module and its test target.

## Dependencies

The project's recorded dependencies are S02, S03, S04, S06, S09, S10, S11 and S16. S16's `inference_call` is planned and not built — migration 0024 is reserved and unapplied — so the plan's open question 1 defaults to blocking on S16, with a fallback that records `usage` on the result row and derives cost with the same arithmetic. S19 in turn unblocks S20's hillclimb and the six S12 screens, and S12 cannot build them before the surface exists.

## Acceptance

`acceptance/programme/S19.toml` carries the acceptance, and the plan's §7 twelve-step gate is its content: the ledger, the sign-off index, the run refusal, the answer-key isolation, the held-out wall, the slot, the negative cost column, the controls, the database invariants, the machine-reach refusal, the served lock and the full suite. The manifest's fifteen checks add the lifecycle set this pack supplies. A green product gate is the build lane's to report, not this pack's to claim.

## Capabilities

Five. Author an eval: a flow becomes a draft, a frozen version, cases, metrics and a seeded split. Sign the instrument: a member's build becomes an approved input and grading set. Run and grade: a pilot or baseline becomes scored cases with transcripts. Report and export: raw rows become a confidence interval or a portable bundle. Audit the instrument: a construction review becomes decidable findings. None of the five owns a model call or a second queue.

## Plan

The plan is `docs/plans/slices/S19-eval-builder.md`, seventeen ordered steps across three parts. The project stays active: this brief accompanies the record set and the two declared outputs, and it does not close the project. The product gate, the S16 ledger dependency and the six screens stay open, and the tranche review reads them from the manifest's receipt rather than from this brief.
