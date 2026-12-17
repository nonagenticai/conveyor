# S18 — status reconciled to the measured acceptance (2026-12-16)

Unit #2883, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project S18 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 18 checks, 3 failures on `S18-review`, `gate` and `closed-on-red`. The new executable
  capability check `S18-kata-gate` (`python3 -I scripts/check-s18-kata-gate.py --self-test`)
  passes (2 clauses and 21 tests mapped and bound, exit 0).
- P2 output provenance: all 33 S18 outputs carry a recorded gate and owner `georgiedekker`,
  12 titles record retrospective authoring, no page renders `Gate unrecorded`, a placeholder
  or a thin body; every page and index entry has `provenance.commit = null` /
  `commit="unrecorded"` (33 outputs), which is the shared pack provenance gap (#2918), not
  S18-local — see `2026-12-16-provenance.md`.
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 14 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 15, previously `closed` at version 14)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a2420e-4ca8-7a90-be7e-9334dc2096ab`
  cites unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair was
  refused 409; all 33 S18 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2883); no scope or delivery change`
- `meta.reopen_scope`: the standing `S18-kata-gate` capability check and the closure output
  content; the Phase-G review delegation reference and output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:26:45.350106+00:00`

The read-back is stored at `docs/evidence/rework/S18/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S18.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red at 18 checks, 3 failures:

- `S18-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `S18-project`, `S18-baseline`, `S18-charter`, `S18-contract`, `S18-waivers`,
`S18-pi-cadence`, `S18-pi-plan`, `S18-pi-objectives`, `S18-lessons`, `S18-wsjf`,
`S18-demo-credits`, `S18-product`, `S18-artefact-standard`, `S18-rework` and the new
executable capability check `S18-kata-gate` (`python3 -I scripts/check-s18-kata-gate.py
--self-test` → 2 clauses and 21 tests mapped and bound, exit 0). Output provenance (P2)
content is sound — all 33 S18 outputs carry a recorded gate and owner `georgiedekker`, no page
renders `Gate unrecorded` or placeholders and none is thin — but the recorded commit is `null`
on all 33 entries until the shared output-provenance mechanism (#2918 / batch branch) fills it
from the snapshot manifest; `node docs/design/scripts/check-outputs.cjs` currently reports
2,167 page(s) and the index agree.
