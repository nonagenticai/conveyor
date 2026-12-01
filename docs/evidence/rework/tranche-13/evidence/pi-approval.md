# PI plan approval — tranche 13

- Action: `cadences.approve_plan`
- Input: `docs/evidence/record/inputs/tr13/pi-plan_tranche-13.json`
- Approval id: `01a22320-dc2b-70b7-a106-36f1d7970918`
- Status: `approved` · decision `approve` · decided by the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`
- Read-back: `approvals.list` filtered `status=approved`, matched on `gate=cadences.approve_plan`

The cadence state is `awaiting_approval`: the plan is approved and no card has been drafted, which
is the correct state before the factory run. The approval satisfies the `pi_plan_human_approval_tx`
predicate for `tranche-13`.
