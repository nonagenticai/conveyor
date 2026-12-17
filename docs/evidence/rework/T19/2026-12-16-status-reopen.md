# T19 — status reconciled to the measured acceptance (2026-12-16)

Unit #2899, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project T19 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 20 checks, 3 failures on `T19-review`, `gate` and `closed-on-red`. The new executable
  capability check `T19-meeting-gate` passes (10 clauses and 22 named tests mapped and bound,
  `python3 -I scripts/check-t19-meeting-gate.py --self-test` → exit 0). P1's live review
  delegation was repaired by re-issuing the delivery contract and recording the review under the
  published delegation (see `review-repair.md`), but the published snapshot bundle still carries
  the superseded contract/review until the next publish, so `T19-review` is red on the snapshot.
- P2 does not pass on raw provenance: all 36 T19 outputs carry a recorded gate and owner
  `georgiedekker`, no page renders `Gate unrecorded`, and none is a placeholder or thin body,
  but every `provenance.commit` is `null` (`data-provenance-commit="unrecorded"`), pending the
  shared output-provenance mechanism (#2918 / batch branch); 10 outputs retain retrospective
  titles (bulk rework, 2026-11-28). See `output-provenance.json`.
- The live row was `closed` at version 8 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-b30b-7256-990c-b6bed029befa`, the published re-authored standing delegation), cost and
scope recorded on the row's `meta` (`reopen-input.json`).

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 9, previously `closed` at version 8)
- `meta.reopen_reason`: the measured P1/P2 gaps (snapshot still carries the superseded contract
  and unpublished delegation until republished; all 36 T19 outputs carry `provenance.commit=null`
  pending the shared output-provenance mechanism; 10 retrospective-titled outputs remain recorded
  as historical)
- `meta.reopen_decision_ref`: `01a2757d-b30b-7256-990c-b6bed029befa`
- `meta.reopen_cost`: `one acceptance repair unit (#2899); no scope or delivery change`
- `meta.reopen_scope`: the standing `T19-meeting-gate` capability check and the live
  delivery-contract / Phase-G review reissue; the snapshot republish and output commit provenance
  remain open
- `meta.reopened_at`: `2026-12-16T17:40:03.984489+00:00`

The read-back is stored at `docs/evidence/rework/T19/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T19.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red at
20 checks, 3 failures:

- `T19-review` (P0) — the snapshot's live delivery contract's Phase-G review cites the
  unpublished `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair re-issued the contract
  as `01a27fee-20e7-7e0c-b567-7051c1256e7f` with review `01a27ff0-0626-75c1-8f65-ff0e4f7f2e81`
  citing the published delegation `01a2757d-b30b-7256-990c-b6bed029befa`; the snapshot must be
  republished to reflect it.
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `T19-project`, `T19-baseline`, `T19-charter`, `T19-closure-outputs`, `T19-contract`,
`T19-closure-gate`, `T19-waivers`, `T19-pi-cadence`, `T19-pi-plan`, `T19-pi-objectives`,
`T19-wsjf`, `T19-demo-credits`, `T19-lessons`, `T19-product`, `T19-artefact-standard`,
`T19-rework` and the new executable capability check `T19-meeting-gate`
(`python3 -I scripts/check-t19-meeting-gate.py --self-test` → 10 clauses and 22 tests mapped and
bound, exit 0). P2 content is sound — all 36 T19 outputs carry a recorded gate and owner
`georgiedekker`, no page renders `Gate unrecorded` or placeholders and none is thin — but the
recorded commit is `null` on all 36 entries until the shared output-provenance mechanism (#2918
/ batch branch) fills it from the snapshot manifest; `node docs/design/scripts/check-outputs.cjs`
reports `check-outputs: 2167 page(s) and the index agree` (exit 0).
