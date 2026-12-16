# T16 — Phase-G review delegation reference repair (2026-12-16)

Unit #2896. The live delivery contract `01a23ac6-8abf-7f32-a30c-f43bbeed3f99` carries
Phase-G review `01a23ac6-9dfe-7ba6-a0d1-0869ebe513c3` (level `consistent`), whose
`evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`T16-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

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
  --input @/tmp/t16-review-fix-payload.json \
  --evidence docs/evidence/rework/T16/2026-12-16-review-delegation.md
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
`01a23ac6-9dfe-7ba6-a0d1-0869ebe513c3` with `evidence.delegation_ref`
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, and `verify-project.py` still reds `T16-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2896.

## Resolution — governed contract re-issue (2026-12-16, issue #2896)

The supersession route is now taken under issue #2896, following the T2/T4/S01/T19F pattern:

1. `architecture.contracts_request` (`2026-12-16-contract-reissue-request.out`) re-issued the
   delivery contract as `01a27fd3-003b-7c66-a707-6c896cc1abf8`, superseding
   `01a23ac6-8abf-7f32-a30c-f43bbeed3f99`, requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`,
   with `delegation_ref` = `01a2757d-d272-74c5-ba5e-0c063c799f5b`, `enacting_actions` =
   `["architecture.reviews_record"]` and a `revision_note`.
2. `architecture.board_decide` (`2026-12-16-contract-reissue-board.out`) by the Conveyor
   Architecture Board, acting as `conveyor-approver`
   (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) under the published delegation, approved it
   (approval `01a27fd3-2d4c-7ca3-bebb-7677d9d20312`).
3. `architecture.contracts_approve` (`2026-12-16-contract-reissue-approve.out`, If-Match 1)
   made the revised contract `live` v2, approved by `conveyor-approver` distinct from the
   requester.
4. `architecture.reviews_record` (`2026-12-16-contract-reissue-review.out`, actor
   `conveyor-approver`) recorded the same Phase-G verdict — level `consistent`, same findings,
   outcome and evidence with `delegation_ref` = `01a2757d-d272-74c5-ba5e-0c063c799f5b` and a
   `repoint` note — as review `01a27fd3-7b99-7932-9724-6093c5147f59` on the live contract.

Read-backs: `2026-12-16-contract-reissue-request-readback.json`,
`2026-12-16-contract-reissue-board-readback.json`,
`2026-12-16-contract-reissue-review-readback.json`, and the refreshed snapshot/verify receipt
`docs/evidence/rework/T16.json` (green, `T16-review` passes).
