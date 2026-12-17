# T16 — status reconciled to the measured acceptance (2026-12-16)

Unit #2896, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot through the deployed pod binary (`git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`,
  `generated_at` 2026-12-16T14:38:59Z, 17 data files + 2,168 rendered pages).
- `python3 scripts/verify-project.py --project T16` → red: 20 checks, failures on `T16-review`,
  `gate` and `closed-on-red`. P2 passes (all 41 outputs carry gate + commit + owner
  `georgiedekker`; no placeholder or `Gate unrecorded` page); the capability check
  `T16-sop-gate` passes.
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 15 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: the measured P1 failure (review `01a23ac6-9dfe-7ba6-a0d1-0869ebe513c3`
  cites unpublished delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair was
  refused 409)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2896); no scope or delivery change`
- `meta.reopen_scope`: the standing `T16-sop-gate` check and output provenance; the Phase-G
  review delegation reference remains open
- `meta.reopened_at`: `2026-12-16T16:07:27.47682+00:00`

The read-back is stored at `docs/evidence/rework/T16/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T16.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 2,168 rendered
pages verified against the manifest) is red at 19 checks, 4 failures:

- `T16-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `T16-artefact-standard` (P1) — `std-safe-epic-t16:T16` open: an active project owes an epic
  document (§8.2); it was not due while the row was `closed`.
- `T16-rework` (P0) — `std-safe-epic-t16:T16` (P1) and `seed_live_drift:T16` (P1) unresolved on
  the active row.
- `gate` (P0) — aggregates those three red checks.

Passing: `T16-project` (active), `T16-baseline`, `T16-charter`, `T16-closure-outputs`,
`T16-contract`, `T16-closure-gate`, `T16-waivers`, `T16-pi-cadence`, `T16-pi-plan`,
`T16-pi-objectives`, `T16-wsjf`, `T16-demo-credits`, `T16-lessons`, `T16-product` and the new
executable capability check `T16-sop-gate` (`python3 -I scripts/check-t16-sop-gate.py
--self-test` → 5 clauses and 13 tests mapped and bound, exit 0). Output provenance (P2) passes:
all 41 T16 outputs carry a recorded gate, commit and owner `georgiedekker`, no page renders
`Gate unrecorded` or a placeholder, and `node docs/design/scripts/check-outputs.cjs` reports
2,164 page(s) and the index agree.

## Closing the recorded gaps (2026-12-16, same unit)

The three recorded gaps are now resolved by governed writes and recorded in
`2026-12-16-acceptance-repair.md`:

- `T16-review` — the delivery contract was re-issued as `01a27fd3-003b-7c66-a707-6c896cc1abf8`
  (board-approved under the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) and its
  Phase-G review `01a27fd3-7b99-7932-9724-6093c5147f59` (consistent) cites the published
  delegation.
- `T16-artefact-standard` — the SAFe epic for T16 is published as document
  `01a27fd3-ff39-747c-874b-47912450a826` (gate `01a27fd4-265f-7375-87e7-bce3b461058f` decided by
  `conveyor-approver` under the published delegation).
- `seed_live_drift:T16` — `seed/programme.json` reconciles T16 to the measured live status
  `active`.

Post-repair `projects.get` read-back (`2026-12-16-projects-get.json`): T16 `active`, version 16;
the remaining gaps are none. Fresh snapshot (2187 files, 2169 rendered outputs,
`generated_at` 2026-12-16T17:09:23Z): `verify-project.py --project T16` exits 0 with
`T16: green — 19 checks, 0 failures, 0 warnings`.
