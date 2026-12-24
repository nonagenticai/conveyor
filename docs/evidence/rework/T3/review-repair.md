# T3 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2903. The live delivery contract `01a23ac8-66be-702b-91ef-f5b4f619632c` carried
Phase-G review `01a23ac8-7815-78d3-8110-13a9ba249f76` (level `compliant`, recorded
2026-12-03). Its `evidence.delegation_ref` named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, the
standing-delegation extension document (`f0ed9dc4…`, unit #526) unpublished in the 2026-12
re-authoring. `verify-project.py` `T3-review` therefore failed: "the live contract's review's
delegation_ref is missing or unpublished…".

The published re-authored replacement of the same content
(`f0ed9dc4251af07eda0a0f5a8361b8f312a4aa3d9ce774b506fabf5e9e77e9e0`) is document
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", decision, active, publishable, published 2026-12-14).

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the existing live delivery contract with the same
project, contract, level, findings and evidence object, citing the published replacement
delegation, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — distinct from the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`. The action refused **409**
(`reviews-record-same-contract.err`):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`record_review_tx` inserts with `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`,
and the registry exposes no review-update action: the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/S01/T2/T4/T19F governed route, the T3 delivery contract was re-issued under
the published delegation and the unchanged Phase-G verdict recorded on the new live contract.
Every write used `scripts/programme-record.py` with its evidence file present first and was
read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23ac8-66be-702b-91ef-f5b4f619632c`, body preserved with `delegation_ref` updated, `revision_note`, `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ffc-da1a-75d2-adb3-014602e5392e` created draft, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; `approved`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, subject contract `01a27ffc-da1a-75d2-adb3-014602e5392e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffc-fc90-71be-8385-67fa953923a5`, status approved; board read back — `reissue-board-decide.json`, `reissue-board-readback.json` |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffc-fc90-71be-8385-67fa953923a5`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ffc-da1a-75d2-adb3-014602e5392e` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ffc-da1a-75d2-adb3-014602e5392e`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ffd-62ff-7ca5-a625-b72267900f56`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23ac8-66be-702b-91ef-f5b4f619632c` remains in the record as
`superseded`; its historical review `01a23ac8-7815-78d3-8110-13a9ba249f76` remains on the
superseded row. The new live contract's review carries the same compliant verdict, findings
and evidence, now citing the published delegation id.

Clerical note: the re-issued contract's free-text `revision_note` accidentally names the
replacement `01a2757d-d272-74c5-ba5e-0c063c799f5b` where it says "which superseded …"; the
superseded delegation is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The structured
`delegation_ref`, the board decision, the approval and the review's `evidence.repoint` and
`evidence.delegation_ref` are all correct.

## Read-back

A fresh live snapshot generated through the deployed pod binary (`--git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z) shows the live
delivery contract `01a27ffc-da1a-75d2-adb3-014602e5392e` (v2, approved by board decision
`01a27ffc-fc90-71be-8385-67fa953923a5`), the superseded predecessor, and review
`01a27ffd-62ff-7ca5-a625-b72267900f56` with the published delegation.
`python3 scripts/verify-project.py --project T3 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
then exited 0 (19 checks, 0 failures; receipt `docs/evidence/rework/T3.json`, green).
