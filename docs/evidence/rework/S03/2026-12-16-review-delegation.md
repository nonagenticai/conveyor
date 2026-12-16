# S03 — Phase-G review delegation reference repair (2026-12-16)

Unit #2865. `verify-project.py` `S03-review` fails on the fresh snapshot: the live delivery
contract `01a23cf7-5fa4-7649-8306-211723d37c98` carries Phase-G review
`01a2420e-111a-75e6-8b3e-6ae8d90bb92b` (level `compliant`), whose `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is not a published output after the 2026-12
re-authoring. The published replacement is decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", active).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct actor
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, with the review's existing `project_id`, `contract_id`,
`level`, `findings`, `outcome` and `evidence`, and `delegation_ref`
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s03-review-fix-payload.json \
  --evidence docs/evidence/rework/S03/2026-12-16-review-delegation.md
```

The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

The governed write changed nothing: the read-back of `architecture.reviews_list` for the
project (`docs/evidence/rework/S03/2026-12-16-reviews-list.json`, 2026-12-16) still carries
review `01a2420e-111a-75e6-8b3e-6ae8d90bb92b` with `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still reds `S03-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract
and review; neither is authorised by issue #2865.
