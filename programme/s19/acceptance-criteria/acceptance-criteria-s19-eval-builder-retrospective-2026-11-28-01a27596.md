---
document_id: "01a27596-407b-7441-b7fc-d51f5edfc7f6"
version: 1
title: "Acceptance Criteria — S19 Eval Builder (retrospective, 2026-11-28)"
project: "S19"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:40:07.605877+00:00"
---

# Acceptance Criteria — S19 Eval Builder (retrospective, 2026-11-28)

## Scenarios

Scenario 1, @verify=s19-schema: the ten eval tables are row-level-security forced and migration 0026 is present and successful in `_sqlx_migrations`. Scenario 2, @verify=s19-signoff-index: a second pending sign-off on the same eval gate is refused by `uq_appr_eval_pending`, not by a check-then-insert. Scenario 3, @verify=s19-run-refused: no run starts without both sign-offs, the refusal names the missing gate, and an edit voids a decided sign-off whose artifact digest no longer matches. Scenario 4, @verify=s19-answer-key: the subject input type carries no `expected` field and no view or export returns it. Scenario 5, @verify=s19-heldout-wall: the held-out half is enforced by the `evals:approve` scope, and an agent reads the instrument but never the held-out half. Scenario 6, @verify=s19-attempt-slot: a failed attempt cannot occupy its `(case, rep)` slot and its error row survives a later success. Scenario 7, @verify=s19-cost-derived: no eval table has a cost column, asserted as a negative column count. Scenario 8, @verify=s19-controls: the oracle scores near 100 percent, the null near 0 percent, an induced error is a classified attempt and the judge fails its three known negatives. Scenario 9, @verify=s19-invariants: the variant grammar, the grade-object shape and the label length are database invariants. Scenario 10, @verify=s19-machine-reach: no answer-key or sign-off action is machine-reachable. Scenario 11, @verify=s19-served-lock: the served surface matches `served-spec.lock.json`. Scenario 12, @verify=s19-gate: fmt, clippy with warnings denied, and the whole suite pass.

## Verify commands

The plan's §7 pairs each scenario with a test binary: `eval_schema`, `eval_signoff_idx`, `eval_signoff_gate`, `eval_isolation`, `eval_heldout`, `eval_slot`, `eval_constraints`, `eval_controls` and the registry suite, ending with the OpenAPI lock check and the full gate. The commands are recorded in the plan's historical `rbuild` form; the current route is the GitHub-hosted preflight for the compile and lint verdict and `cargo-guard.py` on m4 for interactive work. A libtest filter must be listed by exact name first, because a filter that matches zero tests exits zero and would read as a pass.

## Results

The record at the pinned snapshot carries the project row with `measured_status` built against a plan status of planned, and the ten eval tables, the actions and the modules are the state the plan describes. This pack does not claim a fresh execution of the twelve-step gate: the manifest `acceptance/programme/S19.toml` is the acceptance and the build lane's preflight is the compile verdict. The results this review records are the record set's existence and consistency with the plan, not a green product gate re-run for the pack.

## Status

S19 stays active. The twelve product scenarios above remain the build lane's acceptance and are not discharged by authoring this pack; what the pack discharges is the record gap — the charter, the baseline, the artefact set, the registers, the contract, the WBS, the two declared outputs and the Phase-G review. A tranche review that reads this pack must read the manifest's receipt for the product state and must not read this Status section as a closure.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #13 — S19 — one ledger-derived accounting model and the Tier-3 auditor
  - #31 — S19: the Tier-3 per-case LLM auditor
  - #952 — programme: tranche 8 — S06d, S13, S19 packs, readiness and S13's workflow catalogue
- This document's published page: `docs/design/docs/output-01a22940-606c-7497-95c7-99f00ba42fea.html`.
