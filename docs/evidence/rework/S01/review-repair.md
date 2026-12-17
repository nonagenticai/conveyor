# S01 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

## Measured gap

The live delivery contract `01a23cf6-2646-7ddd-aa2c-4e3f2204da3a` carried Phase-G review
`01a2420e-0619-7a8f-9083-bb2819f7022b` (level `compliant`, recorded 2026-12-04). Its
`evidence.delegation_ref` named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the standing-delegation
document re-authored in place during the 2026-12 re-authoring: the old row is now
`publishable=false`, `published_at=null`, and the published replacement is
`01a2757d-b30b-7256-990c-b6bed029befa` (decision, active, publishable, published 2026-12-14,
same content hash `aa956109a905a192abf703bd1d0bc31c0ffaddb4b10e17860b25ae1409947190`).

On a fresh live snapshot `python3 scripts/verify-project.py --project S01` failed `S01-review`:
`the live contract's review's delegation_ref is missing or unpublished`.

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` was invoked on the live delivery contract with the same project,
contract, level, findings and evidence object, citing the published replacement delegation
`01a2757d-b30b-7256-990c-b6bed029befa`, by the delegated approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester. The action
refused **409**:

```
architecture.reviews_record refused (409): the compliance review: this delivery contract already
records its one level
```

`record_review_tx` inserts with `ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING`, and
`architecture` exposes no review update action. The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the same governed pattern as T2/T4/T19F (#2904), the S01 delivery contract was re-issued
under the published delegation and the Phase-G review recorded on the new live contract. Every
write used `scripts/programme-record.py` with the evidence file present first, and read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (supersedes `01a23cf6-2646-7ddd-aa2c-4e3f2204da3a`, body preserved + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27fa4-ab0f-760a-9dfa-109a0405310c` created draft, read back — `docs/evidence/rework/S01/reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`approved`, subject contract `01a27fa4-ab0f-760a-9dfa-109a0405310c`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27fa4-cda4-76dc-937c-3732e57a9d54`, status approved, rule decision via published delegation — `reissue-board-decide.json`, `reissue-board-readback.json` |
| Approve contract | `architecture.contracts_approve` (If-Match 1, approval `01a27fa4-cda4-76dc-937c-3732e57a9d54`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a27fa4-ab0f-760a-9dfa-109a0405310c` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27fa4-ab0f-760a-9dfa-109a0405310c`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` | `conveyor-approver` | review `01a27fa5-5c2c-77a8-a247-28ef2611ca6d`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23cf6-2646-7ddd-aa2c-4e3f2204da3a` remains in the record as
`superseded` with `superseded_by_id` naming its successor; its historical review
`01a2420e-0619-7a8f-9083-bb2819f7022b` remains on the superseded row. The new live contract's
review carries the same compliant verdict, findings and evidence, now citing the published
delegation id.

## Read-back

Refreshed snapshot (live database, `--git-sha 5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`)
shows the live delivery contract `01a27fa4-ab0f-760a-9dfa-109a0405310c`, the approved board
decision `01a27fa4-cda4-76dc-937c-3732e57a9d54`, and review
`01a27fa5-5c2c-77a8-a247-28ef2611ca6d` with the published delegation; `verify-project.py
--project S01` then exits 0 (receipt `docs/evidence/rework/S01.json`).
