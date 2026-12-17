# S11 — status reconciled to the measured acceptance (2026-12-16)

Unit #2876, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle (`refs/heads/design-pack-data`, `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, 19 data files + 2,168 rendered pages).
- `python3 scripts/verify-project.py --project S11` → red: 20 checks, 3 failures on
  `S11-review`, `gate` and `closed-on-red`. The new executable capability check
  `S11-procedure-gate` (`python3 -I scripts/check-s11-procedure-gate.py --self-test`)
  passes; the Phase-G review `01a2420e-3ace-7c8f-98a4-887c69651672` on the live delivery
  contract cites the unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (its
  published replacement is decision document `01a2757d-d272-74c5-ba5e-0c063c799f5b`, and
  there is no review-update action; `architecture.reviews_record` is one review per
  contract).
- P2 output provenance: all 34 S11 outputs carry a recorded gate and owner, 12 carry
  `(retrospective, ...)` titles, no page renders `Gate unrecorded`, a placeholder or a thin
  body; every page and index entry has `provenance.commit = null` / `commit="unrecorded"`
  (34 outputs), which is the shared pack provenance gap (#2918), not S11-local.
- The live row was `closed` at version 15 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: the measured P1/P2 state — the fresh receipt is red on `S11-review`
  (review `01a2420e-3ace-7c8f-98a4-887c69651672` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`) and all 34 outputs carry unrecorded commit
  provenance (shared pack mechanism #2918); the new `S11-procedure-gate` capability check
  passes
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2876); no scope or delivery change`
- `meta.reopen_scope`: `S11 acceptance only: S11-procedure-gate capability check and
  provenance measured; the Phase-G review delegation reference and shared output commit
  provenance remain open`
- `meta.reopened_at`: `2026-12-16T16:49:52.08499+00:00`

The read-back is stored at `docs/evidence/rework/S11/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

- `S11-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (the published replacement is decision
  document `01a2757d-d272-74c5-ba5e-0c063c799f5b`); `architecture.reviews_record` is one
  review per contract and there is no review-update action, so the governed repair route is
  a review-amendment or contract-supersession action outside this unit's scope.
- `gate` (P0) — aggregates `S11-review`.
- `closed-on-red` (P0) — the pre-reopen snapshot recorded the row closed on the red
  manifest; the live row is now `active`.
- Shared output commit provenance — see `2026-12-16-provenance.md` (#2918).
