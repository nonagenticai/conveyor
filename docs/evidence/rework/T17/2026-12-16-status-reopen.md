# T17 — status reconciled to the measured acceptance (2026-12-16)

Unit #2897, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project T17 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 18 checks, 3 failures on `T17-review`, `gate` and `closed-on-red`. The new executable
  capability check `T17-authoring-gate` passes (`python3 -I
  scripts/check-t17-authoring-gate.py --self-test` → 3 clauses and 18 tests mapped and bound,
  exit 0).
- P2 output provenance: all 35 T17 outputs carry a recorded gate id and the real owner
  `georgiedekker`, no page renders `Gate unrecorded`, no thin or placeholder body, but 0 of
  35 carry a recorded commit (`provenance.commit = null`; rendered
  `data-provenance-commit="unrecorded"`) — the shared pack mechanism delivered by #2918 / the
  batch provenance unit is absent on this branch. Recorded in
  `docs/evidence/rework/T17/output-provenance.json`.
- `T17-review` fails because the live contract `01a23ac7-045d-7014-a414-d8b4ab0fd62a`'s
  Phase-G review `01a23ac7-17a7-7f29-8361-bdebd0fc7379` cites the unpublished delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; `architecture.reviews_record` refused 409 (one
  review per contract) — `docs/evidence/rework/T17/2026-12-16-review-delegation.md`.
- The live row was `closed` at version 20 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py` with
`docs/evidence/rework/T17/projects-reopen-input.json`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 21, previously `closed` at version 20)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a23ac7-17a7-7f29-8361-bdebd0fc7379`
  cites unpublished delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair was
  refused 409; all 35 published T17 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism #2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2897); no scope or delivery change`
- `meta.reopen_scope`: the `T17-authoring-gate` capability check and closure output content;
  the Phase-G review delegation reference and output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:30:12.259125+00:00`

The read-back is stored at `docs/evidence/rework/T17/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T17.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red at
18 checks, 3 failures:

- `T17-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates `T17-review`.
- `closed-on-red` (P0) — the snapshot row is still `closed` while the manifest is red; the
  live row is now `active` (above).

Passing: `T17-project`, `T17-baseline`, `T17-charter`, `T17-contract`, `T17-waivers`,
`T17-pi-cadence`, `T17-pi-plan`, `T17-pi-objectives`, `T17-wsjf`, `T17-demo-credits`,
`T17-lessons`, `T17-product`, `T17-artefact-standard`, `T17-rework` and the new executable
capability check `T17-authoring-gate` (`python3 -I scripts/check-t17-authoring-gate.py
--self-test` → 3 clauses and 18 tests mapped and bound, exit 0).

P2 output provenance content is sound — all 35 T17 outputs carry a recorded gate and owner
`georgiedekker`, no page renders `Gate unrecorded` or placeholders and none is thin — but the
recorded commit is `null` on all 35 entries until the shared output-provenance mechanism
(#2918 / batch branch) fills it from the snapshot manifest; `node
docs/design/scripts/check-outputs.cjs` reports 2,167 page(s) and the index agree.

## Update 2026-12-16 — Phase-G review delegation repaired live (unit #2892 batch E)

The review delegation gap is repaired in the live record: the live delivery contract
`01a23ac7-045d-7014-a414-d8b4ab0fd62a` was superseded by `01a2800f-00d3-7cf2-b60a-b1ee91e261b7`
(live v2, approved by board decision `01a2800f-1f72-7ffa-b694-d7b4eb66fee6`), and the unchanged
`compliant` Phase-G review is `01a2800f-5d59-7270-a3e5-9e7d2a7f4767`, citing the published
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`review-repair.md`,
`post-live-readback.json`). The installed `docs/design/data` snapshot (generated_at
2026-12-16T14:38:59Z) predates the reopen and this repair, so the receipt regenerated on that
snapshot is still red on `T17-review`, `gate` and `closed-on-red` until the next design-pack
publish; the live read-backs prove the contract, review, approval and reopened row. Output
commit provenance (`provenance.commit = null` on all 35 outputs, #2918) remains open.
