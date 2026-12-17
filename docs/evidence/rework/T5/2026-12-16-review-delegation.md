# T5 — Phase-G review delegation reference repair (2026-12-16)

Unit #2905. The live delivery contract `01a23ac2-b7c2-7183-9fdf-6094fe74eb93`
carries Phase-G review `01a23ac2-c993-7a21-88f7-702bf9cc7c58` (level `compliant`),
whose `evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — a
standing-delegation document that is no longer published after the 2026-12 re-authoring.
`verify-project.py` `T5-review` therefore fails because `check_review` requires the cited
delegation to be a published output.

The published re-authored replacement is decision document
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, publishable, published, owned by P0), the same replacement the
T2 and T16 parallel repairs cited.

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `outcome` and `evidence` (with `delegation_ref` replaced by
`01a2757d-d272-74c5-ba5e-0c063c799f5b`) must refuse 409 because the store holds one review per
`(tenant, project, contract)` and exposes no review-update action.

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @docs/evidence/rework/T5/same-contract-review-input.json \
  --evidence docs/evidence/rework/T5/2026-12-16-review-delegation.md
```

The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract)`); there is no
review-update action in the registry. The write changed nothing.

Repair route: the delivery contract is re-issued under the published delegation and the
unchanged Phase-G verdict is recorded on the new live contract (T2/T4/T16/S00/T19F pattern).
