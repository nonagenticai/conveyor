# S14 — Phase-G review delegation reference repair (2026-12-16)

Unit #2879. On the fresh 2026-12-16 snapshot the S14 acceptance manifest reds `S14-review`:
the live delivery contract `01a23d00-c0d1-798d-8b16-2b0947f6c323` carries Phase-G review
`01a23fc5-7237-7d59-a7d8-1d449b81b799` (level `consistent`), whose
`evidence.delegation_ref` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`S14-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored standing-delegation replacement is document
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", decision, active, published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `outcome` and `evidence` (with `delegation_ref` replaced
by `01a2757d-d272-74c5-ba5e-0c063c799f5b`).

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s14-review-fix.json \
  --evidence docs/evidence/rework/S14/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (the default admin CLI actor is
`FR Test`, the requester, so the actor was passed explicitly). The action refused (exit 1):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

The write changed nothing: the read-back
`programme-record.py --check --action architecture.reviews_get --input
'{"id":"01a23fc5-7237-7d59-a7d8-1d449b81b799"}'` (exit 0) still carries
`evidence.delegation_ref = 01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, and `verify-project.py`
still reds `S14-review`.

The unique index `architecture_compliance_review_one` on
`(tenant_id, project_id, contract_id)` and `store::architecture::record_review_tx`'s
`ON CONFLICT ... DO NOTHING` refusal enforce one review per contract; there is no
review-update action in the registry. Repair route (not taken here, outside this unit's
scope): a governed action that can amend a review's evidence, or superseding the live
delivery contract and recording a fresh contract and review; neither is authorised by issue
#2879.
