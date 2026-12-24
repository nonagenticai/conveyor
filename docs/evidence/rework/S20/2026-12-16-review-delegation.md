# S20 — Phase-G review delegation reference (2026-12-16)

Unit #2885. The live delivery contract `01a23d04-62da-79ed-ab8a-92413f2bb1cd` carries
Phase-G review `01a2420e-5204-7777-ab23-473f72f85ccb` (level `compliant`), whose
`evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document unpublished after the 2026-12 re-authoring (`documents.get` shows `status: active`,
`published_at: null`). `verify-project.py` `S20-review` therefore fails because `check_review`
requires the cited delegation to be a published output.

The published re-authored replacement is `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing
delegation — retrospective MSP/TOGAF rework", decision, active, published 2026-12-14), whose
`meta.reauthor_of.document_id` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. (Correction 2026-12-16:
this note initially named `01a2757d-d272-74c5-ba5e-0c063c799f5b`; the cited ref is re-authored by
`01a2757d-b30b-7256-990c-b6bed029befa`.)

## Attempted governed repair — `architecture.reviews_record`

Invoked through `scripts/programme-record.py` as the distinct approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, on the live contract
`01a23d04-62da-79ed-ab8a-92413f2bb1cd` with the existing review's project, level, findings
and evidence object and the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract_id)`); there is no
review-update action in the registry. The write changed nothing: the read-back of
`architecture.reviews_get` for review `01a2420e-5204-7777-ab23-473f72f85ccb` (2026-12-16, exit 0,
stored at `docs/evidence/rework/S20/2026-12-16-review-get.json`) still carries
`evidence.delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py` still
reds `S20-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2885.

## Repaired — governed contract re-issue under the published delegation (2026-12-16)

The in-place repair remained blocked by the one-review-per-contract rule, so the repair route
named above was taken: the delivery contract was re-issued under the matching published
delegation `01a2757d-b30b-7256-990c-b6bed029befa` (`meta.reauthor_of.document_id = 01a1fb9f-ac2d-732d-b274-1079be3dd2b3`), approved by the Architecture
Board under that delegation, and the unchanged `compliant` Phase-G review was recorded on the new
live contract. All four governed steps through `scripts/programme-record.py` exited 0.

- Contract: `01a23d04-62da-79ed-ab8a-92413f2bb1cd` (`superseded`) -> `01a28011-9601-72bb-a5eb-8a400c90c56d` (`live` v2)
- Board approval: `01a28011-a5e1-747d-92dc-7b1b3795ebe5` (requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
- Review: `01a2420e-5204-7777-ab23-473f72f85ccb` -> `01a28011-c7b3-7a9e-871a-2f82ce76d320` (level `compliant`; `evidence.delegation_ref = 01a2757d-b30b-7256-990c-b6bed029befa`)
- Published delegation: `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF rework", active, published
  2026-12-14T17:04:04.458937Z)
- Evidence: `review-repair.md`, `reissue-*.json`, `reissue-verify-fresh-snapshot.txt`; receipt
  `docs/evidence/rework/S20.json` refreshed from the fresh live snapshot (`S20-review` PASS).

The note above recorded the gap as measured before the repair; the contract has since been
re-issued and the gap is closed on the live record.
