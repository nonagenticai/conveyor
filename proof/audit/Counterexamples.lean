/-!
# Counterexamples for the #2581 conformance audit

This file is the Lean home for `¬ criterion` theorems over extracted pure functions, required
for a `contradicted` scenario whose subject is a pure decision leaf.

**Measured at the lane head: no such counterexample applies.**

The extracted functions in `proof/extracted/ProofCore.lean` (and the theorems in
`proof/Proof.lean`) cover:

* `Step.requires` (`PROOF-ORDER`),
* `RunStatus.may_transition_to` / `is_terminal` (`WAVE1-RUN-STATUS`),
* `conveyor_proof_core.decide` over `ApprovalStatus`/`DecisionKind` (`WAVE1-APPROVAL`),
* `conveyor_proof_core.tolerated` over `AppliedVersionCase` (`WAVE1-VERSION`).

No acceptance scenario in `proof/audit/verdicts.json` is `contradicted` at this head. The eleven
#2581 defects were fixed by #2718 and reclassified `extraction-wall`; `svc-31.2` is also
`extraction-wall` — its contract binds `lead.intake`, whose handler refuses a lead with no
recorded consent or accountable seat with 422 (`crates/actions/src/campaign.rs`), proved by
`crates/actions/tests/campaign_lead.rs::a_lead_without_consent_or_owner_is_refused`. The former
`lead.capture` witness was retired with the reclassification.

When a future defect contradicts an extracted decision function, add the theorem here over the
Aeneas translation (`import ProofCore`) and list it on that verdict's `counterexample` field.
-/
