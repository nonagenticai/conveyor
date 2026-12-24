# T5 — status reconciled to the measured acceptance (2026-12-16)

Unit #2905, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot from the deployed pod binary at `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64` (`generated_at` 2026-12-16T17:09:45Z):
  `python3 scripts/verify-project.py --project T5 --snapshot <fresh> --evidence-dir docs/evidence/rework`
  → green: 19 checks, 0 failures. The new executable capability check `T5-kata-gate` passes
  (`python3 -I scripts/check-t5-kata-gate.py --self-test` → 4 clauses and 7 tests mapped and
  bound, exit 0); `T5-review` passes on the re-issued contract
  `01a27ff9-7e29-77f9-9e30-f96788009d72` and review
  `01a27ffa-86d4-7336-97a9-884797e03afc` citing published delegation
  `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- P2 output provenance on the installed live bundle (`refs/heads/design-pack-data`,
  `e399b0e908221b11c44ce4db6040e431d34720c8`): all 36 T5 outputs carry a recorded gate and
  owner `georgiedekker`, no page renders `Gate unrecorded`, none is a placeholder or thin
  body — but `provenance.commit` is `null` on all 36 entries, pending the shared
  output-provenance mechanism (#2918 / batch branch). P2 therefore does not pass.
- The live row was `closed` at version 15 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: the measured P2 gap (all 36 T5 outputs carry `provenance.commit=null`
  pending the shared output-provenance mechanism #2918 / batch branch; P1 is repaired with
  `T5-kata-gate` passing and the Phase-G review delegation re-issued under the published
  delegation)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2905); no scope or delivery change`
- `meta.reopen_scope`: the standing `T5-kata-gate` capability check, the reviewed closure
  outputs and the re-issued Phase-G review stand; the recorded output commit provenance remains
  open
- `meta.reopened_at`: `2026-12-16T17:57:01.798889+00:00`

The read-back is stored at `docs/evidence/rework/T5/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

`docs/evidence/rework/T5.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z) is green:
19 checks, 0 failures. The executable capability check `T5-kata-gate` passes
(`python3 -I scripts/check-t5-kata-gate.py --self-test` → 4 clauses and 7 tests mapped and
bound, exit 0).

P2 output provenance remains open on the checked-in design pack: all 36 T5 outputs carry a
recorded gate and owner `georgiedekker`, no page renders `Gate unrecorded`, no placeholder
marker and no thin body — but `provenance.commit` is `null` on all 36 entries until the shared
output-provenance mechanism (#2918 / batch branch) fills it from the snapshot manifest.
