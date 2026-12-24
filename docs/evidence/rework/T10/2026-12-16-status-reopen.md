# T10 — status reconciled to the measured acceptance (2026-12-16)

Unit #2890 (slice T10), P3. The issue's rule: the live row is `closed` only when P1 (the
executable acceptance manifest green on fresh evidence) and P2 (every published output's gate
and commit provenance) pass; otherwise the row is reopened or held open with the remaining
gaps recorded.

## Measured state before the action

- Fresh live snapshot installed from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`,
  manifest `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated
  2026-12-16T14:38:59Z, 19 data files + 2,168 docs pages, 2,167 rendered outputs).
- `python3 scripts/verify-project.py --project T10 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red, 20 checks, 4 failures: `T10-review` (the live contract's Phase-G review
  `01a23ac9-842c-7d91-8a16-cea18920d865` cites unpublished delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`), `T10-product` (open P0 package
  `pi_plan_missing:tranche-15`, tranche 15 authorised, `apply_to: ASSET`, `owner_project: T10`),
  `gate` (aggregates both) and `closed-on-red` (the snapshot predates the reopen). The new
  executable capability check `T10-cadence-gate` passes (5 clauses and 18 named tests mapped
  and bound, exit 0).
- P2 output provenance: 43 T10 outputs, 43 carry `provenance.gate` and owner `georgiedekker`,
  no placeholder and no thin non-SVG body, but 43/43 carry `provenance.commit: null` and their
  pages render `data-provenance-commit="unrecorded"`. The shared pack/provenance mechanism
  (#2918) is not on this slice branch; see
  `docs/evidence/rework/T10/2026-12-16-output-provenance.json`.
- Live row before the action: `status: closed`, version 18, `meta.viability: "rework"`.

## Governed action

`projects.reopen` via `scripts/programme-record.py`, recording the measured gaps, the published
replacement standing-delegation decision `01a2757d-d272-74c5-ba5e-0c063c799f5b`, the cost and
the scope on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 19, previously `closed` at version 18)
- `meta.reopen_reason`: the measured P1 failures (`T10-review` cites unpublished delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; `T10-product` open P0 package
  `pi_plan_missing:tranche-15`) and the measured P2 failure (`provenance.commit` unrecorded
  on all 43 T10 outputs; shared provenance mechanism #2918 pending)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2890); no scope or delivery change`
- `meta.reopen_scope`: the standing `T10-cadence-gate` capability check; output provenance
  commit recording (#2918), the Phase-G review delegation reference repair and the open
  `pi_plan_missing:tranche-15` package remain open
- `meta.reopened_at`: `2026-12-16T17:49:23.195387+00:00`

The read-back is stored at `docs/evidence/rework/T10/2026-12-16-projects-get.json` (the
pre-action row is `2026-12-16-projects-get-before.json`).

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/T10.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated 2026-12-16T14:38:59Z) is red at 20
checks, 4 failures:

- `T10-review` (P0) — the live delivery contract `01a23ac9-731b-775b-932a-5722af121630`'s
  Phase-G review `01a23ac9-842c-7d91-8a16-cea18920d865` cites the unpublished delegation
  `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; published replacement is
  `01a2757d-d272-74c5-ba5e-0c063c799f5b`. `architecture.reviews_record` admits one review
  per contract and has no update action, so the repair route is a re-issued delivery contract
  under the published delegation, outside this unit's manifest change.
- `T10-product` (P0) — open P0 package `pi_plan_missing:tranche-15` (tranche 15 is
  authorised; `apply_to: ASSET`, `owner_project: T10`): the tranche-15 PI plan is not
  published.
- `gate` (P0) — aggregates `T10-review` and `T10-product`.
- `closed-on-red` (P0) — the snapshot predates the `projects.reopen`; the live read-back
  above records the row as `active`.

Passing: all other checks plus the new executable capability check `T10-cadence-gate`
(`python3 -I scripts/check-t10-cadence-gate.py --self-test` → 5 clauses and 18 named tests
mapped and bound, exit 0). P2 measurements on the snapshot:
`docs/evidence/rework/T10/2026-12-16-output-provenance.json` — 43 outputs, 43 with recorded
gate and owner `georgiedekker`, 0 placeholder, 0 thin non-SVG body, 43 with
`provenance.commit: null` (shared gap #2918); `node docs/design/scripts/check-outputs.cjs`
reports 2,167 page(s) and the index agree.
