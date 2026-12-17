# DESIGN-PUBLISH Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2856, P1. The declared gate of DESIGN-PUBLISH is proved by the acceptance manifest
`acceptance/programme/DESIGN-PUBLISH.toml`; `DESIGN-PUBLISH-review` failed on the fresh
2026-12-16 live snapshot: the live delivery contract's Phase-G review cited the unpublished
standing delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.

## Measured gap

The live delivery contract `01a23cf3-58d8-7a01-a1f6-870ebf5da705` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a2420d-3ea0-7076-aed9-677acf35efaf` (level `compliant`, recorded 2026-12-04). Its
`evidence.delegation_ref` named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. The published replacement is
decision `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF
rework", active, publishable, published, P0-owned) — the same replacement S00 and S01 used.

`python3 scripts/verify-project.py --project DESIGN-PUBLISH --snapshot docs/design/data` failed
`DESIGN-PUBLISH-review`: "the live contract's review's delegation_ref is missing or
unpublished, or its level is non-conformant/irrelevant without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the same
project, contract, level, findings and evidence object, citing the published replacement
delegation `01a2757d-b30b-7256-990c-b6bed029befa`, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409** (`docs/evidence/rework/DESIGN-PUBLISH/reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`record_review_tx` refuses a second review per `(project, contract)` and no review-update
action is registered; the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent (`docs/evidence/rework/S00/review-repair.md`), the DESIGN-PUBLISH
delivery contract was re-issued under the published delegation and the unchanged Phase-G
verdict recorded on the new live contract. Every write used `scripts/programme-record.py` with
its evidence file present first, and was read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Attempt in-place review | `architecture.reviews_record` on `01a23cf3-58d8-7a01-a1f6-870ebf5da705` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | refused 409 one review per contract — `reviews-record-same-contract.err` |
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23cf3-58d8-7a01-a1f6-870ebf5da705`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a28000-7164-7445-8fb6-4b981f2125eb` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; `approved`, subject contract `01a28000-7164-7445-8fb6-4b981f2125eb`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` | approval `01a28000-9bc4-7204-ae37-2d66a37a99e2`, status approved; the write succeeded, the automatic `board_get` read-back input was refused 422, and the board was read back directly with `architecture.board_get` (appended to `reissue-board-decide.json`) |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a28000-9bc4-7204-ae37-2d66a37a99e2`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a28000-7164-7445-8fb6-4b981f2125eb` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on live contract `01a28000-7164-7445-8fb6-4b981f2125eb`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a28001-4b59-7eee-b35b-0b2ffc2361ac`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23cf3-58d8-7a01-a1f6-870ebf5da705` remains in the record as
`superseded` with `superseded_by_id = 01a28000-7164-7445-8fb6-4b981f2125eb`; its historical
review `01a2420d-3ea0-7076-aed9-677acf35efaf` remains on the superseded row. The new live
contract's review carries the same compliant verdict, findings and evidence, now citing the
published delegation id.

## Read-back

A fresh live snapshot through the deployed worker pod binary (`--git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45.863929Z) shows
the live delivery contract `01a28000-7164-7445-8fb6-4b981f2125eb` (v2, approved by board
decision `01a28000-9bc4-7204-ae37-2d66a37a99e2`), the superseded predecessor, and review
`01a28001-4b59-7eee-b35b-0b2ffc2361ac` with the published delegation. `python3
scripts/verify-project.py --project DESIGN-PUBLISH` then passes `DESIGN-PUBLISH-contract` and
`DESIGN-PUBLISH-review`.
