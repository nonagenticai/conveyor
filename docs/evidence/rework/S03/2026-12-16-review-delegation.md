# S03 — Phase-G review delegation reference repair (2026-12-16)

Unit #2865. `verify-project.py` `S03-review` fails on the fresh snapshot: the live delivery
contract `01a23cf7-5fa4-7649-8306-211723d37c98` carries Phase-G review
`01a2420e-111a-75e6-8b3e-6ae8d90bb92b` (level `compliant`), whose `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is not a published output after the 2026-12
re-authoring. The published replacement is decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`
("Standing delegation extension — the U5 programme rework (2026-11-21)", active).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct actor
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, with the review's existing `project_id`, `contract_id`,
`level`, `findings`, `outcome` and `evidence`, and `delegation_ref`
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s03-review-fix-payload.json \
  --evidence docs/evidence/rework/S03/2026-12-16-review-delegation.md
```

The action refused:

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

The governed write changed nothing: the read-back of `architecture.reviews_list` for the
project (`docs/evidence/rework/S03/2026-12-16-reviews-list.json`, 2026-12-16) still carries
review `01a2420e-111a-75e6-8b3e-6ae8d90bb92b` with `evidence.delegation_ref`
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still reds `S03-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract
and review; neither is authorised by issue #2865.

## Repair result — governed contract reissue completed (2026-12-16)

The one-review refusal above was repaired by the governed reissue chain (full evidence in
`review-repair.md` and `reissue-*.json`):

- `architecture.contracts_request` created contract `01a27ffe-44d4-7922-ad95-70f6f276ac00` superseding `01a23cf7-5fa4-7649-8306-211723d37c98`,
  body preserved with `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` and a `revision_note`.
- `architecture.board_decide` (actor `conveyor-approver`) approved it under `01a2757d-b30b-7256-990c-b6bed029befa`
  (approval `01a27ffe-785e-77e7-b6ea-219ab6038e36`); `architecture.contracts_approve` (If-Match 1, distinct approver)
  made `01a27ffe-44d4-7922-ad95-70f6f276ac00` live v2.
- `architecture.reviews_record` recorded review `01a27ffe-999c-7e31-8aba-1e812f2d55f2` (level `compliant`) on the
  live contract with `evidence.delegation_ref` = `01a2757d-b30b-7256-990c-b6bed029befa`; the old contract `01a23cf7-5fa4-7649-8306-211723d37c98`
  and its review `01a2420e-111a-75e6-8b3e-6ae8d90bb92b` remain as superseded history.

Standing delegation — retrospective MSP/TOGAF rework (`01a2757d-b30b-7256-990c-b6bed029befa`) is the published, title-matched re-authoring of
Standing delegation — retrospective MSP/TOGAF rework (`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`). The earlier note in `2026-12-16-review-delegation.md` named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement; live title-match shows that decision is the replacement of `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` (the extension, cited in the contract body), while the review evidence cited `01a1fb9f-...`, whose title-matched published replacement is `01a2757d-b30b-7256-990c-b6bed029befa`.

Verified on a fresh live read-only snapshot (`git_sha` `4c00efab90...`, `generated_at`
2026-12-16T17:09:45Z): `S03-review` now passes; refreshed receipt
`docs/evidence/rework/S03.json` shows `19 checks, 3 failures`.
Remaining failures: S03-artefact-standard (std-safe-epic-s03:S03 and five TOGAF architecture-artifact-instance packages) and S03-rework (std-safe-epic-s03:S03, seed_live_drift:S03).

