# T8 — status reconciled to the measured acceptance (2026-12-16)

Unit #2908, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit and
owner with substantive page content) pass; otherwise the row is reopened or held open with the
remaining gaps recorded.

## Measured state

- Fresh live snapshot through the deployed probe binary on the control-plane host
  (`--git-sha 5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  `2026-12-16T17:09:45Z`): 2,169 published outputs, T8 has 35 outputs.
- `python3 scripts/verify-project.py --project T8 --snapshot docs/design/data --evidence-dir
  docs/evidence/rework` → exit 0, **green** (17 checks, 0 failures; receipt
  `docs/evidence/rework/T8.json`). Passing includes the declared-gate capability check
  `T8-memory-gate` (`python3 -I scripts/check-t8-memory-gate.py --self-test` → 3 clauses and
  9 tests mapped and bound, exit 0) and `T8-review` after the governed Phase-G review repair
  (`docs/evidence/rework/T8/2026-12-16-review-delegation.md`).
- P2 output provenance (`docs/evidence/rework/T8/output-provenance.json`): all 35 T8 outputs
  carry a recorded gate, commit (`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`) and owner
  `georgiedekker`; 0 placeholder markers, 0 `Gate unrecorded` pages, 0 thin bodies (minimum
  1,419 characters; 2 rendered-SVG pages exempt by construction)
  `node docs/design/scripts/check-outputs.cjs` reports 2,169 page(s) and the index agree,
  and `--self-test` exits 0. The fresh snapshot records `provenance.commit` natively (the
  shared normalizer filled 0 entries).

## Decision — no status write needed

P1 and P2 both pass, so `closed` is the measured state. The live row stays `closed`
(version 16); `projects.get` was read back with `--quiet` into
`docs/evidence/rework/T8/2026-12-16-projects-get.json` (status `closed`, key `T8`). No
`projects.reopen` or `projects.close` write was made because neither the rule nor the record
requires one.
