# S02 — status reconciled to the measured acceptance (2026-12-16)

Unit #2864, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z).
- P1: `python3 scripts/verify-project.py --project S02` refreshed `docs/evidence/rework/S02.json`
  — red at 19 checks with 3 failures:
  - `S02-skeleton-gate` (new executable capability check) PASSES: `python3 -I
    scripts/check-s02-skeleton-gate.py --self-test` → 4 clauses and 16 tests mapped and bound;
    4 capabilities and 8 tests, exit 0.
  - `S02-review` (P0) FAILS: the live delivery contract `01a23cf6-c36c-7eb8-b9c1-81c8613ef477`'s
    Phase-G review `01a2420e-0b8d-7f73-9137-7d1d6f83d4e4` cites delegation
    `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, which is not a published output; the schema allows
    one review per delivery contract (`architecture_compliance_review_one UNIQUE (tenant_id,
    project_id, contract_id)`, `migrations/0054_architecture.sql`), so a replacement review is
    refused and the review-delegation repair is outside this acceptance-repair unit.
  - `gate` (P0) aggregates `S02-review`.
- P2: every S02 published output records its gate and owner (`georgiedekker`) and no page
  carries a placeholder marker, but:
  - all 34 of 34 outputs carry `commit: null` and render
    `data-provenance-commit="unrecorded"` (the shared output-provenance mechanism #2918 /
    `build-design-pack` backfill is absent from this branch; not edited here);
  - 12 of 34 outputs carry retrospective bulk-authoring titles (`(retrospective, ...)`, tranche-1
    /#1468 rework);
  - 1 of 34 pages is thin: `01a2759a-cc39-7480-9f44-1b9d80d3d755` (delivery-contract, 115
    words).
  The measurement is recorded at `docs/evidence/rework/S02/2026-12-16-outputs-provenance.json`.
- The live row was `closed` at version 18 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published standing delegation extension for the U5
programme rework), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 19, previously `closed` at version 18)
- `meta.reopen_reason`: the measured P1/P2 failures above (S02-review cites unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; all 34 outputs carry `commit: null` and
  render an unrecorded commit; 12 retrospective titles; 1 thin page)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2864); no scope or delivery change`
- `meta.reopen_scope`: the declared-gate capability check `S02-skeleton-gate` and the
  output-provenance measurement stand; the Phase-G review delegation reference and the shared
  output commit provenance (#2918) remain to be repaired/re-landed through governed routes
- `meta.reopened_at`: `2026-12-16T16:45:12.016298+00:00`

The read-back is stored at `docs/evidence/rework/S02/2026-12-16-projects-get.json` (also checked
with `programme-record.py --check --action projects.get --input
'{"id":"01a1d039-0d27-7b45-abb5-bf851a4c3d4a"}'`, exit 0).

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S02.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red at 19
checks, 3 failures:

- `S02-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; one review per contract is enforced by
  `architecture_compliance_review_one`, so a replacement review is refused and the repair is
  outside this unit.
- `gate` (P0) — aggregates `S02-review`.

Passing: `S02-project`, `S02-baseline`, `S02-charter`, `S02-closure-outputs`, `S02-contract`,
`S02-waivers`, `S02-pi-cadence`, `S02-pi-plan`, `S02-pi-objectives`, `S02-wsjf`,
`S02-demo-credits`, `S02-lessons`, `S02-product`, `S02-artefact-standard`, `S02-rework` and the
new executable capability check `S02-skeleton-gate` (`python3 -I
scripts/check-s02-skeleton-gate.py --self-test` → 4 clauses and 16 tests mapped and bound;
4 capabilities and 8 tests; exit 0).

Output provenance (P2) remains red: every S02 output records its gate and owner with no
placeholder marker, but 0 of 34 record a commit (shared output-provenance mechanism #2918 is
absent from this branch), 12 carry retrospective bulk-authoring titles, and 1 delivery-contract
page is thin (115 words). The measurement is at
`docs/evidence/rework/S02/2026-12-16-outputs-provenance.json`.
