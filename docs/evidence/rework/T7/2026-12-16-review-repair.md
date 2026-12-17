# T7 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2907, P1. The declared gate of T7 is proved by the acceptance manifest
`acceptance/programme/T7.toml`; `T7-review` failed on the fresh 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`).

## Measured gap

The live delivery contract `01a23ac3-af34-78d0-8231-aa4c1307f33c` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a23ac3-c07a-7a0f-9d22-7b7656e475da` (level `compliant`, recorded 2026-12-03). Its
`evidence.delegation_ref` named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, a standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. The re-authored replacement
recorded by the 2026-12-14 re-authoring decisions is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, published).

`python3 scripts/verify-project.py --project T7 --snapshot docs/design/data` failed
`T7-review`: "the live contract's review's delegation_ref is missing or unpublished, or its
level is non-conformant/irrelevant without an active waiver".

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent, the T7 delivery contract is re-issued under the published
delegation and the unchanged Phase-G verdict recorded on the new live contract. Every write
uses `scripts/programme-record.py` with its evidence file present first, and is read back.

## Result — governed reissue chain (read-back verified)

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac3-af34-78d0-8231-aa4c1307f33c`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ff6-51d2-739e-a567-cbc31aab3464` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27ff6-51d2-739e-a567-cbc31aab3464`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ff6-90b7-7e05-9232-daa5dc11b148`; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27ff6-90b7-7e05-9232-daa5dc11b148`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ff6-51d2-739e-a567-cbc31aab3464` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ff6-51d2-739e-a567-cbc31aab3464`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` | review `01a27ff7-cf06-7977-a57b-f2817604d413`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23ac3-af34-78d0-8231-aa4c1307f33c` remains in the record as `superseded` with `superseded_by_id = 01a27ff6-51d2-739e-a567-cbc31aab3464`; its
historical review `01a23ac3-c07a-7a0f-9d22-7b7656e475da` remains on the superseded row. The new
live contract's review carries the same compliant verdict, findings and evidence, now citing
the published delegation id.

## Read-back

A fresh live snapshot through the deployed pod binary (`--git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z) shows the live
delivery contract `01a27ff6-51d2-739e-a567-cbc31aab3464` (v2, approved by board decision
`01a27ff6-90b7-7e05-9232-daa5dc11b148`), the superseded predecessor, and review
`01a27ff7-cf06-7977-a57b-f2817604d413` with the published delegation. `T7-review` passes on
that snapshot; after the P3 reopen the full manifest reds on the active-only conformance checks
`T7-artefact-standard` and `T7-rework` (see `2026-12-16-status-reopen.md`).
