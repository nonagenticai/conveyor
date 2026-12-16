# T12 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2892, P1. The declared gate of T12 is proved by the acceptance manifest
`acceptance/programme/T12.toml`; `T12-review` failed on the fresh 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`).

## Measured gap

The live delivery contract `01a23ac7-81d9-7bd8-9272-0471ef489c68` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a23ac7-939f-75b8-9699-0d92117420af` (level `consistent`, recorded 2026-12-03). Its
`evidence.delegation_ref` named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` ("Standing delegation
extension — the U5 programme rework (2026-11-21)"), superseded and unpublished in the 2026-12
re-authoring. The published replacement is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, published 2026-12-14).

`python3 scripts/verify-project.py --project T12` failed `T12-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the same
project, contract, level, findings and evidence object, citing the published delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409** (`docs/evidence/rework/T12/reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`record_review_tx` uses `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`, and the
registry exposes no review-update action: the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/T2/T4/T16/T18 governed route, the T12 delivery contract was re-issued under
the published delegation and the unchanged Phase-G verdict (`consistent`) recorded on the new
live contract. Every write used `scripts/programme-record.py` with its evidence file present
first, and was read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac7-81d9-7bd8-9272-0471ef489c68`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ff9-e2d4-77bd-bdff-ff1443a34b77` created draft, read back — `docs/evidence/rework/T12/reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, subject contract `01a27ff9-e2d4-77bd-bdff-ff1443a34b77`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffa-135b-762a-9502-0ae94c3df719`, status approved; board read back — `docs/evidence/rework/T12/reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffa-135b-762a-9502-0ae94c3df719`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ff9-e2d4-77bd-bdff-ff1443a34b77` live v2, read back — `docs/evidence/rework/T12/reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ff9-e2d4-77bd-bdff-ff1443a34b77`, level `consistent`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ffa-71b2-7d90-9a99-d340e596b89c`, read back by `architecture.reviews_get` — `docs/evidence/rework/T12/reissue-review-record.json` |

The superseded contract `01a23ac7-81d9-7bd8-9272-0471ef489c68` remains in the record as
`superseded` with `superseded_by_id = 01a27ff9-e2d4-77bd-bdff-ff1443a34b77`; its historical
review `01a23ac7-939f-75b8-9699-0d92117420af` remains on the superseded row. The new live
contract's review carries the same `consistent` verdict, findings and evidence, now citing the
published delegation id.

## Read-back

A fresh live snapshot (`--git-sha 5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated through
the deployed conveyor image against the live database) shows the live delivery contract
`01a27ff9-e2d4-77bd-bdff-ff1443a34b77` (v2, approved by board decision
`01a27ffa-135b-762a-9502-0ae94c3df719`), the superseded predecessor, and review
`01a27ffa-71b2-7d90-9a99-d340e596b89c` with the published delegation. `python3
scripts/verify-project.py --project T12 --snapshot docs/design/data --evidence-dir
docs/evidence/rework` then exited 0 (17 checks, 0 failures, including `T12-loop-gate passed`; receipt
`docs/evidence/rework/T12.json`, verdict green).
