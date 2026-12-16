# S16 — status reconciled to the measured acceptance (2026-12-16)

Unit #2881, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`;
  snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project S16 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 20 checks, 3 failures on `S16-review`, `gate` and `closed-on-red`. The new executable
  capability check `S16-ledger-gate` passes (3 clauses and 16 tests mapped and bound, exit 0).
  P2 does not pass: all 34 S16 outputs carry a recorded gate and owner `georgiedekker`, no
  page renders `Gate unrecorded` or placeholders and none is thin, but every
  `provenance.commit` is `null` (`data-provenance-commit="unrecorded"`), pending the shared
  output-provenance mechanism (#2918 / batch branch); 14 of the 34 outputs are retrospective
  bulk authoring.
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
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a2420e-483b-759b-98d1-4f239422b004`
  cites unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair was
  refused 409; all 34 S16 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism; 14 outputs are retrospective bulk authoring)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2881); no scope or delivery change`
- `meta.reopen_scope`: the standing `S16-ledger-gate` capability check and closure output
  content stand; the Phase-G review delegation reference, retrospective output authoring and
  output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:36:12.54743+00:00`

The read-back is stored at `docs/evidence/rework/S16/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S16.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red at 20 checks, 3 failures:

- `S16-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `S16-project`, `S16-baseline`, `S16-charter`, `S16-closure-outputs`, `S16-contract`,
`S16-closure-gate`, `S16-waivers`, `S16-pi-cadence`, `S16-pi-plan`, `S16-pi-objectives`,
`S16-wsjf`, `S16-demo-credits`, `S16-lessons`, `S16-product`, `S16-artefact-standard`,
`S16-rework` and the new executable capability check `S16-ledger-gate` (`python3 -I
scripts/check-s16-ledger-gate.py --self-test` → 3 clauses and 16 tests mapped and bound,
exit 0). Output provenance (P2) content is sound — all 34 S16 outputs carry a recorded gate
and owner `georgiedekker`, no page renders `Gate unrecorded` or placeholders and none is thin
— but the recorded commit is `null` on all 34 entries until the shared output-provenance
mechanism (#2918 / batch branch) fills it from the snapshot manifest; 14 of the 34 published
outputs are retrospective bulk authoring (`(retrospective, …)`), recorded as a remaining gap.
`node docs/design/scripts/check-outputs.cjs` currently reports 2,167 page(s) and the index
agree.
