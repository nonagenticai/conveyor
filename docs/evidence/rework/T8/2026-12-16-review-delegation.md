# T8 — Phase-G review delegation repair (2026-12-16)

Unit #2908, P1. The fresh live snapshot showed `T8-review` red on the original snapshot
(`0e64230e`), and the fresh snapshot (`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`) confirmed
the live delivery contract `01a23ac4-2b86-7036-9137-19571e6947a5` carried Phase-G review
`01a23ac4-3d5a-70d5-81a1-416135d625e9` (level `compliant`) whose `evidence.delegation_ref`
named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, a standing-delegation document superseded and
unpublished in the 2026-12 re-authoring. The published replacement is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, published), the replacement used by T2/T4/T16.

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the
same project, contract, level, findings and evidence object, citing the published replacement
delegation, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409** (`docs/evidence/rework/T8/reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`record_review_tx` uses `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`, and the
registry exposes no review-update action: the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/T2/T4/T16 governed route, the T8 delivery contract was re-issued under the
published delegation and the unchanged Phase-G verdict recorded on the new live contract.
Every write used `scripts/programme-record.py` with its evidence file present first, and was
read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac4-2b86-7036-9137-19571e6947a5`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ff7-8a10-7787-974f-69b9cd31d642` created draft, read back — `docs/evidence/rework/T8/reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27ff7-8a10-7787-974f-69b9cd31d642`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ff7-d818-7eaf-a2a3-1bc281371237`, status approved; board read back — `docs/evidence/rework/T8/reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27ff7-d818-7eaf-a2a3-1bc281371237`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ff7-8a10-7787-974f-69b9cd31d642` live v2, read back — `docs/evidence/rework/T8/reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ff7-8a10-7787-974f-69b9cd31d642`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ff8-9d3d-74a2-9726-1816b3e977f1`, read back — `docs/evidence/rework/T8/reissue-review-record.json` |

The superseded contract `01a23ac4-2b86-7036-9137-19571e6947a5` remains in the record as
`superseded` with `superseded_by_id = 01a27ff7-8a10-7787-974f-69b9cd31d642`; its historical
review `01a23ac4-3d5a-70d5-81a1-416135d625e9` remains on the superseded row. The new live
contract's review carries the same compliant verdict, findings and evidence, now citing the
published delegation id.

## Read-back

A fresh live snapshot through the deployed probe binary on the control-plane host
(`/tmp/conveyor-live snapshot --tenant nonagentic --git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` `2026-12-16T17:09:45Z`)
shows the live delivery contract `01a27ff7-8a10-7787-974f-69b9cd31d642` (v2, approved by
board decision `01a27ff7-d818-7eaf-a2a3-1bc281371237`), the superseded predecessor, and
review `01a27ff8-9d3d-74a2-9726-1816b3e977f1` with the published delegation. `python3
scripts/verify-project.py --project T8 --snapshot docs/design/data --evidence-dir
docs/evidence/rework` then exited 0 (17 checks, 0 failures; receipt
`docs/evidence/rework/T8.json` green).
