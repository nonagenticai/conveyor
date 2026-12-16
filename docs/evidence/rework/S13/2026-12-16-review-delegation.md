# S13 — Phase-G review delegation reference repair (2026-12-16)

Unit #2878. The live delivery contract `01a23cff-9b47-7943-96d3-81d5f0019b16` carries
Phase-G review `01a2420e-43c0-79a7-84c7-1011d81036cf` (level `compliant`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document that is not a published output in the 2026-12-16 snapshot. `verify-project.py`
`S13-review` therefore fails because `check_review` requires the cited delegation to be a
published output (`published_id` checks the outputs index for the id with a `published_at`).

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the project's `project_id`, the live
`contract_id`, `level` `compliant`, the same findings/evidence, and the published
`delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The first invocation without an explicit actor was refused:

```
error: architecture.reviews_record refused (409): a compliance review is recorded by an
actor other than the contract's requester
```

The governed write with the distinct approver actor was then invoked live through
`scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --evidence docs/evidence/rework/S13/2026-12-16-review-record-evidence.json \
  --input '{... "contract_id":"01a23cff-9b47-7943-96d3-81d5f0019b16", "level":"compliant",
            "delegation_ref":"01a2757d-d272-74c5-ba5e-0c063c799f5b" ...}'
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
`01a2420e-43c0-79a7-84c7-1011d81036cf` with `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still reds `S13-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2878.
