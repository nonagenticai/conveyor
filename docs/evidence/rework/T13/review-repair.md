# T13 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2893, P1. The declared gate of T13 is proved by the acceptance manifest
`acceptance/programme/T13.toml`; `T13-review` failed on the fresh 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`).

## Measured gap

The live delivery contract `01a23ac9-b976-7eed-bc32-d398849c9fff` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a23ac9-cad9-7274-a8f8-eed5763529d0` (level `compliant`, recorded 2026-12-03). Its
`evidence.delegation_ref` named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, the standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. The published replacement is
decision `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5
programme rework (2026-11-21)", active, published).

`python3 scripts/verify-project.py --project T13` failed `T13-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the same
project, contract, level, findings and evidence object, citing the published replacement
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409** (`docs/evidence/rework/T13/reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`, and the registry exposes no
review-update action: the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent (`docs/evidence/rework/S00/review-repair.md`) and the T4/S01 reissue
pattern, the T13 delivery contract was re-issued under the published delegation and the unchanged
Phase-G verdict recorded on the new live contract. Every write used `scripts/programme-record.py`
with its evidence file present first, and was read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac9-b976-7eed-bc32-d398849c9fff`, body preserved + `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed` created draft, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffb-1009-7e6e-9ef3-8fbc1de97f38`, status approved — `reissue-board-decide.json`, `reissue-board-readback.json` (the automatic default read-back supplied no board id and was re-read explicitly with `{"id":"01a1f2c0-b22a-7e27-a6cc-1a8e48db327e"}`; `reissue-board-decide.err` records the read-back input error only — the write itself returned the approval id) |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffb-1009-7e6e-9ef3-8fbc1de97f38`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ffb-911a-7198-bcc4-ad149b06de33`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23ac9-b976-7eed-bc32-d398849c9fff` remains in the record as
`superseded` with `superseded_by_id = 01a27ffa-a293-702a-a99b-cd608e1fe6ed`; its historical
review `01a23ac9-cad9-7274-a8f8-eed5763529d0` remains on the superseded row. The new live
contract's review carries the same compliant verdict, findings and evidence, now citing the
published delegation id.

## Read-back

A fresh live snapshot taken through the deployed binary on strato (`--git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z) shows the live
delivery contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed` (v2, approved by board decision
`01a27ffb-1009-7e6e-9ef3-8fbc1de97f38`), the superseded predecessor, and review
`01a27ffb-911a-7198-bcc4-ad149b06de33` with the published delegation. `python3
scripts/verify-project.py --project T13 --snapshot <fresh>` then exited 0 (19 checks, 0
failures; final receipt after the active status pin and SAFe epic publication:
`docs/evidence/rework/T13.json`, 17 checks, 0 failures).
