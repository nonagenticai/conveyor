# T19 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2899, P1. The declared gate of T19 is proved by the acceptance manifest
`acceptance/programme/T19.toml`; `T19-review` failed on the fresh 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`).

## Measured gap

The live delivery contract `01a23d07-6903-7d51-846e-7b573ae776e4` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a23d2e-de82-7bb7-805c-2d3613fcd7ba` (level `consistent`, recorded 2026-12-03). Its
`evidence.delegation_ref` named `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, the standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. The published replacement is
decision `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective
MSP/TOGAF rework", active, publishable, published, P0-owned) — the same replacement S00 and S01
used.

`python3 scripts/verify-project.py --project T19` failed `T19-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the same
project, contract, level, findings and evidence object, citing the published replacement
delegation `01a2757d-b30b-7256-990c-b6bed029befa`, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409** (`docs/evidence/rework/T19/reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`record_review_tx` uses `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`, and the
registry exposes no review-update action: the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent (`docs/evidence/rework/S00/review-repair.md`), the T19 delivery
contract was re-issued under the published delegation and the unchanged Phase-G verdict recorded
on the new live contract. Every write used `scripts/programme-record.py` with its evidence file
present first, and was read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23d07-6903-7d51-846e-7b573ae776e4`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27fee-20e7-7e0c-b567-7051c1256e7f` created draft, read back — `docs/evidence/rework/T19/reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27fee-20e7-7e0c-b567-7051c1256e7f`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27fee-8eab-7009-8e96-6e8d5cecdf43`, status approved; board read back — `docs/evidence/rework/T19/reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27fee-8eab-7009-8e96-6e8d5cecdf43`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a27fee-20e7-7e0c-b567-7051c1256e7f` live v2, read back — `docs/evidence/rework/T19/reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27fee-20e7-7e0c-b567-7051c1256e7f`, level `consistent`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81`, read back by `architecture.reviews_get` — `docs/evidence/rework/T19/reissue-review-record.json`, `2026-12-16-review-readback.json` |

The superseded contract `01a23d07-6903-7d51-846e-7b573ae776e4` remains in the record as
`superseded` (v3) with `superseded_by_id = 01a27fee-20e7-7e0c-b567-7051c1256e7f`; its historical
review `01a23d2e-de82-7bb7-805c-2d3613fcd7ba` remains on the superseded row. The new live
contract's review carries the same `consistent` verdict, findings and evidence, now citing the
published delegation id.

## Read-back

`architecture.contracts_get` for `01a27fee-20e7-7e0c-b567-7051c1256e7f` reads `live` v2,
approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, superseding
`01a23d07-6903-7d51-846e-7b573ae776e4`; `architecture.reviews_get` for
`01a27ff0-0626-75c1-8f65-ff0e4f7f2e81` reads contract
`01a27fee-20e7-7e0c-b567-7051c1256e7f`, level `consistent`,
`evidence.delegation_ref = 01a2757d-b30b-7256-990c-b6bed029befa` (`2026-12-16-contract-readback.json`,
`2026-12-16-review-readback.json`). The published snapshot bundle in this worktree
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated 2026-12-16T14:38:59Z) predates this repair
and still carries the superseded contract `01a23d07-6903-7d51-846e-7b573ae776e4`; `T19-review`
therefore remains red in the receipt until the snapshot is republished. The reissued contract
and review are recorded live now.
