# S06b — status reconciled to the measured acceptance (2026-12-16)

Unit #2869, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`;
  snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project S06b --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 20 checks, 3 failures on `S06b-review`, `gate` and `closed-on-red`. The new executable
  capability check `S06b-mcp-gate` passes (3 clauses and 5 tests mapped and bound, exit 0).
  P2 does not pass: all 34 S06b outputs carry a recorded gate and owner `georgiedekker`, no
  page renders `Gate unrecorded` or placeholders and none is thin, but every
  `provenance.commit` is `null` (`data-provenance-commit="unrecorded"`), pending the shared
  output-provenance mechanism (#2918 / batch branch).
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 13 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 14, previously `closed` at version 13)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a2420e-1b06-7a95-b498-07b8c3f9cc87`
  cites unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair was
  refused 409; all 34 S06b outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2869); no scope or delivery change`
- `meta.reopen_scope`: the standing `S06b-mcp-gate` capability check and closure output content;
  the Phase-G review delegation reference and output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T16:43:45.651057+00:00`

The read-back is stored at `docs/evidence/rework/S06b/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S06b.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red at 20 checks, 3 failures:

- `S06b-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `S06b-project`, `S06b-baseline`, `S06b-charter`, `S06b-closure-outputs`,
`S06b-contract`, `S06b-closure-gate`, `S06b-waivers`, `S06b-pi-cadence`, `S06b-pi-plan`,
`S06b-pi-objectives`, `S06b-wsjf`, `S06b-demo-credits`, `S06b-lessons`, `S06b-product`,
`S06b-artefact-standard`, `S06b-rework` and the new executable capability check
`S06b-mcp-gate` (`python3 -I scripts/check-s06b-mcp-gate.py --self-test` → 3 clauses and 5
tests mapped and bound, exit 0). Output provenance (P2) content is sound — all 34 S06b outputs
carry a recorded gate and owner `georgiedekker`, no page renders `Gate unrecorded` or
placeholders and none is thin — but the recorded commit is `null` on all 34 entries until the
shared output-provenance mechanism (#2918 / batch branch) fills it from the snapshot manifest;
`node docs/design/scripts/check-outputs.cjs` currently reports 2,167 page(s) and the index
agree.
