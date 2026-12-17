# CODING-DRILL — live status reconciled to the measured acceptance (2026-12-16)

Unit #2855, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's recorded gate
and commit) both pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59.448137+00:00, 19 data files + 2,168 rendered pages verified against
  `manifest.json`).
- `python3 scripts/verify-project.py --project CODING-DRILL --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → green: 2 checks, 0 failures (`CODING-DRILL-capability-gate` exit 0 and the aggregate
  `gate`). P1 passes.
- P2 is OPEN: the 1 published CODING-DRILL output (`epic` `01a2759c-6fff-7356-974d-81057d2f107c`)
  records `provenance.gate` `01a2759c-956a-796b-9a4c-40dad1c9ef58` but `provenance.commit`
  `null`; owned by the shared output-provenance mechanism (#2918 / batch branch). Recorded in
  `p2-provenance-gap.json`.
- The live row (`projects.get`, version 4) was already `active`, not `closed`, with `meta`
  `{output_class: "none", tranche: 14}` and no recorded acceptance gaps.

## Governed action

`projects.update` through `scripts/programme-record.py`, on the row at version 4, merging the
measured acceptance state and the remaining P2 gap into `meta` while leaving `status` `active`
(held open — `projects.update` does not edit status).

## Result — held open with gaps recorded (read-back verified)

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads (version 5, previously version 4):

- `status`: `active` (held open; not closed while P2 is OPEN)
- `meta.acceptance_issue`: `2855`
- `meta.acceptance_status`: `held-open`
- `meta.acceptance_p1`: `green: CODING-DRILL-capability-gate exit 0 (2 checks, 0 failures)`
- `meta.acceptance_p2`: `OPEN: 1/1 outputs missing provenance.commit, owner #2918`
- `meta.acceptance_gaps`: `["P2: output commit provenance unrecorded on 1/1 CODING-DRILL outputs, owner #2918"]`
- `meta.acceptance_verified_at`: `2026-12-16`
- existing `meta.output_class` `none` and `meta.tranche` `14` preserved (merge, not replace)

The read-back is stored at `docs/evidence/rework/CODING-DRILL/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the held-open row

- P2 (OPEN): output commit provenance is unrecorded on 1/1 CODING-DRILL outputs; owned by
  #2918. P1 passes (`CODING-DRILL-capability-gate` exit 0).
