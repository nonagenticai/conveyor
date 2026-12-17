# S16 — Phase-G review delegation reference repair (2026-12-16)

Unit #2881. The live delivery contract `01a23d01-f3cf-7000-a761-5bd967c4914e` carries
Phase-G review `01a2420e-483b-759b-98d1-4f239422b004` (level `compliant`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`S16-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `outcome` and `evidence`, and the published
`delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s16-review-fix-payload.json \
  --evidence docs/evidence/rework/S16/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (the default admin CLI actor is
`FR Test`, the requester, so the actor was passed explicitly). The action refused:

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
`01a2420e-483b-759b-98d1-4f239422b004` with `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (stored at
`docs/evidence/rework/S16/2026-12-16-reviews-list.json`), and `verify-project.py` still reds
`S16-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2881.

## Repair completed (2026-12-16)

The earlier note named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement. Live
title/re-author match shows that decision re-authors `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`
(the extension, which is the project's `meta.reopen_decision_ref`), while the review evidence
cited `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, whose published re-authoring is `01a2757d-b30b-7256-990c-b6bed029befa`.

The live delivery contract was re-issued as `01a28011-8331-7778-a686-494f3a1a965d` (superseding `01a23d01-f3cf-7000-a761-5bd967c4914e`), approved
by board decision `01a28011-9257-7615-b676-f35415cb899c` under `01a2757d-b30b-7256-990c-b6bed029befa`, and the unchanged `compliant`
Phase-G review was recorded on the new live contract as `01a28011-bb3c-7dd5-8065-00aa0ea47dc9` citing `01a2757d-b30b-7256-990c-b6bed029befa`.
See `review-repair.md`; `S16-review` and `S16-contract` pass on a fresh read-only live snapshot.
