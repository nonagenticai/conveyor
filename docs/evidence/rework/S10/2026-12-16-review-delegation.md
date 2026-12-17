# S10 — Phase-G review delegation reference repair (2026-12-16)

Unit #2875. The live delivery contract `01a23cfd-c927-7269-9aea-afb1873dacb1` carries
Phase-G review `01a2420e-366b-727e-9873-563a52e4278f` (level `compliant`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`S10-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `outcome` and `evidence` (with `delegation_ref` replaced
by `01a2757d-d272-74c5-ba5e-0c063c799f5b`).

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s10-review-fix-payload.json \
  --evidence docs/evidence/rework/S10/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`. The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract_id)`); there is no
review-update action in the registry. The write changed nothing: the read-back of
`architecture.reviews_get` for `01a2420e-366b-727e-9873-563a52e4278f` (2026-12-16) still
carries `evidence.delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and
`verify-project.py` still reds `S10-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2875.


## Repair completed (2026-12-16, unit #2870 batch B)

Following the S00 governed reissue chain, the live delivery contract was re-issued under the
published standing-delegation decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`: `architecture.contracts_request`,
`architecture.board_decide`, `architecture.contracts_approve` and `architecture.reviews_record`
(all through `scripts/programme-record.py`, each with its evidence file and read-back; see
`review-repair.md` and `reissue-*.json` in this directory). The new live contract is
`01a27fff-f904-7069-b43f-6b0ca1a6eec6` (superseding `01a23cfd-c927-7269-9aea-afb1873dacb1`) and its Phase-G review is `01a28000-2863-7e89-8956-a4e08338f387`, preserving the level,
findings and evidence and citing the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`. The superseded contract
`01a23cfd-c927-7269-9aea-afb1873dacb1` remains in the record with its historical review `01a2420e-366b-727e-9873-563a52e4278f`. On a fresh read-only live
snapshot (manifest `reissue-snapshot-manifest.json`), `verify-project.py` `S10-contract` and
`S10-review` pass; the receipt (`docs/evidence/rework/S10.json`) records the remaining
unrelated open standards packages.
