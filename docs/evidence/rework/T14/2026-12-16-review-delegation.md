# T14 — Phase-G review delegation reference repair (2026-12-16)

Unit #2894. The live delivery contract `01a23ac5-8ddd-742e-aed9-d821772fc776` carries
Phase-G review `01a23ac5-9f01-7e8b-9f00-6f16c92200e0` (level `consistent`), whose
`evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`T14-review` therefore fails because `check_review` requires the cited delegation to be a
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
  --input @/tmp/t14-review-fix.json \
  --evidence docs/evidence/rework/T14/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (the default admin CLI actor is
`FR Test`, the requester, so the actor was passed explicitly). The action refused:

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
`01a23ac5-9f01-7e8b-9f00-6f16c92200e0` with `evidence.delegation_ref`
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, and `verify-project.py` still reds `T14-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2894.

## Follow-up — governed re-issue completed (2026-12-16, unit #2892 batch E)

The superseding route was taken under issue #2892 batch E: the live delivery contract was
re-issued under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` as
contract `01a2800e-19eb-7c4b-8755-0407618353b7` (approved by board decision
`01a2800e-44a2-7c17-bea0-7b5c4ffbeb9d`, approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`), and
the unchanged `consistent` Phase-G verdict was recorded on it as review
`01a2800e-8d0c-7232-8cae-404bb3a5db91`. The predecessor contract
`01a23ac5-8ddd-742e-aed9-d821772fc776` is `superseded` with `superseded_by_id =
01a2800e-19eb-7c4b-8755-0407618353b7`, and its historical review remains on it. Full chain,
evidence files and live read-backs: `review-repair.md` and `post-live-readback.json`. The
installed snapshot predates these live writes, so `docs/evidence/rework/T14.json` remains red
on `T14-review` until the next design-pack publish carries the repaired rows.
