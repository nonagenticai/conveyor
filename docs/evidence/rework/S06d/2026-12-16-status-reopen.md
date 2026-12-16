# S06d — status reconciled to the measured acceptance (2026-12-16)

Unit #2871, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 docs pages).
- `python3 scripts/verify-project.py --project S06d --snapshot docs/design/data` → red: 20
  checks, failures on `S06d-review` and `gate`. The new capability check
  `S06d-connector-gate` passes (`python3 -I scripts/check-s06d-connector-gate.py --self-test`
  → 5 clauses, 19 tests, the §5 gate record and 8 affected binaries mapped and bound, exit 0).
- P2 output provenance: all 34 S06d outputs carry a recorded gate and a real owner
  (`georgiedekker`), no placeholder/TODO marker and no thin body, but 0 of 34 carry a recorded
  commit (`provenance.commit = null`; rendered `data-provenance-commit="unrecorded"`) — the
  shared pack mechanism delivered by #2918 / the batch provenance unit is absent on this
  branch. Recorded in `docs/evidence/rework/S06d/output-provenance.json`.
- `S06d-review` fails because the live contract's Phase-G review cites the unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; `architecture.reviews_record` refused 409
  (one review per contract) — `docs/evidence/rework/S06d/2026-12-16-review-delegation.md`.
- The live row was `closed` at version 13 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 14, previously `closed` at version 13)
- `meta.reopen_reason`: the measured P1/P2 gaps (`S06d-review` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the governed repair was refused 409; P2 output commit
  provenance follows shared mechanism #2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2871); no scope or delivery change`
- `meta.reopen_scope`: the standing `S06d-connector-gate` check and acceptance manifest; the
  Phase-G review delegation reference and the shared output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T16:49:22.823122+00:00`

The read-back is stored at `docs/evidence/rework/S06d/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

- `S06d-review` (P0) — the live delivery contract `01a23cfb-5f9c-75f7-907e-dba45699ef32`'s
  Phase-G review cites the unpublished `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed
  repair through `architecture.reviews_record` refused 409.
- `gate` (P0) — aggregates `S06d-review`.
- P2 output provenance (shared code) — all 34 outputs' commit provenance is unrecorded until
  the shared pack mechanism (#2918) lands; gate, owner and page body pass.

Passing: `S06d-project` (active after this action), `S06d-baseline`, `S06d-charter`,
`S06d-closure-outputs`, `S06d-contract`, `S06d-closure-gate`, `S06d-waivers`,
`S06d-pi-cadence`, `S06d-pi-plan`, `S06d-pi-objectives`, `S06d-lessons`, `S06d-wsjf`,
`S06d-demo-credits`, `S06d-product`, `S06d-artefact-standard`, `S06d-rework`, and the new
executable capability check `S06d-connector-gate`.
