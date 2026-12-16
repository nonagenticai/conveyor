# T17 — Phase-G review delegation reference (2026-12-16)

Unit #2897. The live delivery contract `01a23ac7-045d-7014-a414-d8b4ab0fd62a` carries
Phase-G review `01a23ac7-17a7-7f29-8361-bdebd0fc7379` (level `compliant`), whose
`evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`T17-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", published
2026-12-14T17:04:11Z).

## Attempted governed repair — `architecture.reviews_record`

`architecture.reviews_record` was invoked through `scripts/programme-record.py` as the
distinct approver `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), never the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, on the live contract
`01a23ac7-045d-7014-a414-d8b4ab0fd62a` with the existing review's project, level, findings
and evidence object and the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`
(input `reviews-record-same-contract-input.json`).

## Result — BLOCKED (409, one review per contract)

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @docs/evidence/rework/T17/reviews-record-same-contract-input.json \
  --evidence docs/evidence/rework/T17/2026-12-16-review-delegation.md
```

The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract_id)`); there is no
review-update action in the registry. The write changed nothing: the read-back of
`architecture.reviews_list` for the project (2026-12-16) still carries review
`01a23ac7-17a7-7f29-8361-bdebd0fc7379` with `evidence.delegation_ref`
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, and `verify-project.py` still reds `T17-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract
and review (the S00 precedent); neither is authorised by issue #2897.
