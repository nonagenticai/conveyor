# S00 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2862, P1. The declared gate of S00 is proved by the acceptance manifest
`acceptance/programme/S00.toml`; `S00-review` failed on the fresh 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`).

## Measured gap

The live delivery contract `01a23cf5-4f03-7353-919f-c40666d0f5c2` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a2420e-0112-706d-b2ed-a97615ea1212` (level `compliant`, recorded 2026-12-04). Its
`evidence.delegation_ref` named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. The published replacement is
decision `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective
MSP/TOGAF rework", active, publishable, published, P0-owned) — the same replacement S01's
parallel repair used.

`python3 scripts/verify-project.py --project S00` failed `S00-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the same
project, contract, level, findings and evidence object, citing the published replacement
delegation `01a2757d-b30b-7256-990c-b6bed029befa`, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409** (`docs/evidence/rework/S00/reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`record_review_tx` uses `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`, and the
registry exposes no review-update action: the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the T2/T4/T18/S01 governed route, the S00 delivery contract was re-issued under the
published delegation and the unchanged Phase-G verdict recorded on the new live contract. Every
write used `scripts/programme-record.py` with its evidence file present first, and was read
back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23cf5-4f03-7353-919f-c40666d0f5c2`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27fb9-5d31-7e34-a5c1-9d0e1266a0f9` created draft, read back — `docs/evidence/rework/S00/reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27fb9-5d31-7e34-a5c1-9d0e1266a0f9`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27fb9-9492-71cf-943b-b4166bb8caa1`, status approved; board read back — `docs/evidence/rework/S00/reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27fb9-9492-71cf-943b-b4166bb8caa1`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a27fb9-5d31-7e34-a5c1-9d0e1266a0f9` live v2, read back — `docs/evidence/rework/S00/reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27fb9-5d31-7e34-a5c1-9d0e1266a0f9`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27fb9-da4b-7266-a96d-e5bb607470cd`, read back by `architecture.reviews_get` — `docs/evidence/rework/S00/reissue-review-record.json` |

The superseded contract `01a23cf5-4f03-7353-919f-c40666d0f5c2` remains in the record as
`superseded` with `superseded_by_id = 01a27fb9-5d31-7e34-a5c1-9d0e1266a0f9`; its historical
review `01a2420e-0112-706d-b2ed-a97615ea1212` remains on the superseded row. The new live
contract's review carries the same compliant verdict, findings and evidence, now citing the
published delegation id.

## Read-back

A fresh live snapshot through the deployed pod binary (`--git-sha 5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`,
`generated_at` 2026-12-16T14:38:59Z) shows the live delivery contract
`01a27fb9-5d31-7e34-a5c1-9d0e1266a0f9` (v2, approved by board decision
`01a27fb9-9492-71cf-943b-b4166bb8caa1`), the superseded predecessor, and review
`01a27fb9-da4b-7266-a96d-e5bb607470cd` with the published delegation. `python3
scripts/verify-project.py --project S00` then exited 0 (16 checks, 0 failures; receipt
`docs/evidence/rework/S00.json`).
