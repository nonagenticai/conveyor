# T12 — status reconciled to the measured acceptance (2026-12-16)

Unit #2892, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state

- Fresh live snapshot through the deployed pod binary against the live database
  (`git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T17:09:45Z, 34 T12 outputs and 2,169 page(s) in the index).
- P1: `python3 scripts/verify-project.py --project T12 --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → **green**: 17 checks, 0 failures (`docs/evidence/rework/T12.json`).
  The new executable capability check `T12-loop-gate` (`python3 -I scripts/check-t12-loop-gate.py
  --self-test` → 3 clauses, 12 tests mapped and bound, 4 open acceptance items recorded, exit 0)
  passes, and the re-issued live delivery contract's Phase-G review cites the published
  delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (see `review-repair.md`).
- P2: `node docs/design/scripts/check-outputs.cjs` → `2169 page(s) and the index agree`
  (exit 0; self-test 12/12, exit 0). All 34 T12 outputs carry a recorded gate, commit
  (`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`) and owner `georgiedekker`; no page renders
  `Gate unrecorded`, carries a placeholder marker, or is a thin TODO body
  (`docs/evidence/rework/T12/output-provenance.json`).
- P1 and P2 both pass, so the measured state is `closed`.

## Read-back

`python3 scripts/programme-record.py --check --action projects.get --input
'{"id":"01a1d039-0d36-7de8-891c-4d3dcf110cf5"}' --quiet` exited 0 and returned the row:

- `status`: `closed`, `version`: 17, `key`: `T12`
- `meta.viability`: `rework`, `meta.tranche`: 13, `meta.closure_outputs`: `["closure-review"]`
- the row's `meta.close_reason` remains the historical retrospective-rework record; the
  measured acceptance now stands green and `docs/evidence/rework/T12.json` records the
  executable capability evidence.

Raw read-back: `docs/evidence/rework/T12/2026-12-16-projects-get.json`.

## Decision — no status write needed

`status: closed` matches the measured state (P1 green, P2 pass), so no `projects.reopen` or
`projects.close` write was issued. The live row was not mutated by this unit; only the
governed Phase-G review repair writes were made (contract reissue chain, `review-repair.md`).

## Remaining shared-code note

The fresh live snapshot natively records `provenance.commit` on all outputs. The shared
mechanism #2918 / `d2427cfadf` (which adds the build-pack commit backfill and the
`check-outputs.cjs` refusal of an output without a recorded gate or commit) is delivered by
other units; the shared files are not edited on this slice branch.
