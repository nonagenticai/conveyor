# S14 — status reconciled to the measured acceptance (2026-12-16)

Unit #2879, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project S14 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 18 checks, 3 failures on `S14-review`, `gate` and `closed-on-red`. The new executable
  capability check `S14-cutover-gate` passes (3 clauses and 5 checks mapped and bound, exit 0).
  P2 does not pass: all 35 S14 outputs carry a recorded gate and owner `georgiedekker`, no
  page renders `Gate unrecorded`, a placeholder or is thin (the two short pages are rendered SVG
  figures), but every `provenance.commit` is `null` (`data-provenance-commit="unrecorded"`),
  pending the shared output-provenance mechanism (#2918 / batch branch).
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 17 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 18, previously `closed` at version 17)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a23fc5-7237-7d59-a7d8-1d449b81b799`
  cites unpublished delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair was
  refused 409; all 35 S14 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2879); no scope or delivery change`
- `meta.reopen_scope`: the standing `S14-cutover-gate` capability check, the reconciled
  declared gate and the closure output content; the Phase-G review delegation reference and
  output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:51:59.760066+00:00`

The read-back is stored at `docs/evidence/rework/S14/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S14.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
files + 2,168 rendered pages verified against the manifest) is red at 18 checks, 3 failures:

- `S14-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` (the snapshot was captured at
  14:38Z, before the live reopen); the live row is now `active` (above).

Passing: `S14-project`, `S14-baseline`, `S14-charter`, `S14-contract`, `S14-waivers`,
`S14-pi-cadence`, `S14-pi-plan`, `S14-pi-objectives`, `S14-lessons`, `S14-wsjf`,
`S14-demo-credits`, `S14-product`, `S14-artefact-standard`, `S14-rework` and the new executable
capability check `S14-cutover-gate` (`python3 -I scripts/check-s14-cutover-gate.py --self-test`
→ 3 clauses and 5 checks mapped and bound, exit 0). Output provenance (P2) content is sound —
all 35 S14 outputs carry a recorded gate and owner `georgiedekker`, no page renders
`Gate unrecorded` or placeholders and none is a thin prose body — but the recorded commit is
`null` on all 35 entries (`data-provenance-commit="unrecorded"`) until the shared
output-provenance mechanism (#2918 / batch branch) fills it from the snapshot manifest;
`node docs/design/scripts/check-outputs.cjs` reports 2,167 page(s) and the index agree.
