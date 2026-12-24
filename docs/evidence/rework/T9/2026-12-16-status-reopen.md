# T9 — status reconciled to the measured acceptance (2026-12-16)

Unit #2909, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project T9 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 20 checks, 3 failures on `T9-review`, `gate` and `closed-on-red`. The new executable
  capability check `T9-adm-gate` passes (5 clauses and 14 named tests mapped and bound,
  `python3 -I scripts/check-t9-adm-gate.py --self-test` → exit 0). P1's live review delegation
  was repaired by re-issuing the delivery contract and recording the review under the published
  delegation (see `review-repair.md`), but the published snapshot bundle still carries the
  superseded contract/review until the next publish, so `T9-review` is red on the snapshot.
- P2 does not pass on raw provenance: all 46 T9 outputs carry a recorded gate and owner
  `georgiedekker`, no page renders `Gate unrecorded`, and none is a placeholder or thin body,
  but every `provenance.commit` is `null` (`data-provenance-commit="unrecorded"`), pending the
  shared output-provenance mechanism (#2918 / batch branch); 9 outputs retain retrospective
  titles (bulk rework, 2026-11-22 and 2026-11-28). See `output-provenance.json`.
- The live row was `closed` at version 19 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation), cost and
scope recorded on the row's `meta` (`reopen-input.json`).

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 20, previously `closed` at version 19)
- `meta.reopen_reason`: the measured P1/P2 gaps (snapshot still carries the superseded contract
  and unpublished delegation until republished; all 46 T9 outputs carry `provenance.commit=null`
  pending the shared output-provenance mechanism; 9 retrospective-titled outputs remain recorded
  as historical)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2909); no scope or delivery change`
- `meta.reopen_scope`: the standing `T9-adm-gate` capability check and the live
  delivery-contract / Phase-G review reissue; the snapshot republish and output commit provenance
  remain open, and the 9 retrospective-titled outputs are carried as historical pending the
  owner-ruled in-place re-authoring
- `meta.reopened_at`: `2026-12-16T17:52:35.217818+00:00`

The read-back is stored at `docs/evidence/rework/T9/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T9.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red at
20 checks, 3 failures:

- `T9-review` (P0) — the snapshot's live delivery contract's Phase-G review cites the
  unpublished `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the governed repair re-issued the contract
  as `01a27ffa-0dc5-71cd-acde-b593a99528e0` with review `01a27ffb-4844-783b-a7ae-e44b0aeaabd4`
  citing the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`; the snapshot must be
  republished to reflect it.
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `T9-project`, `T9-baseline`, `T9-charter`, `T9-closure-outputs`, `T9-contract`,
`T9-closure-gate`, `T9-waivers`, `T9-pi-cadence`, `T9-pi-plan`, `T9-pi-objectives`,
`T9-wsjf`, `T9-demo-credits`, `T9-lessons`, `T9-product`, `T9-artefact-standard`,
`T9-rework` and the new executable capability check `T9-adm-gate`
(`python3 -I scripts/check-t9-adm-gate.py --self-test` → 5 clauses and 14 tests mapped and
bound, exit 0). P2 content is sound — all 46 T9 outputs carry a recorded gate and owner
`georgiedekker`, no page renders `Gate unrecorded` or placeholders and none is thin — but the
recorded commit is `null` on all 46 entries until the shared output-provenance mechanism (#2918
/ batch branch) fills it from the snapshot manifest; 9 outputs retain retrospective titles
(bulk rework) carried as historical. `node docs/design/scripts/check-outputs.cjs` reports
`check-outputs: 2167 page(s) and the index agree` (exit 0; self-test 12/12).
