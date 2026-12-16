# T1 — status reconciled to the measured acceptance (2026-12-16)

Unit #2889, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 docs pages).
- `python3 scripts/verify-project.py --project T1 --snapshot docs/design/data` → red: 20
  checks, 3 failures on `T1-review`, `gate` and `closed-on-red`. The new capability check
  `T1-spine-gate` passes (`python3 -I scripts/check-t1-spine-gate.py --self-test`
  → 2 clauses, 11 tests and 4 backing manifest checks mapped and bound, exit 0).
- P2 output provenance: all 34 T1 outputs carry a recorded gate and a real owner
  (`georgiedekker`), no placeholder/TODO marker and no thin body, but 0 of 34 carry a recorded
  commit (`provenance.commit = null`; rendered `data-provenance-commit="unrecorded"`) — the
  shared pack mechanism delivered by #2918 / the batch provenance unit is absent on this
  branch. Recorded in `docs/evidence/rework/T1/output-provenance.json`.
- `T1-review` fails because the live contract's Phase-G review cites the unpublished
  delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; `architecture.reviews_record` refused 409
  (one review per contract) — `docs/evidence/rework/T1/2026-12-16-review-delegation.md`.
- The live row was `closed` at version 20 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 21, previously `closed` at version 20)
- `meta.reopen_reason`: the measured P1/P2 gaps (`T1-review` cites unpublished delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, the governed repair was refused 409; P2 output commit
  provenance follows shared mechanism #2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2889); no scope or delivery change`
- `meta.reopen_scope`: the standing `T1-spine-gate` check and acceptance manifest; the Phase-G
  review delegation reference and the shared output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:31:38.915029+00:00`

The read-back is stored at `docs/evidence/rework/T1/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

- `T1-review` (P0) — the live delivery contract `01a23ac1-6d59-7ac8-af94-89fbbc4d1910`'s
  Phase-G review `01a23ac1-7f27-7b96-8110-802099ef18a9` cites the unpublished delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair through
  `architecture.reviews_record` refused 409.
- `gate` (P0) — aggregates `T1-review`.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest is red; the
  live row is now `active` (above).
- P2 output provenance (shared code) — all 34 outputs' commit provenance is unrecorded until
  the shared pack mechanism (#2918) lands; gate, owner and page body pass.

Passing: `T1-project`, `T1-baseline`, `T1-charter`, `T1-closure-outputs`, `T1-contract`,
`T1-closure-gate`, `T1-waivers`, `T1-pi-cadence`, `T1-pi-plan`, `T1-pi-objectives`,
`T1-wsjf`, `T1-demo-credits`, `T1-lessons`, `T1-product`, `T1-artefact-standard`, `T1-rework`,
and the new executable capability check `T1-spine-gate` (`python3 -I
scripts/check-t1-spine-gate.py --self-test` → 2 clauses, 11 tests and 4 backing manifest checks
mapped and bound, exit 0).
