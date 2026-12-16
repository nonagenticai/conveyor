# S06b — Phase-G review delegation reference repair (2026-12-16)

Unit #2869. The live delivery contract `01a23cf9-db75-7c6c-b419-ce8c818a7211` carries
Phase-G review `01a2420e-1b06-7a95-b498-07b8c3f9cc87` (level `compliant`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`S06b-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `outcome` and `evidence`, and the published
`delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s06b-review-fix.json \
  --evidence docs/evidence/rework/S06b/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester (the default admin CLI actor is `FR Test`, the requester, so the actor was
passed explicitly). The action refused:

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
`01a2420e-1b06-7a95-b498-07b8c3f9cc87` with `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still reds `S06b-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2869.

## Repair result — governed contract reissue completed (2026-12-16)

The one-review refusal above was repaired by the governed reissue chain (full evidence in
`review-repair.md` and `reissue-*.json`):

- `architecture.contracts_request` created contract `01a27fff-a804-75dc-a08b-e865a69b578c` superseding `01a23cf9-db75-7c6c-b419-ce8c818a7211`,
  body preserved with `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` and a `revision_note`.
- `architecture.board_decide` (actor `conveyor-approver`) approved it under `01a2757d-b30b-7256-990c-b6bed029befa`
  (approval `01a27fff-c278-7f72-9484-47754d24241d`); `architecture.contracts_approve` (If-Match 1, distinct approver)
  made `01a27fff-a804-75dc-a08b-e865a69b578c` live v2.
- `architecture.reviews_record` recorded review `01a27fff-e454-72c7-8e3c-1177dc7e4860` (level `compliant`) on the
  live contract with `evidence.delegation_ref` = `01a2757d-b30b-7256-990c-b6bed029befa`; the old contract `01a23cf9-db75-7c6c-b419-ce8c818a7211`
  and its review `01a2420e-1b06-7a95-b498-07b8c3f9cc87` remain as superseded history.

Standing delegation — retrospective MSP/TOGAF rework (`01a2757d-b30b-7256-990c-b6bed029befa`) is the published, title-matched re-authoring of
Standing delegation — retrospective MSP/TOGAF rework (`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`). The earlier note in `2026-12-16-review-delegation.md` named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement; live title-match shows that decision is the replacement of `01a1ff1f-...`, while the review evidence cited `01a1fb9f-...`, whose title-matched published replacement is `01a2757d-b30b-7256-990c-b6bed029befa`.

Verified on a fresh live read-only snapshot (`git_sha` `4c00efab90...`, `generated_at`
2026-12-16T17:09:45Z): `S06b-review` now passes; refreshed receipt
`docs/evidence/rework/S06b.json` shows `19 checks, 3 failures`.
Remaining failures: S06b-artefact-standard (std-safe-epic-s06b:S06b) and S06b-rework (std-safe-epic-s06b:S06b, seed_live_drift:S06b).

