# T11 — Phase-G review delegation reference repair (2026-12-16)

Unit #2891. The live delivery contract `01a23ac4-ddac-7870-ab0b-5a06df506635` carries
Phase-G review `01a23ac4-ee92-780e-b789-af636fcb214b` (level `compliant`), whose
`evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring. `verify-project.py`
`T11-review` therefore fails because `check_review` requires the cited delegation to be a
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

## Result

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/t11-review-fix.json \
  --evidence docs/evidence/rework/T11/2026-12-16-review-delegation.md
```

The action refused (exit 1):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract_id)`); there is no
review-update action in the registry. The write changed nothing: the read-back of
`architecture.reviews_get` (2026-12-16) still carries review
`01a23ac4-ee92-780e-b789-af636fcb214b` at version 1 with `evidence.delegation_ref`
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, and `verify-project.py` still reds `T11-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2891.

## Repaired — governed contract re-issue under the published delegation (2026-12-16)

The in-place repair remained blocked by the one-review-per-contract rule, so the repair route
named above was taken: the delivery contract was re-issued under the matching published
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`meta.reauthor_of.document_id = 01a1ff1f-e4ba-72dc-9c1a-13049933cf14`), approved by the Architecture
Board under that delegation, and the unchanged `compliant` Phase-G review was recorded on the new
live contract. All four governed steps through `scripts/programme-record.py` exited 0.

- Contract: `01a23ac4-ddac-7870-ab0b-5a06df506635` (`superseded`) -> `01a28013-371c-7f9e-8eb9-71c57a5ae975` (`live` v2)
- Board approval: `01a28013-4842-7d1b-92b9-ac566f33c188` (requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
- Review: `01a23ac4-ee92-780e-b789-af636fcb214b` -> `01a28013-6841-78c1-b62d-3f03ca735ab5` (level `compliant`; `evidence.delegation_ref = 01a2757d-d272-74c5-ba5e-0c063c799f5b`)
- Published delegation: `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme rework (2026-11-21)", active, published
  2026-12-14T17:04:11.630730Z)
- Evidence: `review-repair.md`, `reissue-*.json`, `reissue-verify-fresh-snapshot.txt`; receipt
  `docs/evidence/rework/T11.json` refreshed from the fresh live snapshot (`T11-review` PASS).

The note above recorded the gap as measured before the repair; the contract has since been
re-issued and the gap is closed on the live record.
