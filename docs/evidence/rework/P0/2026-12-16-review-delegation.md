# P0 — Phase-G review delegation reference (2026-12-16)

Unit #2860. The live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` carries
Phase-G review `01a2420d-f6ef-7a68-89b3-0c9a5a393121` (level `compliant`, recorded 2026-12-04),
whose `evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation
document that is no longer published after the 2026-12 re-authoring (the published bundle at
`e399b0e908221b11c44ce4db6040e431d34720c8` has no output with that id). The published
re-authored replacement is decision `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing
delegation — retrospective MSP/TOGAF rework", active, published 2026-12-14; same content hash as
the superseded row).

`python3 scripts/verify-project.py --project P0` fails `P0-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Planned governed action

`architecture.reviews_record` through `scripts/programme-record.py` as the distinct approver
`conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — never the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` — with the review's existing `project_id`, `contract_id`,
`level`, `findings`, `outcome` and `evidence` (plus `repoint`, and `delegation_ref` replaced by
`01a2757d-b30b-7256-990c-b6bed029befa`). Input:
`docs/evidence/rework/P0/2026-12-16-review-fix-input.json`.

## Result — BLOCKED (409, one review per contract)

The governed write was invoked live through `scripts/programme-record.py`:

```
python3 scripts/programme-record.py \
  --actor-id 01a1e8a7-8b23-76a9-9114-aafb95f7a545 \
  --action architecture.reviews_record \
  --input @docs/evidence/rework/P0/2026-12-16-review-fix-input.json \
  --evidence docs/evidence/rework/P0/2026-12-16-review-delegation.md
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
`projects.get` / the installed snapshot still carries review `01a2420d-f6ef-7a68-89b3-0c9a5a393121`
with `evidence.delegation_ref` `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and `verify-project.py`
still reds `P0-review`.

The governed contract-reissue chain recorded in the S00/S01 precedent
(`docs/evidence/rework/S00/review-repair.md`) was not taken here: P2 output commit provenance is
also open on this branch (shared #2918 gap), so the live row must be reopened with the remaining
gaps recorded regardless. The red is recorded honestly in `docs/evidence/rework/P0.json` and in
the reopened row's `meta.reopen_reason` / `meta.reopen_scope`.

## Repair completed — governed contract re-issue (2026-12-16)

The S00 governed chain was executed live on 2026-12-16 (see `review-repair.md` and the
`reissue-*.json` read-backs): the delivery contract was re-issued as
`01a2800d-66b0-7f9d-9681-d975ced7f458` (live v2, superseding
`01a23cf4-16b0-71c3-89af-1b1986f6d4de`), approved by board decision
`01a2800d-ab90-7a41-ae13-e7b2c9d1d0b0` under delegation
`01a2757d-b30b-7256-990c-b6bed029befa`, and the unchanged compliant Phase-G review
`01a2800d-f954-7b26-bc84-89bf4f56b96b` was recorded on the new live contract citing the
published delegation. The installed snapshot (`docs/design/data`, `generated_at`
`2026-12-16T14:38:59Z`) predates these writes, so the regenerated `P0.json` receipt still
reds `P0-review`, `gate` and `closed-on-red` until the next published bundle carries the live
rows.
