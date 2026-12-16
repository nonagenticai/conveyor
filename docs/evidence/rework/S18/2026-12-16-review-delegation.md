# S18 — Phase-G review delegation reference repair (2026-12-16)

Unit #2883. The live delivery contract `01a23d03-271b-7424-9b7e-27c87ae9e65b` carries
Phase-G review `01a2420e-4ca8-7a90-be7e-9334dc2096ab` (level `consistent`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`S18-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings` and `outcome`, and the published `delegation_ref`
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — refused (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s18-review-fix.json \
  --evidence docs/evidence/rework/S18/2026-12-16-review-delegation.md
```

The action refused (exit 1; raw stderr in `2026-12-16-review-repair.err`, stdout in
`2026-12-16-review-repair.json`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`crates/store/src/architecture.rs`; one compliance review per
contract). No review-update action is registered. The write changed nothing: the read-back
`architecture.reviews_get` for `01a2420e-4ca8-7a90-be7e-9334dc2096ab` (2026-12-16,
`2026-12-16-review-get.json`) still carries `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still reds `S18-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract
and review; neither is authorised by issue #2883.
