---
document_id: "01a26644-613c-71b3-9a86-2168496c7680"
version: 1
title: "Evidence — S19 Eval builder"
project: "S19"
unit: "S19"
category: "evidence"
published_at: "2026-12-11T18:14:07.870039+00:00"
---

# Evidence — S19 Eval Builder (retrospective, 2026-11-28)

## Claim

S19 delivers the eval builder as an ordinary product surface: a versioned instrument with cases, metrics and graders; two literal sign-offs on the one approval primitive; a per-case driver that invokes through the action engine and never reconstructs a request; pilot and baseline runs with per-case transcripts; a report with a confidence interval, a noise floor and derived cost; and a construction audit. The answer key is structurally unreachable, the held-out half is enforced by the `evals:approve` scope, and cost is derived from the inference ledger with no eval cost column.

## Evidence

`acceptance/programme/S19.toml` is the manifest of record with fifteen checks. The plan's §7 names the proofs: `eval_schema` for the ten tables and migration 0026 in the ledger, `eval_signoff_idx` for the partial unique index, `eval_signoff_gate` for the two-gate refusal and the stale-digest void, `eval_isolation` for the absent `expected` field, `eval_heldout` for the access wall, `eval_slot` for the earned slot, `eval_constraints` for the invariants and the negative cost column, `eval_controls` for the oracle, null and judge negatives, the registry suite for the machine-reach refusal, and the OpenAPI lock check. The modules are `crates/domain/src/eval`, `crates/store/src/eval` and `crates/actions/src/eval`, with the read routes in `crates/api/src/eval.rs` and four worker arms.

## Verification

The manifest is read at the pinned snapshot through the programme record, and the Phase-G review reads the same receipt. The plan's `rbuild` commands are the historical gate: since the 2026-11-20 owner direction retired local compilation, the compile and lint verdict comes from the repository's GitHub-hosted preflight and the PR's CI, with `cargo-guard.py` on m4 only for interactive work. Every libtest filter is listed by exact name first, because a filter that selects zero tests exits zero and would read as a pass; a piped command's exit status is the pipeline's, so the gate log is captured to a file.

## Links

The source of truth is `docs/plans/slices/S19-eval-builder.md`; the acceptance is `acceptance/programme/S19.toml`; the artefact set is indexed by the architecture-artifact document in this pack; the four delivery-standard documents sit beside it. The open packages the pack answers are named in the Phase-G review's findings, including the PMP and TOGAF keys and the tranche-8 cards for declared outputs and the WBS.

## Gap

The project stays active and this pack does not close it. S16's `inference_call` is planned and not built, so cost derivation follows the plan's open question 1 and has no ledger source at the snapshot. The six screens 15–20 are S12's and are not built here; the hillclimb and cost search are S20's; and `project_in_unauthorised_tranche:S19` needs the programme owner's tranche decision, which no content pack can supply. No green product gate and no deployed receipt are claimed.
