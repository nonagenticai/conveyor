# S05 — Phase-G review delegation reference repair (2026-12-16)

Unit #2867. The live delivery contract `01a23cf8-9f48-7e30-8852-b2f95201aa8c` carries
Phase-G review `01a23fc3-9e7d-7b72-bf0f-b06da6857c86` (level `compliant`), whose
`evidence.delegation_ref` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a standing-delegation
document that is not a published output after the 2026-12 re-authoring. `verify-project.py`
`S05-review` therefore fails because `check_review` requires the cited delegation to be a
published output.

The published re-authored replacement is document `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", decision, active,
published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings` and `evidence` (with `delegation_ref` replaced by
`01a2757d-d272-74c5-ba5e-0c063c799f5b`).

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s05-review-fix-payload.json \
  --evidence docs/evidence/rework/S05/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`. The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract; there is no review-update action in the registry. The write
changed nothing: the read-back of `architecture.reviews_list` for the project (2026-12-16)
still carries review `01a23fc3-9e7d-7b72-bf0f-b06da6857c86` with `evidence.delegation_ref`
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, and `verify-project.py` still reds `S05-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2867.

## Repair result — governed contract reissue completed (2026-12-16)

The one-review refusal above was repaired by the governed reissue chain (full evidence in
`review-repair.md` and `reissue-*.json`):

- `architecture.contracts_request` created contract `01a27fff-1bdc-75c5-8865-c71046326a21` superseding `01a23cf8-9f48-7e30-8852-b2f95201aa8c`,
  body preserved with `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106` and a `revision_note`.
- `architecture.board_decide` (actor `conveyor-approver`) approved it under `01a2757e-5905-778d-bf46-25155d50a106`
  (approval `01a27fff-2b65-7925-b525-9a3f54d7e9d0`); `architecture.contracts_approve` (If-Match 1, distinct approver)
  made `01a27fff-1bdc-75c5-8865-c71046326a21` live v2.
- `architecture.reviews_record` recorded review `01a27fff-4a7e-7bb1-be36-1a961406dfa3` (level `compliant`) on the
  live contract with `evidence.delegation_ref` = `01a2757e-5905-778d-bf46-25155d50a106`; the old contract `01a23cf8-9f48-7e30-8852-b2f95201aa8c`
  and its review `01a23fc3-9e7d-7b72-bf0f-b06da6857c86` remain as superseded history.

Owner decision - the assistant provides the conveyor build's approvals (2026-11-22) (`01a2757e-5905-778d-bf46-25155d50a106`) is the published, title-matched re-authoring of
Owner decision - the assistant provides the conveyor build's approvals (2026-11-22) (`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`). The earlier note in `2026-12-16-review-delegation.md` named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement; live title-match shows that decision is the replacement of `01a1ff1f-...` (the extension), while the review evidence cited `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, whose title-matched published replacement is `01a2757e-5905-778d-bf46-25155d50a106` ("Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)").

Verified on a fresh live read-only snapshot (`git_sha` `4c00efab90...`, `generated_at`
2026-12-16T17:09:45Z): `S05-review` now passes; refreshed receipt
`docs/evidence/rework/S05.json` shows `17 checks, 3 failures`.
Remaining failures: S05-artefact-standard (std-safe-epic-s05:S05) and S05-rework (std-safe-epic-s05:S05).

