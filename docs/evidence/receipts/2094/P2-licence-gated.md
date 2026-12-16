# P2 receipt — the licence-gated proofs and the S21 gate

Unit: conveyor#2094 · measured 2026-12-10. The two live legs and the S21 residual are recorded
here; a leg that cannot run names its refusal and the exact command.

## P2.1 — the two licence-gated legs

The 2026-11-22 attempt is recorded in `docs/evidence/S21-RUN.md`: the router is reachable, but a
throwaway tenant has no sealed `inference.token`/`laya.token`, and minting one is a production
licensing act. The owner-approved chain is #2084.

<!-- leg: model-leg -->
### model leg — a real provider response under a sealed token

- Status: MEASURED (2026-12-15, deployed `fa3f6da2fb`, #2237)
- Command: `CONVEYOR_EXTERNAL_INFERENCE_URL=http://127.0.0.1:38150 CONVEYOR_LIVE_MODEL=tier-medium CONVEYOR_LIVE_INFERENCE_TOKEN=<1-day licence token on tenant nonagentic inference-router licence 01a1e15d-f642-7793-b794-4a22f67b20d4> internal_agent_runtime --ignored the_live_model_executes_the_compiled_prompt`
- Output: `test the_live_model_executes_the_compiled_prompt ... ok`; 2 passed / 0 failed (89.25 s), provider response `tier-medium` with `total_tokens 44`; receipt `docs/evidence/rel3-model-leg.json` and `docs/evidence/receipts/2237/S21-live-legs.md`.

<!-- leg: router-laya-leg -->
### router-plus-laya leg — the full router and laya bridge

- Status: MEASURED (2026-12-15, deployed `fa3f6da2fb`, #2237)
- Command: `CONVEYOR_EXTERNAL_INFERENCE_URL=http://127.0.0.1:38150 CONVEYOR_EXTERNAL_LAYA_URL=https://api.nonagentic.ai/laya CONVEYOR_LIVE_MODEL=tier-medium` with 1-day licence tokens on tenant `nonagentic` inference-router `01a1e15d-f642-7793-b794-4a22f67b20d4` and laya `01a1e252-ae03-7306-bb48-a82cd9dd76f3`, `internal_agent_runtime --ignored the_live_run_executes_against_the_real_router_and_laya`
- Output: `test the_live_run_executes_against_the_real_router_and_laya ... ok`; laya `accept` score 0.8159; receipts `docs/evidence/rel3-router-laya-leg.json` and `docs/evidence/receipts/2237/S21-live-legs.md`.

## P2.2 — the S21 verdict and the v1-p66-1 marker

- **S21 `## Gate`**: this unit adds the section to
  `docs/plans/slices/S21-message-construction.md`. One named command reproduces the slice's
  offline verdict: `bash scripts/ci/tests/licence_gated_proofs.sh`. The live verdict remains the
  two recorded runs above.
- **v1-p66-1's delivery-card marker**: the lane-refusal clause ("moving a delivery card into a
  work lane without a binding is refused 422") names a marker test that **exists in the tree**:
  `crates/actions/tests/card_handoff.rs::moving_an_unbound_delivery_card_into_active_is_refused`.
  It landed in `fa0ba44ac` (2026-11-28), an ancestor of both `origin/main` and the deployed
  revision, and the row's `resolved_by.test` names it. No edit to the live findings ledger is
  made by this unit; the existing named test is the marker the clause requires.
