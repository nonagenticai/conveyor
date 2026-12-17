# S17 — Phase-G review delegation reference repair (2026-12-16)

Unit #2882. On the fresh 2026-12-16 snapshot the S17 acceptance manifest reds `S17-review`:
the live delivery contract `01a23d02-8a87-7918-9cf8-de456c32fb5b` carries Phase-G review
`01a23fc6-2e5f-76b4-a228-475c694616ba` (level `compliant`), whose
`evidence.delegation_ref` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. `verify-project.py`
`S17-review` requires the cited delegation to be a published output (`published_id`), and
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85` is not in the published output index. The review's
findings text also names `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, likewise unpublished.

The published re-authored standing-delegation outputs are
`01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF
rework") and `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the
U5 programme rework (2026-11-21)"), the latter explicitly authorising the full lifecycle
rework including reopen where closed.

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the project's existing contract, level,
findings, outcome and evidence, and the published delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s17-review-fix.json \
  --evidence docs/evidence/rework/S17/2026-12-16-review-delegation.md
```

The action refused (exit 1):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` refuses a second review on the same contract
(`architecture_compliance_review_one` UNIQUE `(tenant_id, project_id, contract_id)`); there is
no review-update action in the registry. The write changed nothing: the read-back
`programme-record.py --check --action architecture.reviews_get --input
'{"id":"01a23fc6-2e5f-76b4-a228-475c694616ba"}'` (exit 0) still carries
`evidence.delegation_ref = 01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, and `verify-project.py`
still reds `S17-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract
and review; neither is authorised by issue #2882.

## Repair completed (2026-12-16)

The earlier note named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement. Live
title/re-author match shows that decision re-authors `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`
(the extension, which is the project's `meta.reopen_decision_ref`), while the review evidence
cited `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, whose published re-authoring is `01a2757e-5905-778d-bf46-25155d50a106`.

The live delivery contract was re-issued as `01a28011-cbd3-7aa8-8e12-2e71253f8654` (superseding `01a23d02-8a87-7918-9cf8-de456c32fb5b`), approved
by board decision `01a28011-dcc9-7fef-9724-6b0b52adbb87` under `01a2757e-5905-778d-bf46-25155d50a106`, and the unchanged `compliant`
Phase-G review was recorded on the new live contract as `01a28012-05b2-7dc5-91ac-5349167d176a` citing `01a2757e-5905-778d-bf46-25155d50a106`.
See `review-repair.md`; `S17-review` and `S17-contract` pass on a fresh read-only live snapshot.
