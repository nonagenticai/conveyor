# SPEC-V2 — status reconciled to the measured acceptance (2026-12-16)

Unit #2887, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z,
  19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project SPEC-V2 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  (with the live transport env for the charter read) → red: 16 checks, 3 failures on
  `SPEC-V2-review`, `gate` and `closed-on-red`. The new executable capability check
  `SPEC-V2-acceptance-gate` passes: 2 clauses and 12 tests mapped and bound, the snapshot
  carries the closure review, every declared closure output and the distinct-approver
  closure gate, exit 0.
- `SPEC-V2-review` fails: the live delivery contract `01a23d05-95e0-7ddc-8a7d-ee113a8f850e`'s
  Phase-G review `01a2420e-56c3-7ed9-8dda-3d5b44926043` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 ("this delivery contract already records its
  one level") — see `2026-12-16-review-delegation.md`.
- P2 fails: 57/57 published SPEC-V2 outputs carry a recorded gate and owner `georgiedekker`,
  but `provenance.commit` is `null` and 57/57 pages render
  `data-provenance-commit="unrecorded"`; 0 placeholder or thin bodies remain, while 34
  outputs carry retrospective titles from the #526 rework. The shared provenance fix is
  #2918 / commit `d2427cfadf`, outside this unit's file scope. Evidence:
  `2026-12-16-output-provenance.json`.
- The live row was `closed` at version 17 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` through `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-b30b-7256-990c-b6bed029befa`, the published re-authored standing delegation), cost
and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 18, previously `closed` at version 17)
- `meta.reopen_reason`: the measured P1/P2 gaps (the live delivery contract's Phase-G review
  `01a2420e-56c3-7ed9-8dda-3d5b44926043` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the governed repair was refused 409; 57/57
  outputs carry `provenance.commit=null` and pages render unrecorded, pending the shared
  output-provenance mechanism #2918; 34 outputs carry retrospective titles from #526)
- `meta.reopen_decision_ref`: `01a2757d-b30b-7256-990c-b6bed029befa`
- `meta.reopen_cost`: `one acceptance repair unit (#2887); no scope or delivery change`
- `meta.reopen_scope`: the standing `SPEC-V2-acceptance-gate` capability check and closure
  output content; the Phase-G review delegation reference, output commit provenance and
  retrospective output authoring remain open
- `meta.reopened_at`: `2026-12-16T17:55:26.79292+00:00`

The read-back is stored at `docs/evidence/rework/SPEC-V2/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/SPEC-V2.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red
at 16 checks, 3 failures:

- `SPEC-V2-review` (P0) — the live delivery contract's Phase-G review
  `01a2420e-56c3-7ed9-8dda-3d5b44926043` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates `SPEC-V2-review`.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active`.

Passing: `SPEC-V2-project`, `SPEC-V2-baseline`, `SPEC-V2-charter`, `SPEC-V2-closure-outputs`,
`SPEC-V2-contract`, `SPEC-V2-closure-gate`, `SPEC-V2-waivers`, `SPEC-V2-pi-cadence`,
`SPEC-V2-wsjf`, `SPEC-V2-demo-credits`, `SPEC-V2-product`, `SPEC-V2-artefact-standard`,
`SPEC-V2-rework` and the new executable capability check `SPEC-V2-acceptance-gate`
(`python3 -I scripts/check-spec-v2-acceptance-gate.py --self-test` → 2 clauses and 12 tests
mapped and bound, snapshot closure review, every declared closure output and distinct-approver
closure gate, exit 0).

P2 output provenance fails on the measured pack: 57/57 SPEC-V2 outputs carry a recorded gate
and owner `georgiedekker`, 0 placeholder or thin bodies remain, but `provenance.commit` is
`null` and 57/57 pages render `data-provenance-commit="unrecorded"`; the shared fix is #2918 /
commit `d2427cfadf`. 34 outputs carry retrospective titles from #526. `node
docs/design/scripts/check-outputs.cjs` reports 2,167 page(s) and the index agree.

## Post-repair addendum (2026-12-16)

The `SPEC-V2-review` delegation gap recorded above has been repaired live by the governed
contract re-issue chain in `review-repair.md`: the live delivery contract is now
`01a2800e-332c-75a1-8e14-aa98d1f89e8c` with Phase-G review
`01a2800e-a419-704e-9ba9-1425db10df30` citing the published delegation
`01a2757d-b30b-7256-990c-b6bed029befa` (read-backs in `post-live-readback.json` and
`reissue-*.json`). The regenerated `SPEC-V2.json` still shows `SPEC-V2-review`, `gate` and
`closed-on-red` red only because the installed snapshot bundle predates the reopen and these
writes; the next published bundle carries the repaired rows. The P2 output-provenance gap
above remains open and outside this repair.
