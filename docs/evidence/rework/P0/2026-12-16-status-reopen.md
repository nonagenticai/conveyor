# P0 — status reconciled to the measured acceptance (2026-12-16)

Unit #2860, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Installed live snapshot bundle `refs/heads/design-pack-data` at
  `e399b0e908221b11c44ce4db6040e431d34720c8` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data
  files and 2,168 docs pages verified against `manifest.json`).
- The live row `01a1dcb8-d24b-76de-b901-56fd56e001bc` was `closed` at version 19.
- P1: `python3 scripts/verify-project.py --project P0` refreshed `docs/evidence/rework/P0.json`
  (with the live transport for the `P0-charter` check). The new executable capability check
  `P0-definition-set-gate` (`python3 -I scripts/check-p0-definition-set-gate.py --self-test` →
  3 clauses and 12 named checks mapped and bound, exit 0) passes. The fresh snapshot leaves the
  red `P0-review` — the live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` carries
  Phase-G review `01a2420d-f6ef-7a68-89b3-0c9a5a393121` whose `evidence.delegation_ref`
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is unpublished after the 2026-12 re-authoring — and the
  `gate` aggregate over it, plus `closed-on-red` while the installed snapshot still carries the
  pre-reopen closed row. The in-place `architecture.reviews_record` repair was refused 409 (see
  `2026-12-16-review-delegation.md`).
- P2: every one of the 201 P0 published outputs records its gate and owner (`georgiedekker`)
  with no placeholder, thin or test-identity body (`node docs/design/scripts/check-outputs.cjs`
  reports 2167 page(s) and the index agree), but **all 201 of 201 outputs carry
  `provenance.commit: null` and render `data-provenance-commit="unrecorded"`**; 90 titles carry
  the historical `(retrospective, ...)` marking with substantive bodies; 5 pages mention
  "placeholder" in substantive prose. The commit backfill is the shared output-provenance
  mechanism (#2918 / batch branch), absent from this branch and not edited here. Measurement:
  `docs/evidence/rework/P0/2026-12-16-outputs-provenance.json`.

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension for the U5 programme rework), cost and scope recorded on the row's `meta`. Input:
`docs/evidence/rework/P0/2026-12-16-reopen-input.json`.

## Result

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row `01a1dcb8-d24b-76de-b901-56fd56e001bc` now reads:

- `status`: `active` (version 20, previously `closed` at version 19)
- `meta.reopen_reason`: the measured P1 failure (`P0-review` fails because the live delivery
  contract's Phase-G review cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, and the in-place `architecture.reviews_record` repair
  was refused 409) and the P2 shared commit provenance gap (all 201 outputs carry
  `provenance.commit: null`, pending #2918)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b` (the published re-authored
  standing delegation extension for the U5 programme rework)
- `meta.reopen_cost`: `one acceptance repair unit (#2860); no scope or delivery change`
- `meta.reopen_scope`: the `P0-definition-set-gate` capability check and its clause-bound tests
  stand; the Phase-G review delegation reference and the shared output commit provenance remain
  open
- `meta.reopened_at`: `2026-12-16T18:01:09.576016+00:00`

The read-back is stored at `docs/evidence/rework/P0/2026-12-16-projects-get.json` and checked
with `programme-record.py --check --action projects.get --input
'{"id":"01a1dcb8-d24b-76de-b901-56fd56e001bc"}'` (exit 0).

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/P0.json` (installed snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red — 21
checks, 3 failures:

- `P0-review` (P0) — the live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` carries
  Phase-G review `01a2420d-f6ef-7a68-89b3-0c9a5a393121` whose `evidence.delegation_ref`
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is unpublished after the 2026-12 re-authoring; the
  in-place `architecture.reviews_record` repair was refused 409 (one review per contract, no
  review-update action).
- `gate` (P0) — aggregates `P0-review`.
- `closed-on-red` (P0) — the installed snapshot bundle still carries the pre-reopen `closed`
  row; the live row is now `active` (read-back above) and the next published bundle follows it.

Passing (18): `P0-project`, `P0-baseline`, `P0-charter`, `P0-closure-outputs`, `P0-contract`,
`P0-closure-gate`, `P0-waivers`, `P0-benefit-baseline`, `P0-pi-cadence`, `P0-wsjf`,
`P0-demo-credits`, `P0-lessons`, `P0-pi-plan`, `P0-pi-objectives`, `P0-product`,
`P0-artefact-standard`, `P0-rework` and the new executable capability check
`P0-definition-set-gate` (`python3 -I scripts/check-p0-definition-set-gate.py --self-test` → 3
clauses and 12 named checks mapped and bound; exit 0).

P2 output provenance remains red: 201 P0 outputs, 201 with gate, 0 with commit (shared #2918
gap), 0 placeholder/TODO, 0 thin, 0 test-identity owners, 90 historical retrospective titles, 5
pages with substantive prose mentions of "placeholder". Measurement:
`docs/evidence/rework/P0/2026-12-16-outputs-provenance.json`.

## Post-repair addendum (2026-12-16)

The `P0-review` delegation gap recorded above has been repaired live by the governed contract
re-issue chain in `review-repair.md`: the live delivery contract is now
`01a2800d-66b0-7f9d-9681-d975ced7f458` with Phase-G review
`01a2800d-f954-7b26-bc84-89bf4f56b96b` citing the published delegation
`01a2757d-b30b-7256-990c-b6bed029befa` (read-backs in `post-live-readback.json` and
`reissue-*.json`). The regenerated `P0.json` still shows `P0-review`, `gate` and
`closed-on-red` red only because the installed snapshot bundle predates the reopen and these
writes; the next published bundle carries the repaired rows. The P2 output-provenance gap
above remains open and outside this repair.
