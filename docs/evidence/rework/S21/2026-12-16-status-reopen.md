# S21 — status reconciled to the measured acceptance (2026-12-16)

Unit #2886, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data` (`e399b0e908221b11c44ce4db6040e431d34720c8`;
  snapshot `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `CONVEYOR_SSH_KEY=$HOME/.ssh/strato-vps CONVEYOR_HOST=admin@100.81.177.99 python3 scripts/verify-project.py --project S21 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 18 checks, 3 failures on `S21-review`, `gate` and `closed-on-red`. The new executable
  capability check `S21-prompt-gate` passes (5 clauses and 26 tests mapped and bound, exit 0).
- P2 does not pass: all 33 S21 outputs carry a recorded gate and owner `georgiedekker`, no
  page renders `Gate unrecorded`, no placeholder/TODO marker and no thin prose body (the two
  rendered-SVG pages are figure pages), but every `provenance.commit` is `null`
  (`data-provenance-commit="unrecorded"`), pending the shared output-provenance mechanism
  (#2918 / batch branch). Recorded in `docs/evidence/rework/S21/output-provenance.json`.
- The Phase-G review repair through `architecture.reviews_record` was refused 409 ("this
  delivery contract already records its one level") — see
  `2026-12-16-review-delegation.md`.
- The live row was `closed` at version 20 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 21, previously `closed` at version 20)
- `meta.reopen_reason`: the measured P1/P2 gaps (`S21-review` cites unpublished delegation
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409; all 33 S21 outputs carry
  `provenance.commit=null` pending the shared output-provenance mechanism #2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2886); no scope or delivery change`
- `meta.reopen_scope`: the standing `S21-prompt-gate` capability check, acceptance manifest and
  output provenance record; the Phase-G review delegation reference and the shared output
  commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:49:34.338438+00:00`

The read-back is stored at `docs/evidence/rework/S21/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S21.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red at 18 checks, 3 failures:

- `S21-review` (P0) — the live delivery contract `01a23d04-fb47-76c0-9083-d22ffda38e94`'s
  Phase-G review `01a23fc6-e9e6-7f50-a4ec-93d1f7c8aea4` cites the unpublished delegation
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).
- P2 output provenance (shared code) — all 33 S21 outputs carry `provenance.commit=null`
  pending the shared output-provenance mechanism (#2918 / batch branch); gate, owner and page
  body pass.

Passing: `S21-project` (active after this action), `S21-baseline`, `S21-charter`,
`S21-contract`, `S21-waivers`, `S21-pi-cadence`, `S21-pi-plan`, `S21-pi-objectives`,
`S21-lessons`, `S21-wsjf`, `S21-demo-credits`, `S21-product`, `S21-artefact-standard`,
`S21-rework`, and the new executable capability check `S21-prompt-gate`
(`python3 -I scripts/check-s21-prompt-gate.py --self-test` → 5 clauses and 26 tests mapped and
bound, exit 0). `node docs/design/scripts/check-outputs.cjs` reports 2,167 page(s) and the
index agree (exit 0).
