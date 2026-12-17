# PLATFORM — status reconciled to the measured acceptance (2026-12-16)

Unit #2861, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files and 2,168 rendered pages verified against the manifest).
- The live row was `closed` at version 21, with `meta.viability = "rework"` and
  `meta.close_reason = "PLATFORM closes with its published closure review (2026-12-08)"` —
  while the manifest's declared gate reads "The standing platform row carries an approved
  charter and a baseline; it does not close."
- P1: the manifest's governance checks are green on the fresh snapshot, and this unit adds
  the executable capability check `PLATFORM-standing-gate`
  (`python3 -I scripts/check-platform-standing-gate.py --self-test`): it executes four
  offline CI platform contract checks (all exit 0), binds the approved charter asset
  `PLATFORM-CHARTER` and three approved frozen project baselines, binds seven sha256-pinned
  non-ignored charter/baseline/reopen tests, and checks the registered gate text against the
  published PLATFORM closure review and DoD pages.
- P2 does not pass: all 67 published PLATFORM outputs carry a recorded gate and owner
  `georgiedekker`, no page renders `Gate unrecorded`, a thin placeholder or a TODO body, but
  every `provenance.commit` is `null` — see `p2-provenance-gap.json`, pending the shared
  output-provenance mechanism (#2918 / batch branch).

## Governed action

`projects.reopen` via `scripts/programme-record.py` over the real transport
(`CONVEYOR_SSH_KEY`, `CONVEYOR_HOST`), with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension "Standing delegation extension — the U5 programme rework (2026-11-21)"), cost and
scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`
(`--check --action projects.get` exited 0 as well). The row now reads:

- `status`: `active` (version 22, previously `closed` at version 21)
- `meta.reopen_reason`: the measured P2 provenance gap (all 67 outputs carry
  `provenance.commit=null` pending the shared output-provenance mechanism #2918 / batch
  branch) and the standing gate's "it does not close"; P1 passes with the
  `PLATFORM-standing-gate` capability check
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2861); no scope or delivery change`
- `meta.reopen_scope`: the standing `PLATFORM-standing-gate` check and measured snapshot facts
  stand; output commit provenance (P2) remains open
- `meta.reopened_at`: `2026-12-16T17:54:24.635152+00:00`

The read-back is stored at `docs/evidence/rework/PLATFORM/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

- P2 (OPEN) — all 67 published PLATFORM outputs carry a recorded gate (67/67) and owner
  `georgiedekker`, and no page renders `Gate unrecorded`, a thin placeholder or a TODO body,
  but `provenance.commit` is `null` on 67/67; the strict output-provenance requirement is
  owned by the shared lane #2918 (`issue/2918-output-provenance`, PR #2923). Recorded in
  `p2-provenance-gap.json`; not closed by this lane.
- P1 (DELIVERED locally) — the manifest carries the executable capability check
  `PLATFORM-standing-gate`; `python3 -I scripts/check-platform-standing-gate.py --self-test`
  exits 0 and `python3 scripts/verify-project.py --project PLATFORM --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` is green (11 checks, 0 failures) against the fresh
  snapshot.
