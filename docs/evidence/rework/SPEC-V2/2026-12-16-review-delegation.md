# SPEC-V2 — Phase-G review delegation reference repair (2026-12-16)

Unit #2887. The live delivery contract `01a23d05-95e0-7ddc-8a7d-ee113a8f850e` (version 2,
requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carries Phase-G review
`01a2420e-56c3-7ed9-8dda-3d5b44926043` (level `compliant`), whose `evidence.delegation_ref` is
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation document that is no longer
published after the 2026-12 re-authoring. `verify-project.py` `SPEC-V2-review` therefore fails
because `check_review` requires the cited delegation to be a published output.

The published re-authored replacement is document `01a2757d-b30b-7256-990c-b6bed029befa`
("Standing delegation — retrospective MSP/TOGAF rework", decision, active, published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `outcome` and `evidence` (with `delegation_ref` replaced
by `01a2757d-b30b-7256-990c-b6bed029befa`).

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/specv2-review-fix-payload.json \
  --evidence docs/evidence/rework/SPEC-V2/2026-12-16-review-delegation.md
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
`architecture.reviews_list` for the project (2026-12-16) still carries review
`01a2420e-56c3-7ed9-8dda-3d5b44926043` with `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still reds `SPEC-V2-review`.

Repair route recorded for a follow-up governed unit: supersede the live delivery contract and
record a fresh contract and review under the published delegation (the S00 precedent in
`docs/evidence/rework/S00/review-repair.md`), or add a governed action that amends a review's
evidence; neither is taken on this slice because the row is reconciled open with this gap
recorded.

## Repair completed — governed contract re-issue (2026-12-16)

The S00 governed chain was executed live on 2026-12-16 (see `review-repair.md` and the
`reissue-*.json` read-backs): the delivery contract was re-issued as
`01a2800e-332c-75a1-8e14-aa98d1f89e8c` (live v2, superseding
`01a23d05-95e0-7ddc-8a7d-ee113a8f850e`), approved by board decision
`01a2800e-526d-72a2-9069-3f8e3d4f87bd` under delegation
`01a2757d-b30b-7256-990c-b6bed029befa`, and the unchanged compliant Phase-G review
`01a2800e-a419-704e-9ba9-1425db10df30` was recorded on the new live contract citing the
published delegation. The installed snapshot (`docs/design/data`, `generated_at`
`2026-12-16T14:38:59Z`) predates these writes, so the regenerated `SPEC-V2.json` receipt still
reds `SPEC-V2-review`, `gate` and `closed-on-red` until the next published bundle carries the
live rows.
