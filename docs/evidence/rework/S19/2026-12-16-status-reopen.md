# S19 — status reconciled to the measured acceptance (2026-12-16)

Unit #2884, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Live row `01a1d039-0d31-77b6-80e2-1c7205d63f99` (`S19`) was `closed` at version 15, with
  `meta.viability` = `rework` and the prior reopen reason
  `re-certify the record-only closure against the merged review (PR #1782)`.
- P1: `acceptance/programme/S19.toml` now binds the capability check `S19-eval-gate`;
  `python3 -I scripts/check-s19-eval-gate.py --self-test` exits 0 with
  `12 clauses and 20 tests are mapped and bound`, and the refreshed receipt
  `docs/evidence/rework/S19.json` records `S19-eval-gate` as `pass`
  (`python3 scripts/verify-project.py --project S19` exited 1, however: the manifest is
  **red** on `S19-review` — the live delivery contract
  `01a23d03-c6d7-7372-a5ee-64676e492011` carries Phase-G review
  `01a23fc6-8e3c-7e76-9cc5-449b8de01a3c` whose `delegation_ref`
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` is unpublished in the 2026-12-16 snapshot — which
  also reds the `gate` check, and the pre-reopen snapshot carries `closed-on-red`).
- P2: measured on the installed snapshot (`outputs.js` `generated_at`
  2026-12-16T14:38:59Z): 35 S19 outputs; 35/35 carry `provenance.gate` and owner
  `georgiedekker`; **0/35 carry a recorded commit** (all pages render
  `Rendered from unrecorded`); **10/35 are retrospective bulk authoring**; 0 thin/TODO.
  The shared commit-provenance mechanism is delivered by #2918 / the batch branch and is
  outside this unit's scope. See `2026-12-16-provenance.md`.

## Governed action

`projects.reopen` through `scripts/programme-record.py`, with the reason, decision
reference (`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing
delegation extension), measured cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`
(`docs/evidence/rework/S19/2026-12-16-projects-get.json`). The row now reads:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: P1 manifest is red on `S19-review` (review
  `01a23fc6-8e3c-7e76-9cc5-449b8de01a3c` cites unpublished delegation
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`), while `S19-eval-gate` passes; P2 output
  provenance fails (35/35 outputs carry `provenance.commit` unrecorded; 10/35 retrospective
  bulk authoring, tranche-8 rework); the project must not stay closed on the retrospective
  shortcut record.
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2884); no scope or delivery change`
- `meta.reopen_scope`: the standing `S19-eval-gate` capability check; the Phase-G review
  delegation reference (`01a2021d` unpublished) and output commit provenance plus
  retrospective bulk authoring remain open (shared provenance mechanism #2918).
- `meta.reopened_at`: `2026-12-16T17:50:54.067682+00:00`

The refreshed receipt `docs/evidence/rework/S19.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z — taken
before the reopen) is red at 18 checks, 3 failures:

- `S19-review` (P0) — the live contract's Phase-G review cites the unpublished delegation
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`.
- `gate` (P0) — aggregates `S19-review`.
- `closed-on-red` (P0) — the snapshot row is closed while its manifest is red; the live row
  is now `active` (version 16) with the gaps recorded.

Passing includes the new executable capability check `S19-eval-gate`
(`python3 -I scripts/check-s19-eval-gate.py --self-test` → 12 clauses and 20 tests mapped
and bound, exit 0).
