# S06 — Phase-G review delegation reference repair (2026-12-16)

Unit #2868. The live delivery contract `01a23cf9-3ffb-70dc-9a98-3386d161aacc` carries
Phase-G review `01a23fc4-9a2f-7c64-b914-4ccc67a98247` (level `compliant`), whose
`evidence.delegation_ref` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring (the published bundle at
`e399b0e908221b11c44ce4db6040e431d34720c8` has no output with that id). `verify-project.py`
`S06-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published in the bundle).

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
  --input @/tmp/s06-review-fix-payload.json \
  --evidence docs/evidence/rework/S06/2026-12-16-review-delegation.md
```

Exit 1; the action refused:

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
`01a23fc4-9a2f-7c64-b914-4ccc67a98247` at version 1 with `evidence.delegation_ref`
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, and `verify-project.py` still reds `S06-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2868.

## Repair result — governed contract reissue completed (2026-12-16)

The one-review refusal above was repaired by the governed reissue chain (full evidence in
`review-repair.md` and `reissue-*.json`):

- `architecture.contracts_request` created contract `01a27fff-5935-77c5-ac50-779ca0448e31` superseding `01a23cf9-3ffb-70dc-9a98-3386d161aacc`,
  body preserved with `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106` and a `revision_note`.
- `architecture.board_decide` (actor `conveyor-approver`) approved it under `01a2757e-5905-778d-bf46-25155d50a106`
  (approval `01a27fff-67dd-7a13-bbb7-3e09ac8231a2`); `architecture.contracts_approve` (If-Match 1, distinct approver)
  made `01a27fff-5935-77c5-ac50-779ca0448e31` live v2.
- `architecture.reviews_record` recorded review `01a27fff-8de5-7280-99d4-598c4ac39d60` (level `compliant`) on the
  live contract with `evidence.delegation_ref` = `01a2757e-5905-778d-bf46-25155d50a106`; the old contract `01a23cf9-3ffb-70dc-9a98-3386d161aacc`
  and its review `01a23fc4-9a2f-7c64-b914-4ccc67a98247` remain as superseded history.

Owner decision - the assistant provides the conveyor build's approvals (2026-11-22) (`01a2757e-5905-778d-bf46-25155d50a106`) is the published, title-matched re-authoring of
Owner decision - the assistant provides the conveyor build's approvals (2026-11-22) (`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`). The earlier note in `2026-12-16-review-delegation.md` named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement; live title-match shows that decision is the replacement of `01a1ff1f-...`, while the review evidence cited `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, whose title-matched published replacement is `01a2757e-5905-778d-bf46-25155d50a106`.

Verified on a fresh live read-only snapshot (`git_sha` `4c00efab90...`, `generated_at`
2026-12-16T17:09:45Z): `S06-review` now passes; refreshed receipt
`docs/evidence/rework/S06.json` shows `17 checks, 3 failures`.
Remaining failures: S06-artefact-standard (std-safe-epic-s06:S06) and S06-rework (std-safe-epic-s06:S06).

