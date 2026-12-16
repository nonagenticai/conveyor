# T14 — status reconciled to the measured acceptance (2026-12-16)

Unit #2894, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`;
  snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project T14 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 18 checks, 3 failures on `T14-review`, `gate` and `closed-on-red`. The new executable
  capability check `T14-toolkit-gate` passes (4 clauses and 12 tests mapped and bound, exit 0).
  P2 does not pass: all 36 T14 outputs carry a recorded gate and owner `georgiedekker`, no page
  renders `Gate unrecorded` or placeholders and none is thin, but every `provenance.commit` is
  `null` (`data-provenance-commit="unrecorded"`), pending the shared output-provenance
  mechanism (#2918 / batch branch).
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 20 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 21, previously `closed` at version 20)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a23ac5-9f01-7e8b-9f00-6f16c92200e0`
  cites unpublished delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair was
  refused 409; all 36 T14 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2894); no scope or delivery change`
- `meta.reopen_scope`: the standing `T14-toolkit-gate` capability check and output content
  provenance; the Phase-G review delegation reference and output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:40:01.874489+00:00`

The read-back is stored at `docs/evidence/rework/T14/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T14.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red at 18 checks, 3 failures:

- `T14-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `T14-project`, `T14-baseline`, `T14-charter`, `T14-contract`, `T14-waivers`,
`T14-pi-cadence`, `T14-pi-plan`, `T14-pi-objectives`, `T14-wsjf`, `T14-demo-credits`,
`T14-lessons`, `T14-product`, `T14-artefact-standard`, `T14-rework` and the new executable
capability check `T14-toolkit-gate` (`python3 -I scripts/check-t14-toolkit-gate.py --self-test`
→ 4 clauses and 12 tests mapped and bound, exit 0). Output provenance (P2) content is sound —
all 36 T14 outputs carry a recorded gate and owner `georgiedekker`, no page renders
`Gate unrecorded` or placeholders and none is thin — but the recorded commit is `null` on all
36 entries until the shared output-provenance mechanism (#2918 / batch branch) fills it from
the snapshot manifest; `node docs/design/scripts/check-outputs.cjs` currently reports 2,167
page(s) and the index agree.

## Update 2026-12-16 — Phase-G review delegation repaired live (unit #2892 batch E)

The review delegation gap is repaired in the live record: the live delivery contract
`01a23ac5-8ddd-742e-aed9-d821772fc776` was superseded by `01a2800e-19eb-7c4b-8755-0407618353b7`
(live v2, approved by board decision `01a2800e-44a2-7c17-bea0-7b5c4ffbeb9d`), and the unchanged
`consistent` Phase-G review is `01a2800e-8d0c-7232-8cae-404bb3a5db91`, citing the published
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`review-repair.md`,
`post-live-readback.json`). The installed `docs/design/data` snapshot (generated_at
2026-12-16T14:38:59Z) predates the reopen and this repair, so the receipt regenerated on that
snapshot is still red on `T14-review`, `gate` and `closed-on-red` until the next design-pack
publish; the live read-backs prove the contract, review, approval and reopened row. Output
commit provenance (`provenance.commit = null` on all 36 outputs, #2918) remains open.
