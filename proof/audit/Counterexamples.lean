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

The one `contradicted` acceptance scenario in `proof/audit/verdicts.json` is `svc-31.2`: the
`lead.capture` handler (#2377 U3) accepts a lead with no consent record or accountable owner and
writes the lead card and `lead_capture` row instead of refusing 422. It is a defect in validation
and persistence outside those pure functions, witnessed by
`python3 proof/audit/witnesses/proof_bridge.py svc-31.2`. The eleven #2581 defects were fixed by
#2718 and reclassified `extraction-wall`.

When a future defect contradicts an extracted decision function, add the theorem here over the
Aeneas translation (`import ProofCore`) and list it on that verdict's `counterexample` field.
-/
