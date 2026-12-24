# S08 — status reconciled to the measured acceptance (2026-12-16)

Unit #2873, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z).
- P1: `python3 scripts/verify-project.py --project S08` refreshed `docs/evidence/rework/S08.json`
  red — the new executable capability check `S08-render-export-gate`
  (`python3 -I scripts/check-s08-render-export-gate.py --self-test` → 2 clauses and 21 tests
  mapped and bound; 9 golden artefacts and 4 XMI fixtures verified, exit 0) passes, but
  `S08-review` fails: the live delivery contract `01a23cfc-8ef4-78b0-a063-6e56451c0703`'s
  Phase-G review `01a2420e-2d71-7b28-8482-88493970de49` cites delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, which is no longer published after the 2026-12
  re-authoring; the published replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- P2: every one of the 34 S08 published outputs records its gate and owner (`georgiedekker`),
  with no `Gate unrecorded`, placeholder/TODO, thin or test-identity body, but **all 34 carry
  `commit: null` and render `data-provenance-commit="unrecorded"`**. The commit backfill is the
  shared output-provenance mechanism (#2918 / #2857), absent from this branch; it is not edited
  here. The measurement is recorded at
  `docs/evidence/rework/S08/2026-12-16-output-provenance.json`.
- The live row was `closed` at version 13 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation extension
for the U5 programme rework), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 14, previously `closed` at version 13)
- `meta.reopen_reason`: measured acceptance is red and output provenance unrecorded — the live
  contract's Phase-G review cites unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`,
  and 34/34 published outputs carry `provenance.commit=null` rendering unrecorded
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2873); no scope or delivery change`
- `meta.reopen_scope`: the executable `S08-render-export-gate` check and output provenance; the
  Phase-G review delegation reference remains open
- `meta.reopened_at`: `2026-12-16T16:48:54.466985+00:00`

The read-back is stored at `docs/evidence/rework/S08/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S08.json` (installed snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red at 20
checks, 3 failures:

- `S08-review` (P0) — the live delivery contract `01a23cfc-8ef4-78b0-a063-6e56451c0703`'s
  Phase-G review `01a2420e-2d71-7b28-8482-88493970de49` cites delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, unpublished after the 2026-12 re-authoring; the
  published replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b`. `architecture.reviews_record`
  refuses a second review per contract (`409`); the repair is outside this unit's scope.
- `gate` (P0) — aggregates the red `S08-review` check.
- `closed-on-red` (P0) — the snapshot still carried the pre-reopen `closed` row; the live
  read-back now reads `active` at version 14.

Passing: `S08-project`, `S08-baseline`, `S08-charter`, `S08-closure-outputs`, `S08-contract`,
`S08-closure-gate`, `S08-waivers`, `S08-pi-cadence`, `S08-pi-plan`, `S08-pi-objectives`,
`S08-wsjf`, `S08-demo-credits`, `S08-lessons`, `S08-product`, `S08-artefact-standard`,
`S08-rework` and the new executable capability check `S08-render-export-gate`
(`python3 -I scripts/check-s08-render-export-gate.py --self-test` → 2 clauses and 21 tests
mapped and bound; 9 golden artefacts and 4 XMI fixtures verified, exit 0).

P2 output provenance (measured at `docs/evidence/rework/S08/2026-12-16-output-provenance.json`):
all 34 S08 outputs carry a recorded gate and owner `georgiedekker`, no page renders
`Gate unrecorded` or a placeholder/TODO marker and none is thin; the remaining gap is shared —
34/34 entries carry `provenance.commit=null` and 34/34 pages render
`data-provenance-commit="unrecorded"`, delivered by #2918 / #2857 (not edited in this unit).
