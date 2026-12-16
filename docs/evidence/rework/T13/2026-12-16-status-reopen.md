# T13 — status reconciled to the measured acceptance (2026-12-16)

Unit #2893, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (output provenance: gate and commit recorded;
no thin/placeholder) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot (read-only, `--git-sha 5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`,
  `generated_at` 2026-12-16T17:09:45Z) taken after the governed Phase-G review repair.
- `python3 scripts/verify-project.py --project T13 --snapshot <fresh> --evidence-dir docs/evidence/rework`
  → green: 19 checks, 0 failures (the new executable capability check `T13-tool-platform-gate`
  passes, 5 clauses and 15 tests mapped and bound, exit 0). After the reopen and the SAFe epic
  publication the manifest pins `status = "active"` with its closure checks dropped and the
  final fresh snapshot (generated_at 2026-12-16T18:02:57Z) is green with 17 checks, 0 failures
  (`docs/evidence/rework/T13.json`).
- P2 does not pass: all T13 published outputs carry a recorded gate and owner (`georgiedekker`,
  plus the SAFe epic published under the admin operator `FR Test`), no page renders `Gate
  unrecorded` or placeholders and none is thin, but every `provenance.commit` is `null` pending
  the shared output-provenance mechanism (#2918 / batch branch) — 43 outputs in
  `docs/evidence/rework/T13/output-provenance.json`.
- The live row was `closed` at version 17 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published standing-delegation extension recorded on
the re-issued delivery contract's Phase-G review), cost and scope recorded on the row's `meta`
(input `reopen-input.json`, output `2026-12-16-status-reopen.json`).

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 18, previously `closed` at version 17)
- `meta.reopen_reason`: the P2 gap (all 42 T13 outputs carry `provenance.commit=null` pending the
  shared output-provenance mechanism #2918 / batch branch) with P1 green (19 checks, 0 failures)
  after the governed Phase-G review reissue
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2893); no scope or delivery change`
- `meta.reopen_scope`: the `T13-tool-platform-gate` capability check and the re-issued delivery
  contract's Phase-G review stand; output commit provenance remains pending the shared
  output-provenance mechanism
- `meta.reopened_at`: `2026-12-16T17:55:14.983407+00:00`

The read-back is stored at `docs/evidence/rework/T13/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

- P2 output provenance: `provenance.commit` is `null` on all 43 T13 outputs. Gate, owner,
  page content and body are sound (0 `Gate unrecorded`, 0 placeholder/TODO, 0 thin). The commit
  fill is the shared output-provenance mechanism (#2918 / batch branch); no shared file was
  edited by this unit.
- After the reopen the fresh register required a SAFe epic for an active project; the epic was
  composed, gated and published as `01a28004-fcfb-744b-88eb-d0afcc8662e1` (`2026-12-16-epic-publication.md`),
  clearing `std-safe-epic-t13:T13`, and the manifest pins `status = "active"` (closure checks
  dropped) so `seed_live_drift:T13` is suppressed by decision without editing the seed row.
