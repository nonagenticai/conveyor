# T3 — live status reconciled to the measured acceptance (2026-12-16)

Unit #2903, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot generated through the deployed pod binary after the governed review
  repair: snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T17:09:45Z, 2,169 outputs and pages.
- `python3 scripts/verify-project.py --project T3 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → green: 19 checks, 0 failures (P1 passes, including the new executable capability check
  `T3-pm-gate` and the repaired Phase-G review `01a27ffd-62ff-7ca5-a625-b72267900f56`).
- P2 does not pass: all 42 T3 outputs carry a recorded gate and owner `georgiedekker`, no page
  renders `Gate unrecorded` or placeholders and none is thin, but every `provenance.commit` is
  `null` pending the shared output-provenance mechanism (#2918 / batch branch) —
  `docs/evidence/rework/T3/output-provenance.json`.
- The live row was already `active` at version 15 (it was not closed); the remaining gaps are
  recorded on its `meta` through `projects.update`.

## Governed action

`projects.update` through `scripts/programme-record.py`, merging `meta` with the remaining
gaps, decision reference, cost, scope and held-open timestamp; `--if-match 15`, read back with
`projects.get`.

## Result — held open, gaps recorded (read-back verified)

`projects.update` exited 0 (`projects-update.json`) and the read-back shows the row at
`status`: `active`, version 16 (from 15), with:

- `meta.reopen_reason`: measured acceptance repair #2903 — P1 executable acceptance is green
  (19 checks, 0 failures); P2 output commit provenance is null on all 42 T3 outputs pending
  the shared output-provenance mechanism (#2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b` (the published standing
  delegation extension)
- `meta.reopen_cost`: one acceptance repair unit (#2903); no scope or delivery change
- `meta.reopen_scope`: T3 executable capability check `T3-pm-gate` and the Phase-G review
  delegation re-issue; output commit provenance remains open pending #2918
- `meta.held_open_at`: `2026-12-16T17:56:37.885390+00:00`

The final `projects.get` read-back is stored at
`docs/evidence/rework/T3/2026-12-16-projects-get.json` and summarised in
`docs/evidence/rework/T3/project-status-readback.json`.

## Remaining gaps

- P2 output commit provenance: `provenance.commit` is `null` on all 42 T3 outputs in the
  published snapshot index because the deployed publish path does not pass `CONVEYOR_GIT_SHA`;
  the shared mechanism (#2918 / batch branch) fills it from the snapshot manifest `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64` in the build-pack step, and
  `check-outputs.cjs` is the shared file that must require gate and commit provenance. Both
  are outside this unit's scope and were not edited here.
