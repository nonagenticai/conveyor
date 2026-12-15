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

No `contradicted` acceptance scenario remains in `proof/audit/verdicts.json`: the eleven #2581
defects were fixed by #2718 and reclassified `extraction-wall` (persistence, transport/status-code
mapping, validation or orchestration outside the extracted pure functions).

When a future defect contradicts an extracted decision function, add the theorem here over the
Aeneas translation (`import ProofCore`) and list it on that verdict's `counterexample` field.
-/
