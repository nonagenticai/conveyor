# T19F Phase-G compliance review on the revised live contract (2026-12-16, issue #2900)

The same-contract `architecture.reviews_record` call was refused (`409 the compliance review:
this delivery contract already records its one level`, `00-same-contract-review.md`). The live
delivery contract was re-issued as `01a27f99-5245-701d-ab8b-667b14cb8608` (superseding `01a23d08-1fa2-72a2-86f5-71d99474aa9a`), approved by
the board decision under the published standing delegation `01a2757e-5905-778d-bf46-25155d50a106`.

This act records the same Phase-G verdict — same project_id, level `compliant`, findings
and outcome — on the revised live contract via `architecture.reviews_record` through
`scripts/programme-record.py`, acting as `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The evidence
object replaces `delegation_ref` with `01a2757e-5905-778d-bf46-25155d50a106` and retains the prior reference under
`evidence.repoint`. Input: `04-review-input.json`.

```
== write: architecture.reviews_record ==
{
  "contract_id": "01a27f99-5245-701d-ab8b-667b14cb8608",
  "evidence": {
    "authoring_suite": "crates/api/tests/meetings_authoring.rs",
    "binding_suite": "crates/api/tests/meetings_binding.rs",
    "delegation_ref": "01a2757e-5905-778d-bf46-25155d50a106",
    "live_gate": "docs/evidence/t19f/live-gate-check.txt",
    "manifest": "acceptance/programme/T19F.toml",
    "repoint": {
      "from_contract": "01a23d08-1fa2-72a2-86f5-71d99474aa9a",
      "from_delegation_ref": "01a2021d-cca2-757c-bfc2-21bd4e4b6d85",
      "from_review": "01a23fc8-4359-779c-9b65-e352b911e71f",
      "reason": "the prior delegation document was superseded and unpublished by the 2026-12 re-authoring; the replacement is the published decision 01a2757e-5905-778d-bf46-25155d50a106"
    },
    "sha": "10a2e19f2a923849dae36459f9c21e49dd8264ec"
  },
  "findings": "This Phase-G review is recorded against the live delivery contract 01a23d08-1fa2-72a2-86f5-71d99474aa9a (v2), created live by the 2026-12-03 standards campaign in place of the superseded contract 01a2288f-c1ba-7dcc-8df1-86379414add5 that the prior review assessed. The delivered content, the evidence and the level are unchanged: this row re-records the same verdict on the live contract; the prior review remains on the superseded row. This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
  "id": "01a27f9a-1dc3-731e-92c6-80d66cab5992",
  "level": "compliant",
  "outcome": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "reviewed_at": "2026-12-16T16:05:36.001947Z",
  "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "version": 1
}
== read-back: architecture.reviews_get ==
{
  "contract_id": "01a27f99-5245-701d-ab8b-667b14cb8608",
  "evidence": {
    "authoring_suite": "crates/api/tests/meetings_authoring.rs",
    "binding_suite": "crates/api/tests/meetings_binding.rs",
    "delegation_ref": "01a2757e-5905-778d-bf46-25155d50a106",
    "live_gate": "docs/evidence/t19f/live-gate-check.txt",
    "manifest": "acceptance/programme/T19F.toml",
    "repoint": {
      "from_contract": "01a23d08-1fa2-72a2-86f5-71d99474aa9a",
      "from_delegation_ref": "01a2021d-cca2-757c-bfc2-21bd4e4b6d85",
      "from_review": "01a23fc8-4359-779c-9b65-e352b911e71f",
      "reason": "the prior delegation document was superseded and unpublished by the 2026-12 re-authoring; the replacement is the published decision 01a2757e-5905-778d-bf46-25155d50a106"
    },
    "sha": "10a2e19f2a923849dae36459f9c21e49dd8264ec"
  },
  "findings": "This Phase-G review is recorded against the live delivery contract 01a23d08-1fa2-72a2-86f5-71d99474aa9a (v2), created live by the 2026-12-03 standards campaign in place of the superseded contract 01a2288f-c1ba-7dcc-8df1-86379414add5 that the prior review assessed. The delivered content, the evidence and the level are unchanged: this row re-records the same verdict on the live contract; the prior review remains on the superseded row. This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
  "id": "01a27f9a-1dc3-731e-92c6-80d66cab5992",
  "level": "compliant",
  "outcome": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "reviewed_at": "2026-12-16T16:05:36.001947Z",
  "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "version": 1
}
```
