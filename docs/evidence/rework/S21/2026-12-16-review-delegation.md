# S21 — Phase-G review delegation reference (2026-12-16)

Unit #2886. The live delivery contract `01a23d04-fb47-76c0-9083-d22ffda38e94` carries
Phase-G review `01a23fc6-e9e6-7f50-a4ec-93d1f7c8aea4` (level `compliant`), whose
`evidence.delegation_ref` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a standing-delegation
document unpublished after the 2026-12 re-authoring. `verify-project.py` `S21-review`
therefore fails because `check_review` requires the cited delegation to be a published output.

The published re-authored replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing
delegation extension — the U5 programme rework (2026-11-21)", decision, active, published).

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`,
`contract_id`, `level`, `findings`, `evidence` and `outcome` and the published `delegation_ref`
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @/tmp/s21-review-fix.json \
  --evidence docs/evidence/rework/S21/2026-12-16-review-delegation.md
```

The actor `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) is distinct from the
contract requester (`01a1cf1e-09dd-7580-99cc-de395f3e86cc`). The action refused (exit 1):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery
contract already records its one level
```

`store::architecture::record_review_tx` inserts with
`ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING RETURNING …` and refuses a second
review on the same contract (`migrations/0054_architecture.sql`,
`architecture_compliance_review_one UNIQUE (tenant_id, project_id, contract_id)`); there is no
review-update action in the registry. The write changed nothing: the read-back of
`architecture.reviews_get` for review `01a23fc6-e9e6-7f50-a4ec-93d1f7c8aea4` (2026-12-16,
exit 0) still carries `evidence.delegation_ref`
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85` and level `compliant`, and `verify-project.py` still
reds `S21-review`.

Repair route (not taken here, outside this unit's scope): a governed action that can amend a
review's evidence, or superseding the live delivery contract and recording a fresh contract and
review; neither is authorised by issue #2886.
