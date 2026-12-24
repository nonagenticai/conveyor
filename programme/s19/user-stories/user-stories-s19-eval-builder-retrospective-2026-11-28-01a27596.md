---
document_id: "01a27596-4041-7493-9574-48f63e582785"
version: 1
title: "User Stories — S19 Eval Builder (retrospective, 2026-11-28)"
project: "S19"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:40:08.575445+00:00"
---

# User Stories — S19 Eval Builder (retrospective, 2026-11-28)

## Personas

The eval author is a tenant member holding `evals:write`: they define the flow, write and import cases, choose metrics and graders, and re-freeze a version when the instrument changes. The sign-off approver is a tenant owner or admin holding `evals:approve`: they decide the input, grading, cost and harness gates and start a full run. The eval consumer is an agent principal on `/mcp`, which reads the instrument, cases and results but never a test-split result, a sign-off or an answer key. The auditor is a quality role that starts a construction audit and decides its findings.

## Stories

As an eval author, I want an eval with a frozen version, cases, metrics and a seeded split, so that a change to the instrument is a new version rather than a silent edit. As a sign-off approver, I want the inputs and the grading to be literal pauses, so that I sign a digest rather than a claim. As an eval author, I want a pilot and then a baseline against the same version, so that my first look at the numbers cannot become the baseline by accident. As an eval consumer, I want a report I can recompute, so that a score arrives with a confidence interval, a noise floor and the count of excluded results.

## Scenarios

Scenario 1, @verify=s19-signoff-gate: a run is refused until both the input and grading sign-offs are decided, and the refusal names the missing gate. Scenario 2, @verify=s19-stale-signoff: an edit after a decided sign-off voids it, and the next run is refused. Scenario 3, @verify=s19-second-pending: a second pending sign-off on the same gate is refused by the partial unique index. Scenario 4, @verify=s19-answer-key: the subject input carries no expected bytes and no case-list view or export returns them. Scenario 5, @verify=s19-heldout: an agent principal reads the instrument but never a test-split result. Scenario 6, @verify=s19-slot: a failed attempt writes eval_attempt_error and leaves the slot empty.

## Verify

The verifying commands are the plan's §7 suite names: `eval_signoff_gate`, `eval_signoff_idx`, `eval_isolation`, `eval_heldout`, `eval_slot` and `eval_controls`, plus the registry suite's `no_eval_signoff_or_answer_key_action_is_machine_reachable`. The plan records them in its historical `rbuild` form, written before the 2026-11-20 owner direction retired local compilation; today the compile and lint verdict comes from the repository's GitHub-hosted preflight and the PR's CI, and every libtest filter is listed by exact name before it is run because a filter that selects zero tests exits zero.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #13 — S19 — one ledger-derived accounting model and the Tier-3 auditor
  - #31 — S19: the Tier-3 per-case LLM auditor
  - #952 — programme: tranche 8 — S06d, S13, S19 packs, readiness and S13's workflow catalogue
- This document's published page: `docs/design/docs/output-01a22940-50e1-709e-8b86-cb1d0e3da4de.html`.

## Notes

- Scope: the stories of S19 — Eval builder; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
