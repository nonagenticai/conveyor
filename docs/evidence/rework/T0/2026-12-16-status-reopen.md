# T0 — status reconciled to the measured acceptance (2026-12-16)

Unit #2888, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z,
  19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project T0 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  (with the live transport env for the charter read) → red: 17 checks, 3 failures on
  `T0-review`, `gate` and `closed-on-red`. The new executable capability check `T0-ad-gate`
  passes: 2 clauses and 9 tests mapped and bound, the snapshot carries the approved Phase
  A–D artefact set and the distinct-approver closure gate, exit 0.
- `T0-review` fails: the live delivery contract `01a23d06-3046-70df-8be3-371709edc644`'s
  Phase-G review `01a2420e-5b15-799e-89c3-8112e16c127d` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 ("this delivery contract already records its
  one level") — see `2026-12-16-review-delegation.md`.
- P2 fails: 35/35 published T0 outputs carry a recorded gate and owner `georgiedekker`, but
  `provenance.commit` is `null` and 35/35 pages render
  `data-provenance-commit="unrecorded"`; 0 placeholder or thin bodies remain, while 12
  outputs carry retrospective titles from the #526 rework. The shared provenance fix is
  #2918 / issue/2857-audit-acceptance-batch commit `d2427cfadf`, outside this unit's file
  scope. Evidence: `2026-12-16-output-provenance.json`.
- The live row was `closed` at version 16 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` through `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 17, previously `closed` at version 16)
- `meta.reopen_reason`: the measured P1/P2 gaps (the live delivery contract's Phase-G review
  `01a2420e-5b15-799e-89c3-8112e16c127d` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the governed repair was refused 409; 35/35
  outputs carry `provenance.commit=null` and pages render unrecorded, pending the shared
  output-provenance mechanism #2918; 12 outputs carry retrospective titles from #526)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2888); no scope or delivery change`
- `meta.reopen_scope`: the standing `T0-ad-gate` capability check and closure output content;
  the Phase-G review delegation reference, output commit provenance and retrospective output
  authoring remain open
- `meta.reopened_at`: `2026-12-16T17:35:47.0461+00:00`

The read-back is stored at `docs/evidence/rework/T0/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T0.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red
at 17 checks, 3 failures:

- `T0-review` (P0) — the live delivery contract's Phase-G review
  `01a2420e-5b15-799e-89c3-8112e16c127d` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates `T0-review`.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active`.

Passing: `T0-project`, `T0-baseline`, `T0-charter`, `T0-closure-outputs`, `T0-contract`,
`T0-closure-gate`, `T0-waivers`, `T0-pi-cadence`, `T0-wsjf`, `T0-demo-credits`, `T0-product`,
`T0-artefact-standard`, `T0-rework` and the new executable capability check `T0-ad-gate`
(`python3 -I scripts/check-t0-ad-gate.py --self-test` → 2 clauses and 9 tests mapped and
bound, snapshot approved Phase A–D set and distinct-approver closure gate, exit 0).

P2 output provenance fails on the measured pack: 35/35 T0 outputs carry a recorded gate and
owner `georgiedekker`, 0 placeholder or thin bodies remain, but `provenance.commit` is `null`
and 35/35 pages render `data-provenance-commit="unrecorded"`; the shared fix is #2918 /
issue/2857-audit-acceptance-batch commit `d2427cfadf`. `node docs/design/scripts/check-outputs.cjs`
reports 2,167 page(s) and the index agree.
