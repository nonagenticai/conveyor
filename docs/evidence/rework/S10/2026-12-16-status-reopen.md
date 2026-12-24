# S10 — status reconciled to the measured acceptance (2026-12-16)

Unit #2875, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot through the published data pack (`docs/design/data`, manifest
  `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  `2026-12-16T14:38:59.448137+00:00`, 19 data files + 2,168 rendered pages), installed from
  `refs/heads/design-pack-data` at `e399b0e908221b11c44ce4db6040e431d34720c8`.
- `python3 scripts/verify-project.py --project S10 --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → red: 20 checks, 3 failures on `S10-review`
  (the live delivery contract `01a23cfd-c927-7269-9aea-afb1873dacb1`'s review
  `01a2420e-366b-727e-9873-563a52e4278f` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`), `gate` and `closed-on-red`. The new executable
  capability check `S10-copilot-gate` passes (`python3 -I scripts/check-s10-copilot-gate.py
  --self-test` → 4 clauses and 11 tests mapped and bound, exit 0).
- The governed repair of the review through `architecture.reviews_record` was refused 409
  ("this delivery contract already records its one level") — see
  `2026-12-16-review-delegation.md`.
- P2 output provenance is partial (see `2026-12-16-output-provenance.md`): all 34 S10
  outputs carry gate and owner and no page renders `Gate unrecorded`, placeholder or thin
  body; 34 of 34 carry `provenance.commit = null` / `unrecorded` from the shared pack
  render (fix unit #2918 not yet deployed/republished).
- The live row was `closed` at version 13 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `scripts/programme-record.py` read the row back with
`projects.get`. The row now reads:

- `status`: `active` (version 14, previously `closed` at version 13)
- `meta.reopen_reason`: P1 capability acceptance and P2 output provenance are not proved:
  the fresh-evidence receipt is red on `S10-review` (the live review cites unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 one review per contract), and S10's 34
  published outputs carry `provenance.commit` unrecorded from the shared pack render (unit
  #2918 not yet deployed/republished); `S10-copilot-gate` passes.
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2875); no scope or delivery change`
- `meta.reopen_scope`: S10 acceptance only — the `S10-copilot-gate` capability check
  passes; output provenance commit recording (shared pack #2918) and the Phase-G review
  delegation reference remain open; no scope or delivery change.
- `meta.reopened_at`: `2026-12-16T16:48:10.019649+00:00`

The read-back is stored at `docs/evidence/rework/S10/2026-12-16-projects-get.json` and a
fresh `programme-record.py --check --action projects.get` confirmed `active` version 14.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S10.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
`2026-12-16T14:38:59.448137+00:00`) is red at 20 checks, 3 failures:

- `S10-review` (P0) — the live delivery contract's Phase-G review
  `01a2420e-366b-727e-9873-563a52e4278f` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates `S10-review`.
- `closed-on-red` (P0) — the receipt snapshot predates the reopen; the live row is now
  `active` version 14 as the read-back shows.

Passing: `S10-project`, `S10-baseline`, `S10-charter` (live pm.get: charter asset
`01a22866-d261-7ee0-aa76-6259e9bd9ff5`, charter gate approved), `S10-closure-outputs`,
`S10-contract`, `S10-closure-gate`, `S10-waivers`, `S10-pi-cadence`, `S10-pi-plan`,
`S10-pi-objectives`, `S10-wsjf`, `S10-demo-credits`, `S10-lessons`, `S10-product`,
`S10-artefact-standard`, `S10-rework`, and the new executable capability check
`S10-copilot-gate` (`python3 -I scripts/check-s10-copilot-gate.py --self-test` → 4 clauses
and 11 tests mapped and bound, exit 0). P2 output provenance is partial: gate and owner are
recorded on all 34 outputs and no page renders `Gate unrecorded`, placeholder or thin body,
but 34 of 34 carry `provenance.commit = null` / `unrecorded` from the shared pack render
(unit #2918); 12 outputs still name retrospective authoring.
