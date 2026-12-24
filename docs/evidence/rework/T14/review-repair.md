# T14 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2892 batch E (T14 acceptance repair unit #2894). The live project row
`01a1d039-0d37-7896-adfb-fa7bd2279dfd` was reopened by #2894 on 2026-12-16 because its
Phase-G review cited an unpublished standing-delegation document.

## Measured gap

The live delivery contract `01a23ac5-8ddd-742e-aed9-d821772fc776` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
carried Phase-G review `01a23ac5-9f01-7e8b-9f00-6f16c92200e0` (level `consistent`, recorded
`2026-12-03T07:19:19.221388Z`). Its `evidence.delegation_ref` named
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", `publishable=False`, `published_at=None`), superseded and unpublished in
the 2026-12 re-authoring. The published replacement of the same content
(`f0ed9dc4251af07eda0a0f5a8361b8f312a4aa3d9ce774b506fabf5e9e77e9e0`) is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (title identical, active, publishable, published
`2026-12-14T17:04:11.630730Z`). The live project's `meta.reopen_decision_ref` is the same
replacement id.

`python3 scripts/verify-project.py --project T14` failed `T14-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## In-place repair refused by the store's one-review rule

As recorded in `2026-12-16-review-delegation.md`, `architecture.reviews_record` on the existing
live contract refused **409** ("this delivery contract already records its one level") —
`record_review_tx` uses `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING` and the
registry exposes no review-update action. The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/S02/T3/T12 governed route, the T14 delivery contract was re-issued under the
published delegation and the unchanged Phase-G verdict (`consistent`) recorded on the new live
contract. Every write used `scripts/programme-record.py` with an existing `--evidence` file and
a read-back; all four writes exited 0.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac5-8ddd-742e-aed9-d821772fc776`, body preserved + `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a2800e-19eb-7c4b-8755-0407618353b7` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, subject contract `01a2800e-19eb-7c4b-8755-0407618353b7`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`; read-back `architecture.board_get` with `{"key":"conveyor-architecture-board"}`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a2800e-44a2-7c17-bea0-7b5c4ffbeb9d`, status approved; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a2800e-44a2-7c17-bea0-7b5c4ffbeb9d`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a2800e-19eb-7c4b-8755-0407618353b7` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a2800e-19eb-7c4b-8755-0407618353b7`, level `consistent`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a2800e-8d0c-7232-8cae-404bb3a5db91`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23ac5-8ddd-742e-aed9-d821772fc776` remains in the record as
`superseded` with `superseded_by_id = 01a2800e-19eb-7c4b-8755-0407618353b7`; its historical
review `01a23ac5-9f01-7e8b-9f00-6f16c92200e0` remains on the superseded row. The new live
contract's review carries the same `consistent` verdict, findings and evidence, now citing the
published delegation id, reviewed by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from the
requester).

## Read-back

The post-write live reads are stored in `post-live-readback.json` (actions
`architecture.contracts_get` for both contracts, `architecture.reviews_get` for both reviews and
`projects.get` for the project). They show:

- old contract `01a23ac5-8ddd-742e-aed9-d821772fc776`: `status = superseded`,
  `superseded_by_id = 01a2800e-19eb-7c4b-8755-0407618353b7`; old review
  `01a23ac5-9f01-7e8b-9f00-6f16c92200e0` (`consistent`, delegation `01a1ff1f…`) remains on it;
- new contract `01a2800e-19eb-7c4b-8755-0407618353b7`: `status = live`, version 2,
  `supersedes_id = 01a23ac5-8ddd-742e-aed9-d821772fc776`, approved by
  `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on approval `01a2800e-44a2-7c17-bea0-7b5c4ffbeb9d`;
- new review `01a2800e-8d0c-7232-8cae-404bb3a5db91` (`consistent`, contract
  `01a2800e-19eb-7c4b-8755-0407618353b7`) cites the published delegation
  `01a2757d-d272-74c5-ba5e-0c063c799f5b`;
- project T14: `status = active`, version 21, `meta.reopen_decision_ref =
  01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Snapshot lag

The installed snapshot from `refs/heads/design-pack-data` (bundle
`e399b0e908221b11c44ce4db6040e431d34720c8`; `docs/design/data` `generated_at`
`2026-12-16T14:38:59.448137Z`, `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`) predates
both the row reopen and these live writes. Its `architecture.json` still carries the predecessor
contract and review, so the receipt `docs/evidence/rework/T14.json` regenerated on that snapshot
with `python3 scripts/verify-project.py --project T14 --snapshot docs/design/data
--evidence-dir docs/evidence/rework` remains red on `T14-review`, `gate` and `closed-on-red`
(the snapshot row is still `closed`) until the next design-pack publish carries the repaired
rows. The live read-backs above prove the repair is in the live record.
