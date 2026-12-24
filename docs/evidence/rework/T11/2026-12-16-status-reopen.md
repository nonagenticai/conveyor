# T11 — status reconciled to the measured acceptance (2026-12-16)

Unit #2891, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project T11 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red (exit 1): 20 checks, 3 failures on `T11-review`, `gate` and `closed-on-red`. The new
  executable capability check `T11-metrics-gate` passes (5 clauses and 15 tests mapped and
  bound, exit 0).
- P2 does not pass: all 34 T11 outputs carry a recorded gate and owner `georgiedekker`, no
  page renders `Gate unrecorded` or placeholders and none is thin, but every
  `provenance.commit` is `null` (`data-provenance-commit="unrecorded"`), pending the shared
  output-provenance mechanism (#2918 / batch branch). 14 of the 34 outputs are titled
  retrospective re-authoring.
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 19 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 20, previously `closed` at version 19)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a23ac4-ee92-780e-b789-af636fcb214b`
  cites unpublished delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair was
  refused 409; all 34 T11 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2891); no scope or delivery change`
- `meta.reopen_scope`: the standing `T11-metrics-gate` capability check and closure output
  content; the Phase-G review delegation reference and output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:26:10.747035+00:00`

The read-back is stored at `docs/evidence/rework/T11/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T11.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red (exit 1) at 20 checks, 3 failures:

- `T11-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row is still `closed` while the manifest is red; the
  live row is now `active` (above).

Passing: all 17 named snapshot checks except `T11-review`, plus the new executable capability
check `T11-metrics-gate` (`python3 -I scripts/check-t11-metrics-gate.py --self-test` → 5
clauses and 15 tests mapped and bound, exit 0). Output provenance (P2) content is sound — all
34 T11 outputs carry a recorded gate and owner `georgiedekker`, no page renders
`Gate unrecorded` or placeholders and none is thin — but the recorded commit is `null` on all
34 entries until the shared output-provenance mechanism (#2918 / batch branch) fills it from
the snapshot manifest; `node docs/design/scripts/check-outputs.cjs` reports 2,167 page(s) and
the index agree (exit 0).
