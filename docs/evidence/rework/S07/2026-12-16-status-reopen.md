# S07 — status reconciled to the measured acceptance (2026-12-16)

Unit #2872 (slice S07), P3. The issue's rule: the live row is `closed` only when P1 (the
executable acceptance manifest green on fresh evidence) and P2 (every published output's gate
and commit provenance) pass; otherwise the row is reopened or held open with the remaining
gaps recorded.

## Measured state before the action

- Fresh live snapshot installed from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`,
  manifest `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated
  2026-12-16T14:38:59Z, 2,167 rendered outputs).
- `python3 scripts/verify-project.py --project S07 --snapshot docs/design/data` → red, 20
  checks, 3 failures: `S07-review` (the live contract's Phase-G review cites unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`), `gate` (aggregates it) and `closed-on-red`.
  The new executable capability check `S07-requirements-gate` passes (8 clauses and 21 named
  tests/actions/checks are mapped and bound, exit 0).
- P2 output provenance: 34 S07 outputs, 34 carry `provenance.gate` and owner `georgiedekker`,
  no placeholder or thin body, but 34/34 carry `provenance.commit: null` and their pages render
  `data-provenance-commit="unrecorded"`. The shared pack/provenance mechanism (#2918,
  `scripts/normalize-outputs-provenance.py` / build-design-pack normalisation / `check-outputs
  --require-provenance`) is not on this slice branch; see
  `docs/evidence/rework/S07/2026-12-16-output-provenance.json`.
- Live row before the action: `status: closed`, version 13, `meta.viability: "rework"`.

## Governed action

`projects.reopen` via `scripts/programme-record.py`, recording the measured gaps, the published
replacement standing-delegation decision `01a2757d-b30b-7256-990c-b6bed029befa`, the cost and
the scope on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 14, previously `closed` at version 13)
- `meta.reopen_reason`: the measured P1 failure (`S07-review` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed review repair is blocked by the
  one-review-per-contract rule) and the measured P2 failure (`provenance.commit` unrecorded on
  all 34 S07 outputs; shared provenance mechanism #2918 pending)
- `meta.reopen_decision_ref`: `01a2757d-b30b-7256-990c-b6bed029befa`
- `meta.reopen_cost`: `one acceptance repair unit (#2872); no scope or delivery change`
- `meta.reopen_scope`: the standing `S07-requirements-gate` check; output provenance commit
  recording (#2918) and the Phase-G review delegation reference repair remain open
- `meta.reopened_at`: `2026-12-16T16:52:10.982883+00:00`

The read-back is stored at `docs/evidence/rework/S07/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S07.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated 2026-12-16T14:38:59Z) is red at 20
checks, 3 failures:

- `S07-review` (P0) — the live delivery contract's Phase-G review
  `01a2420e-28e5-758a-a524-d5f23ad0891f` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the published replacement is
  `01a2757d-b30b-7256-990c-b6bed029befa`. `architecture.reviews_record` refuses a second review
  on the same contract (one review per contract; no update action), so the repair route is a
  re-issued delivery contract under the published delegation, outside this unit's manifest
  change.
- `gate` (P0) — aggregates the red `S07-review`.
- `closed-on-red` (P0) — the snapshot predates the `projects.reopen`; the live read-back above
  records the row as `active`.

Passing: all other checks plus the new executable capability check `S07-requirements-gate`
(`python3 -I scripts/check-s07-requirements-gate.py --self-test` → 8 clauses and 21 named
tests/actions/checks mapped and bound, exit 0). P2 measurements on the snapshot:
`docs/evidence/rework/S07/2026-12-16-output-provenance.json` — 34 outputs, 34 with recorded
gate and owner `georgiedekker`, 0 placeholder, 0 thin body, 34 with `provenance.commit: null`
(shared gap #2918).
