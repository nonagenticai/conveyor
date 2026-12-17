# T6 — Phase-G compliance review delegation repair (2026-12-16)

Unit #2906, P1. The live delivery contract `01a23ac3-3416-7455-8ff5-3b5b47d5c4fb`
(version 2, status `live`, requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G
review `01a23ac3-44d1-73d2-8599-4a08a13bee6c` (level `compliant`, reviewed 2026-12-03), whose
`evidence.delegation_ref` was `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — the standing-delegation
document superseded and unpublished in the 2026-12 re-authoring. `verify-project.py`
`T6-review` failed: "the live contract's review's delegation_ref is missing or unpublished, or
its level is non-conformant/irrelevant without an active waiver".

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published) — the same replacement the T16 repair used for an identical superseded reference.

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live contract with the review's
existing `project_id`, `contract_id`, `level`, `findings`, `outcome` and `evidence`, with
`delegation_ref` replaced by `01a2757d-d272-74c5-ba5e-0c063c799f5b`, as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @docs/evidence/rework/T6/reviews-record-same-contract-input.json \
  --evidence docs/evidence/rework/T6/2026-12-16-review-delegation.md
```

The action refused **409** (`reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`architecture_compliance_review_one UNIQUE (tenant_id,
project_id, contract_id)`); there is no review-update action in the registry. The write
changed nothing.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/T16/T2/T4/T18 governed route, the T6 delivery contract was re-issued under
the published delegation and the unchanged Phase-G verdict recorded on the new live contract.
Every write used `scripts/programme-record.py` with its evidence file present first, and was
read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23ac3-3416-7455-8ff5-3b5b47d5c4fb`, body preserved + `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` + `revision_note` + `enacting_actions: ["architecture.reviews_record"]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ffa-a293-7b39-a0f1-717368dfd40d` draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `approved`, subject contract `01a27ffa-a293-7b39-a0f1-717368dfd40d`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffb-3d7f-77ae-9a00-92538d320419`, status approved; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffb-3d7f-77ae-9a00-92538d320419`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ffa-a293-7b39-a0f1-717368dfd40d` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ffa-a293-7b39-a0f1-717368dfd40d`, level `compliant`, same findings, outcome and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ffb-876a-7ca2-8ec2-bf3ed8a5c7fc`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23ac3-3416-7455-8ff5-3b5b47d5c4fb` remains in the record as
`superseded` with `superseded_by_id = 01a27ffa-a293-7b39-a0f1-717368dfd40d`; its historical
review `01a23ac3-44d1-73d2-8599-4a08a13bee6c` remains on the superseded row. The new live
contract's review carries the same compliant verdict, findings and evidence, now citing the
published delegation id.

## Read-back

A fresh live snapshot through the deployed binary (`--git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z) shows the
live delivery contract `01a27ffa-a293-7b39-a0f1-717368dfd40d` (v2, approved by board decision
`01a27ffb-3d7f-77ae-9a00-92538d320419`), the superseded predecessor, and review
`01a27ffb-876a-7ca2-8ec2-bf3ed8a5c7fc` with the published delegation. `python3
scripts/verify-project.py --project T6 --snapshot docs/design/data --evidence-dir
docs/evidence/rework` exits 0 (17 checks, 0 failures; receipt `docs/evidence/rework/T6.json`).
