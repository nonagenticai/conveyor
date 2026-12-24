# S06 — status reconciled to the measured acceptance (2026-12-16)

Unit #2868, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Installed live snapshot bundle `refs/heads/design-pack-data` at
  `e399b0e908221b11c44ce4db6040e431d34720c8` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files and 2,168 docs pages verified against `manifest.json`).
- The live row `01a1d039-0d2a-7007-bcd8-29bb24f36b54` was `closed` at version 16, with
  `meta.viability = "rework"` and close reason "the re-certification of the record-only
  closure against merged PR #1782 (S06)".
- `python3 scripts/verify-project.py --project S06` after binding the new capability check is
  red: `S06-review` (live contract's Phase-G review cites unpublished delegation
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409 — see `2026-12-16-review-delegation.md`), and
  the `gate` aggregate over it.
- P2 output provenance: 34/34 outputs carry a recorded gate, owner and real body; 34/34 lack
  `provenance.commit` — the shared pack publisher gap (#2918), recorded in
  `2026-12-16-output-provenance.md`.
- P1 capability: `S06-control-gate` passes (`python3 -I scripts/check-s06-control-gate.py
  --self-test` → 3 clauses and 11 tests are mapped and bound, exit 0).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 17, previously `closed` at version 16)
- `meta.reopen_reason`: the measured P1 failure (review `01a23fc4-9a2f-7c64-b914-4ccc67a98247`
  cites unpublished delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair was
  refused 409) and the P2 shared commit provenance gap (#2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2868); no scope or delivery change`
- `meta.reopen_scope`: the S06-control-gate capability check and its clause-bound tests stand;
  the Phase-G review delegation reference and shared pack commit provenance remain open
- `meta.reopened_at`: `2026-12-16T16:44:10.605052+00:00`

The read-back is stored at `docs/evidence/rework/S06/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S06.json` (installed snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 2,168 pages
verified against the manifest) is red — 18 checks, 3 failures:

- `S06-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates `S06-review`.
- `closed-on-red` (P0) — the installed snapshot bundle still carries the pre-reopen `closed`
  row; the live row is now `active` (read-back above) and the next published bundle follows it.

Passing: `S06-project`, `S06-baseline`, `S06-charter`, `S06-contract`, `S06-waivers`,
`S06-pi-cadence`, `S06-pi-plan`, `S06-pi-objectives`, `S06-wsjf`, `S06-demo-credits`,
`S06-lessons`, `S06-product`, `S06-artefact-standard`, `S06-rework` and the new executable
capability check `S06-control-gate` (`python3 -I scripts/check-s06-control-gate.py --self-test`
→ 3 clauses and 11 tests are mapped and bound, exit 0). P2 output provenance: 34/34 outputs
carry a recorded gate, owner and real body; 34/34 lack `provenance.commit` (shared #2918 gap,
see `2026-12-16-output-provenance.md`).
