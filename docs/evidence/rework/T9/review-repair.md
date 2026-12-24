# T9 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2909, P1. The declared gate of T9 is proved by the acceptance manifest
`acceptance/programme/T9.toml`; `T9-review` failed on the fresh 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated 2026-12-16T14:38:59Z).

## Measured gap

The live delivery contract `01a23ac9-2936-76c2-a49d-f66cf6031889` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a23ac9-3bc2-7476-99c5-1ba08c8a6a28` (level `compliant`, recorded 2026-12-03). Its
`evidence.delegation_ref` named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, the standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. The re-authored replacement
recorded by the 2026-12-14 re-authoring decisions is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, published).

`python3 scripts/verify-project.py --project T9 --snapshot docs/design/data` failed
`T9-review`: "the live contract's review's delegation_ref is missing or unpublished, or its
level is non-conformant/irrelevant without an active waiver".

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent (`docs/evidence/rework/S00/review-repair.md`) and the T7/T19
repairs, the T9 delivery contract was re-issued under the published delegation and the
unchanged Phase-G verdict recorded on the new live contract. Every write used
`scripts/programme-record.py` with its evidence file present first, and was read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac9-2936-76c2-a49d-f66cf6031889`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ffa-0dc5-71cd-acde-b593a99528e0` created draft, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27ffa-0dc5-71cd-acde-b593a99528e0`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffa-a2f9-715d-934b-1b8994ec8952`; board read back via `architecture.board_get` with id — `reissue-board-decide.json`, `2026-12-16-board-readback.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffa-a2f9-715d-934b-1b8994ec8952`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ffa-0dc5-71cd-acde-b593a99528e0` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ffa-0dc5-71cd-acde-b593a99528e0`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ffb-4844-783b-a7ae-e44b0aeaabd4`, read back by `architecture.reviews_get` — `reissue-review-record.json`, `2026-12-16-review-readback.json` |

The superseded contract `01a23ac9-2936-76c2-a49d-f66cf6031889` remains in the record as
`superseded` with `superseded_by_id = 01a27ffa-0dc5-71cd-acde-b593a99528e0`; its historical
review `01a23ac9-3bc2-7476-99c5-1ba08c8a6a28` remains on the superseded row. The new live
contract's review carries the same `compliant` verdict, findings and evidence, now citing the
published delegation id.

## Read-back

`architecture.contracts_get` for `01a27ffa-0dc5-71cd-acde-b593a99528e0` reads `live` v2,
approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, superseding
`01a23ac9-2936-76c2-a49d-f66cf6031889`; `architecture.reviews_get` for
`01a27ffb-4844-783b-a7ae-e44b0aeaabd4` reads contract
`01a27ffa-0dc5-71cd-acde-b593a99528e0`, level `compliant`,
`evidence.delegation_ref = 01a2757d-d272-74c5-ba5e-0c063c799f5b`
(`2026-12-16-contract-readback.json`, `2026-12-16-review-readback.json`). The published
snapshot bundle in this worktree (`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated
2026-12-16T14:38:59Z) predates this repair and still carries the superseded contract
`01a23ac9-2936-76c2-a49d-f66cf6031889`; `T9-review` therefore remains red in the receipt until
the snapshot is republished. The reissued contract and review are recorded live now.
