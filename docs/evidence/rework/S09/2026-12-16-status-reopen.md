# S09 — status reconciled to the measured acceptance (2026-12-16)

Unit #2874, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Live row `01a1d039-0d2d-71f1-a403-c9abe52c1888` (`S09`) was `closed` at version 16, with
  `meta.close_reason` = `the retrospective rework of tranche 4 (#526)` and
  `meta.viability` = `rework`.
- P1: `acceptance/programme/S09.toml` now binds the capability check `S09-feature-gate`;
  `python3 -I scripts/check-s09-feature-gate.py --self-test` exits 0 with
  `7 clauses and 13 tests are mapped and bound`, and the refreshed receipt
  `docs/evidence/rework/S09.json` records `S09-feature-gate` as `pass`
  (`python3 scripts/verify-project.py --project S09` exited 1, however: the manifest is
  **red** on `S09-review` — the live delivery contract
  `01a23cfd-29af-785f-b782-be939267b2e6` carries Phase-G review
  `01a223f3-489c-7ee9-9453-0240acde63fa` whose `delegation_ref`
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is unpublished in the 2026-12-16 snapshot — which
  also reds the `gate` check, and the pre-reopen snapshot carries `closed-on-red`).
- P2: measured on the installed snapshot (`outputs.js` `generated_at`
  2026-12-16T14:38:59Z): 34 S09 outputs; 34/34 carry `provenance.gate` and owner
  `georgiedekker`; **0/34 carry a recorded commit** (all pages render
  `Rendered from unrecorded`); **14/34 are retrospective bulk authoring**; 0 thin/TODO.
  The shared commit-provenance mechanism is delivered by #2918 / the batch branch and is
  outside this unit's scope. See `2026-12-16-provenance.md`.

## Governed actions

1. `projects.reopen` through `scripts/programme-record.py`, with the reason, decision
   reference (`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing
   delegation extension), measured cost and scope recorded on the row's `meta`.
2. `projects.update` (`--if-match 17`, `meta` merge) to amend `meta.reopen_reason` and
   `meta.reopen_scope` so they record the measured `S09-review` delegation gap as well as the
   P2 provenance gap.

## Result — reopened (read-back verified)

Both writes exited 0 and `programme-record.py` read the row back with `projects.get`
(`docs/evidence/rework/S09/2026-12-16-projects-get.json`). The row now reads:

- `status`: `active` (version 18, previously `closed` at version 16)
- `meta.reopen_reason`: P1 manifest is red on `S09-review` (review
  `01a223f3-489c-7ee9-9453-0240acde63fa` cites unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`), while `S09-feature-gate` passes; P2 output
  provenance fails (34/34 outputs carry `provenance.commit` unrecorded; 14/34 retrospective
  bulk authoring, tranche-4 rework #526); the project must not stay closed on the
  retrospective shortcut record.
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2874); no scope or delivery change`
- `meta.reopen_scope`: the standing `S09-feature-gate` capability check; the Phase-G review
  delegation reference (`01a1fb9f` unpublished) and output commit provenance plus
  retrospective bulk authoring remain open (shared provenance mechanism #2918).
- `meta.reopened_at`: `2026-12-16T16:48:55.421915+00:00`

The refreshed receipt `docs/evidence/rework/S09.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z — taken
before the reopen) is red at 20 checks, 3 failures:

- `S09-review` (P0) — the live contract's Phase-G review cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.
- `gate` (P0) — aggregates `S09-review`.
- `closed-on-red` (P0) — the snapshot row is closed while its manifest is red; the live row
  is now `active` (version 18) with the gaps recorded.

Passing includes the new executable capability check `S09-feature-gate`
(`python3 -I scripts/check-s09-feature-gate.py --self-test` → 7 clauses and 13 tests mapped
and bound, exit 0).
