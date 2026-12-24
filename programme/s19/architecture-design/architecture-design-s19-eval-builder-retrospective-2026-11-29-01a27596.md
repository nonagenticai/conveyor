---
document_id: "01a27596-3fae-76ad-ba91-21e3e21f0d4f"
version: 1
title: "Architecture Design — S19 Eval Builder (retrospective, 2026-11-29)"
project: "S19"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:40:07.959257+00:00"
---

# Architecture Design — S19 Eval Builder (retrospective, 2026-11-29)
## Context and boundary

In scope are the ten tables, the `approval.eval_id` column and its partial unique index, the thirty-three actions, the `evals:read`, `evals:write` and `evals:approve` scopes, the seven events, the four jobs (`eval.case.run`, `eval.run.tick`, `eval.reap`, `eval.prune`), the three built-in versioned prompts, and screens 15–20 declared so S12 cannot invent them. Out of scope are any UI built here, any model call of S19's own — the runner invokes a registered action and never reconstructs a request…

The boundary is the member's own product surface and the record rows this rework writes; no other project's files are touched.

## Aggregates, tables and actions

The design is the delivered one: the member's product surfaces named in the SoAW, the register and WBS rows the factory writes, and the actions the acceptance manifest exercises. The acceptance checks are: S19-project; S19-baseline; S19-charter; S19-contract; S19-review; S19-waivers; S19-pi-cadence; S19-pi-plan; S19-pi-objectives; S19-lessons; S19-wsjf; S19-demo-credits; S19-product; S19-artefact-standard; S19-rework.

## Decisions

S19 delivers the eval builder as product rows: the ten tables of §2.19 under forced row-level security; the `approval.eval_id` column and `uq_appr_eval_pending`; thirty-three actions across three scopes; seven events; four jobs; three built-in versioned prompts; and screens 15–20 declared for S12. It commits to one invocation path through S04's engine, one model call through S10, sign-offs as S06 approval rows, the answer key structurally unreachable, and cost derived from the inference ledger with no eval cost column.

The Phase-G review level is `compliant`: This retrospective Phase-G review records the level compliant for the record set this pack supplies at the 2026-11-28 snapshot under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The open packages it discharges are std-pmp-change-control-s19:S19 and std-pmp-project-baseline-s19:S19 (P0); std-pmp-project-registers-s19:S19; std-togaf-delivery-contract-s19:S19; the four delivery-standard packages std-delivery-user-stories-s19:S19, std-delivery-acceptance-criteria-s19:S19, std-delive…

## Acceptance

The gate is the plan's §7 twelve-step sequence: ten tables row-level-security forced and migration 0026 present in `_sqlx_migrations`; a second pending sign-off refused by `uq_appr_eval_pending`; no run without both sign-offs, with the refusal naming the missing gate and an edit voiding a decided sign-off whose artifact digest no longer matches; the subject input type carrying no `expected` bytes; the held-out wall enforced by access rather than by a prompt; a failed attempt unable to occupy its `(case, rep)` slot; cost derived with a negative column count asserting no eval table has a cost co…

## Architecture artefacts

- Stakeholder Map — S19 Eval Builder (Phase A)
- Driver/Goal/Objective Catalog — S19 Eval Builder (Phase A)
- Requirements Catalog — S19 Eval Builder (Phase A)
- Solution Concept Diagram — S19 Eval Builder (Phase A)
- Business Capability Map — S19 Eval Builder (Phase B)
- Data Entity/Data Component Catalog — S19 Eval Builder (Phase C)
- Technology Standards Catalog — S19 Eval Builder (Phase D)
