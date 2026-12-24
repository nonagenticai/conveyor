---
document_id: "01a27afb-4b9f-744c-ac28-a626a24ae4af"
version: 1
title: "S21 — Closure review (record completed, 2026-12-04)"
project: "S21"
unit: ""
category: "closure-review"
published_at: "2026-12-15T18:35:58.563382+00:00"
---

# Closure Review — S21 Message construction (the compiled prompt)

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| A required source fails by name before a model call | Met in the delivered head's CI | `crates/domain/tests/prompt_memory.rs` and the readiness tests |
| The same recipe and facts compile byte-identically | Met in the delivered head's CI | `prompt_memory.rs::the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash` |
| Changing the card changes the hash; an unrelated tenant's card does not | Met in the delivered head's CI | the same hash test, plus the tenant-scoped store read and its RLS suite |
| An over-budget section refuses with the measurement | Met in the delivered head's CI | `prompt_compile.rs`, `prompt_memory.rs` and `prompt_request.rs` budget tests |
| The prompt audit names the compiled text by `(prompt_ref, prompt_sha256)` | Met in the delivered head's CI | `crates/api/tests/copilot_identity.rs` |
| The build-step receipts | Receipts checked in for steps 3–11; the offline gate command is in the plan's `## Gate` | `docs/evidence/S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md`, `S21-EXECUTION.md`, `T0-RELEASE-LAYERS.md`; `bash scripts/ci/tests/licence_gated_proofs.sh` |
| The live model and laya proofs | Script checked in; recorded run receipt absent | two `#[ignore]`d tests in `internal_agent_runtime`; `S21-RUN.md` records the run blocked on a caller licence |

The plan has no single gate section; its acceptance is §9 and the per-step receipts. The compiled
prompt, the executor, the applying gate, the work-package run, the episodic memory, the Request
source, the handoff, the L1 laya gate and the release layers are present at the head. The live
register carries no open rework package for S21.

## Evidence

- `migrations/0030_prompt_catalogue.sql`, `0031_s21_prompt_budget.sql`, `0032_s21_plan_outputs.sql`,
  `0062_s21_prompt_selection.sql`, `0071_ladder_option_sets.sql` and `0074_organisation_layers.sql`;
  the `prompt`, `prompt_section`, `decision_option_set`, `decision_option_set_option` and
  `organisation_layer` tables — present at the head.
- `crates/domain/src/{prompt,plan,prompt_audit,ladder}.rs`; `crates/store/src/{prompt,memory,run}.rs`;
  `crates/actions/src/prompt/*`, `executor/*` and `memory/*` — present at the head.
- The checked-in test targets and the per-step receipts above.
- Statement of Architecture Work and Delivery Contract — live, board-approved; Phase-G compliance
  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework
  packages.

## Open items

None. Former open item 1 (the two live model and laya proofs) is delivered: with 1-day licence tokens on tenant `nonagentic` (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green at deployed `fa3f6da2fb` (2 passed, 0 failed, 89.25 s; `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK). Former items 2 and 3 are delivered as recorded on 2026-12-14: `docs/plans/slices/S21-message-construction.md` §Gate carries `bash scripts/ci/tests/licence_gated_proofs.sh`, and the marker test exists at `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`. No open item remains for S21.

## Decision

Close the S21 rework project. The five §9 acceptance criteria are checked in and run in CI, the
step receipts are in the tree, the architecture contracts and Phase-G review are live, and the
rework register is zero. The blocked live model/laya proof, the absent gate section and the
lane-refusal residual are recorded as open items, not fabricated as passes.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.

## Evidence added 2026-12-14

- Former item 2 (no `## Gate`): `docs/plans/slices/S21-message-construction.md` §Gate carries one
  reproducing command, `bash scripts/ci/tests/licence_gated_proofs.sh`, asserted by `receipts_check.py licence`.
- Former item 3 (v1-p66-1 marker): the marker test exists at
  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`
  (`card_unassigned`), named in `v1-conformance-findings.json`'s `v1-p66-1.resolved_by`.
- Open item 1 remains: the two live legs are GATED on the owner-minted sealed
  `inference.token`/`laya.token` (#2237 P5).

## Evidence added 2026-12-15

- Former item 1 (the two live proofs) delivered: with 1-day licence tokens on tenant `nonagentic`
  (inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4`, laya
  `01a1e252-ae03-7306-bb48-a82cd9dd76f3`), `internal_agent_runtime --ignored` ran both legs green
  at deployed `fa3f6da2fb`: `the_live_run_executes_against_the_real_router_and_laya ... ok` and
  `the_live_model_executes_the_compiled_prompt ... ok` (2 passed, 0 failed, 89.25 s). Provider
  responses and requests: `docs/evidence/rel3-model-leg.json`,
  `docs/evidence/rel3-router-laya-leg.json`; receipt
  `docs/evidence/receipts/2237/S21-live-legs.md`; `verify-claims.py --claim REL.3` OK;
  `docs/evidence/receipts/2094/P2-licence-gated.md` MEASURED; `licence_gated_proofs.sh` green.
