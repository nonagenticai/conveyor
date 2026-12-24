# S06d — Phase-G review delegation reference (2026-12-16)

Unit #2871. The live delivery contract `01a23cfb-5f9c-75f7-907e-dba45699ef32` carries
Phase-G review `01a2420e-2418-7d0e-bbf7-2c6e159abdbc` (level `compliant`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document unpublished after the 2026-12 re-authoring. `verify-project.py` `S06d-review`
therefore fails because `check_review` requires the cited delegation to be a published output.

The published re-authored replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing
delegation extension — the U5 programme rework (2026-11-21)", decision, active, published).

## Attempted governed repair — `architecture.reviews_record`

`architecture.reviews_record` was invoked through `scripts/programme-record.py` as the
distinct approver `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), never the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, on the live contract
`01a23cfb-5f9c-75f7-907e-dba45699ef32` with the existing review's project, level, findings
and evidence object and the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s06d-review-fix-payload.json \
  --evidence docs/evidence/rework/S06d/2026-12-16-review-delegation.md
```

The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract_id)`); there is no
review-update action in the registry. The write changed nothing: the read-back of
`architecture.reviews_get` for review `01a2420e-2418-7d0e-bbf7-2c6e159abdbc` (2026-12-16, exit 0)
still carries `evidence.delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and
`verify-project.py` still reds `S06d-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review (the pattern S01/T2/T4/T19F used); neither is authorised by issue #2871.


## Repair completed (2026-12-16, unit #2870 batch B)

Following the S00 governed reissue chain, the live delivery contract was re-issued under the
published standing-delegation decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`: `architecture.contracts_request`,
`architecture.board_decide`, `architecture.contracts_approve` and `architecture.reviews_record`
(all through `scripts/programme-record.py`, each with its evidence file and read-back; see
`review-repair.md` and `reissue-*.json` in this directory). The new live contract is
`01a27ffe-df70-7e65-af39-58ebaedd8ccb` (superseding `01a23cfb-5f9c-75f7-907e-dba45699ef32`) and its Phase-G review is `01a27fff-1046-725c-a97d-add625de8fdd`, preserving the level,
findings and evidence and citing the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`. The superseded contract
`01a23cfb-5f9c-75f7-907e-dba45699ef32` remains in the record with its historical review `01a2420e-2418-7d0e-bbf7-2c6e159abdbc`. On a fresh read-only live
snapshot (manifest `reissue-snapshot-manifest.json`), `verify-project.py` `S06d-contract` and
`S06d-review` pass; the receipt (`docs/evidence/rework/S06d.json`) records the remaining
unrelated open standards packages.
