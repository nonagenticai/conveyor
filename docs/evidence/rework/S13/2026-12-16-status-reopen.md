# S13 — status reconciled to the measured acceptance (2026-12-16)

Unit #2878, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  `2026-12-16T14:38:59.448137+00:00`; 19 data files + 2,168 rendered pages verified against
  the manifest).
- P1: `python3 scripts/verify-project.py --project S13 --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` (with the live transport env) refreshed
  `docs/evidence/rework/S13.json` — red at 20 checks with 3 failures:
  - `S13-process-gate` (new executable capability check) PASSES: `python3 -I
    scripts/check-s13-process-gate.py --self-test` → 6 clauses and 21 tests are mapped and
    bound; ledger 348 rows (280 matrix targets, 0 delta); catalogue manifest 288 entries over
    72 type files; Postgres-only limb without `REDIS_URL`; exit 0.
  - `S13-review` (P0) FAILS: the live delivery contract
    `01a23cff-9b47-7943-96d3-81d5f0019b16`'s Phase-G review
    `01a2420e-43c0-79a7-84c7-1011d81036cf` cites delegation_ref
    `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, which is not a published output; the governed
    repair through `architecture.reviews_record` was refused 409 (one review per contract) —
    see `2026-12-16-review-delegation.md`.
  - `gate` (P0) aggregates `S13-review`.
  - `closed-on-red` (P0): the snapshot row is still `closed` while its manifest is red; the
    live row is now `active` (below).
- P2: every S13 published output records its gate and owner (`georgiedekker`), no page
  renders `Gate unrecorded` or a placeholder marker, and none is thin, but:
  - all 35 of 35 outputs carry `commit: null` and render
    `data-provenance-commit="unrecorded"` (the shared output-provenance mechanism #2918 /
    `build-design-pack` backfill is absent from this branch; not edited here);
  - 12 of 35 outputs carry retrospective bulk-authoring titles (`(retrospective, ...)`,
    tranche-8/#526 rework).
  The measurement is recorded at `docs/evidence/rework/S13/2026-12-16-outputs-provenance.json`.
- Catalogue note: the declared gate text says "the default catalogue is exactly 280". At the
  S13 build that was 70 card types × 4 = 280. On the 2026-12-16 tree the default catalogue
  manifest has 288 entries (72 type files × 4) because `blog_article` and `crm_lead` were
  added by later slices; the S13 matrix's 280 `process:` targets in
  `parity/flow-dispositions.tsv` are all present and exact, and the manifest matches its type
  files exactly (`the_manifest_matches_the_type_files_exactly`).
- The live row was `closed` at version 17 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 18, previously `closed` at version 17)
- `meta.reopen_reason`: the measured P1/P2 gaps (the Phase-G review
  `01a2420e-43c0-79a7-84c7-1011d81036cf` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and the governed repair was refused 409; all 35 S13
  outputs carry `commit: null` and 12 carry retrospective titles)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2878); no scope or delivery change`
- `meta.reopen_scope`: the standing `S13-process-gate` capability check and closure output
  content stand; the Phase-G review delegation reference and output commit provenance remain
  open through governed routes (review amendment and shared output-provenance mechanism #2918)
- `meta.reopened_at`: `2026-12-16T17:34:18.946296+00:00`

The read-back is stored at `docs/evidence/rework/S13/2026-12-16-projects-get.json` (checked
with `programme-record.py --check --action projects.get --input
'{"id":"01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e"}'`, exit 0).

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S13.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
`2026-12-16T14:38:59.448137+00:00`) is red at 20 checks, 3 failures:

- `S13-review` (P0) — the live delivery contract's Phase-G review cites delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, which is not a published output; the governed
  repair through `architecture.reviews_record` was refused 409 (one review per contract) and
  the replacement published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` cannot be
  recorded on the same contract.
- `gate` (P0) — aggregates `S13-review`.
- `closed-on-red` (P0) — the installed snapshot still shows the row closed while its manifest
  is red; the live row is now `active` (above).

Passing: `S13-project`, `S13-baseline`, `S13-charter`, `S13-closure-outputs`,
`S13-contract`, `S13-closure-gate`, `S13-waivers`, `S13-pi-cadence`, `S13-pi-plan`,
`S13-pi-objectives`, `S13-lessons`, `S13-wsjf`, `S13-demo-credits`, `S13-product`,
`S13-artefact-standard`, `S13-rework` and the new executable capability check
`S13-process-gate` (`python3 -I scripts/check-s13-process-gate.py --self-test` → 6 clauses
and 21 tests mapped and bound, exit 0).

Output provenance (P2) remains red: every S13 output records its gate and owner with no
placeholder marker and no thin page, but 0 of 35 record a commit (shared output-provenance
mechanism #2918 is absent from this branch) and 12 carry retrospective bulk-authoring titles.
The measurement is at `docs/evidence/rework/S13/2026-12-16-outputs-provenance.json`.
