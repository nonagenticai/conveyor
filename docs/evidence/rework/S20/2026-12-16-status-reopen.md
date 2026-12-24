# S20 — status reconciled to the measured acceptance (2026-12-16)

Unit #2885, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 docs pages).
- `python3 scripts/verify-project.py --project S20 --snapshot docs/design/data` → red: 20
  checks, failures on `S20-review`, `gate` and `closed-on-red`. The new capability check
  `S20-eval-gate` passes (`python3 -I scripts/check-s20-eval-gate.py --self-test` → 11 clauses
  and 18 tests mapped and bound, migration ledger 0029 and served-spec lock agree, exit 0).
- P2 output provenance: all 34 S20 outputs carry a recorded gate and a real owner
  (`georgiedekker`); no page renders `Gate unrecorded`; no page has a placeholder/TODO stub or a
  thin body; but 0 of 34 carry a recorded commit (`provenance.commit = null`; rendered
  `data-provenance-commit="unrecorded"`) — the shared pack mechanism delivered by #2918 / the
  batch provenance unit is absent on this branch. Recorded in
  `docs/evidence/rework/S20/output-provenance.json`.
- `S20-review` fails because the live contract's Phase-G review cites the unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; `architecture.reviews_record` refused 409
  (one review per contract) — `docs/evidence/rework/S20/2026-12-16-review-delegation.md`.
- The live row was `closed` at version 16 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 17, previously `closed` at version 16)
- `meta.reopen_reason`: the measured P1/P2 gaps (`S20-review` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the governed repair was refused 409; P2 output commit
  provenance follows shared mechanism #2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2885); no scope or delivery change`
- `meta.reopen_scope`: the standing `S20-eval-gate` check and acceptance manifest; the Phase-G
  review delegation reference and the shared output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:34:41.480816+00:00`

The read-back is stored at `docs/evidence/rework/S20/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

- `S20-review` (P0) — the live delivery contract `01a23d04-62da-79ed-ab8a-92413f2bb1cd`'s
  Phase-G review `01a2420e-5204-7777-ab23-473f72f85ccb` cites the unpublished
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` refused 409 (one review per contract, no update action). The
  delegation document exists live with `status: active` and `published_at: null`; publishing
  it needs its own `document/<id>` approval gate outside this unit.
- `gate` (P0) — aggregates `S20-review`.
- P2 output provenance (shared code) — all 34 outputs' commit provenance is unrecorded until
  the shared pack mechanism (#2918) lands; gate, owner and page body pass.

Passing: `S20-project` (active after this action), `S20-baseline`, `S20-charter`,
`S20-closure-outputs`, `S20-contract`, `S20-closure-gate`, `S20-waivers`, `S20-pi-cadence`,
`S20-pi-plan`, `S20-pi-objectives`, `S20-lessons`, `S20-wsjf`, `S20-demo-credits`,
`S20-product`, `S20-artefact-standard`, `S20-rework`, and the new executable capability check
`S20-eval-gate`.
