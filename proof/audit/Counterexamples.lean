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

The twelve `contradicted` acceptance scenarios in `proof/audit/verdicts.json` are defects in
persistence, transport/status-code mapping, validation or orchestration outside those pure
functions:

| verify | defect | witness (fails at lane head) |
|---|---|---|
| `svc-01.3` | If-Match refusal returns 412, not 409 | `proof/audit/witnesses/svc-01.3.py` |
| `svc-06.4` | supersede mutates the predecessor row/version | `proof/audit/witnesses/svc-06.4.py` |
| `svc-10.4` | done-without-evidence refusal returns 422, not 409 | `proof/audit/witnesses/svc-10.4.py` |
| `svc-20.2` | threshold update inserts without a crossing measurement | `proof/audit/witnesses/svc-20.2.py` |
| `svc-25.2` | schema refusal writes a `refused` tool_call row | `proof/audit/witnesses/svc-25.2.py` |
| `svc-29.1` | Merge step accepts a merge_sha unrelated to the CI head | `proof/audit/witnesses/svc-29.1.py` |
| `svc-29.2` | red CI merge refusal returns 422, not 409 | `proof/audit/witnesses/svc-29.2.py` |
| `svc-29.3` | dev.rollback records evidence but never invokes a restore | `proof/audit/witnesses/svc-29.3.py` |
| `svc-29.4` | dev.open accepts an unclaimed, unpushed lane | `proof/audit/witnesses/svc-29.4.py` |
| `svc-31.2` | lead.capture accepts an unconsented lead with no owner | `proof/audit/witnesses/svc-31.2.py` |
| `svc-41.2` | unbound capability answers 200 empty hits instead of refusing | `proof/audit/witnesses/svc-41.2.py` |
| `svc-41.3` | unreachable strata with default `required=false` returns 200 degraded | `proof/audit/witnesses/svc-41.3.py` |

Each is witnessed by a focused, executable check of the shipped handler path recorded in its
verdict. None is a counterexample to an extracted Lean function, so no Lean theorem is stated
here; inventing a `¬ criterion` over a hand model would prove nothing about the implementation.

When a future defect contradicts an extracted decision function, add the theorem here over the
Aeneas translation (`import ProofCore`) and list it on that verdict's `counterexample` field.
-/
