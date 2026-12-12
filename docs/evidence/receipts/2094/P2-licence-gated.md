# P2 receipt — the licence-gated proofs and the S21 gate

Unit: conveyor#2094 · measured 2026-12-10. The two live legs and the S21 residual are recorded
here; a leg that cannot run names its refusal and the exact command.

## P2.1 — the two licence-gated legs

The 2026-11-22 attempt is recorded in `docs/evidence/S21-RUN.md`: the router is reachable, but a
throwaway tenant has no sealed `inference.token`/`laya.token`, and minting one is a production
licensing act. The owner-approved chain is #2084.

<!-- leg: model-leg -->
### model leg — a real provider response under a sealed token

- Status: GATED
- Prerequisite: a fresh scratch tenant minted through the owner-approved chain (#2084) carrying a
  sealed `inference.token`; the model leg's ignored test reads it from the environment.
- Command: the model leg's `#[ignore]`d test from its doc comment, run with the sealed token in
  the environment, at the deployed revision; it records the request, the provider response and
  the token tenant.
- Refusal recorded: "the router is reachable, but a throwaway tenant has no sealed
  `inference.token`/`laya.token`, and minting one is a production licensing act"
  (`docs/evidence/S21-RUN.md`). The claim row `REL.3` is owned by the claims lane (#2071); the
  re-probe follows when that row exists.

<!-- leg: router-laya-leg -->
### router-plus-laya leg — the full router and laya bridge

- Status: GATED
- Prerequisite: the same scratch tenant's sealed `laya.token` plus the router token; the laya
  bridge must be reachable from the tenant.
- Command: the router-plus-laya ignored test from its doc comment, run with both sealed tokens in
  the environment, recording the request, the provider response and the token tenant.
- Refusal recorded: the 2026-11-22 attempt was blocked on a caller licence; the throwaway tenant
  had no sealed token (`docs/evidence/S21-RUN.md`). Same `REL.3` claim-row ownership: #2071.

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
