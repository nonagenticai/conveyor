# S05 — status reconciled to the measured acceptance (2026-12-16)

Unit #2867, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot bundle installed from `refs/heads/design-pack-data`
  (`git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files and 2,168 rendered pages; 2,167 pages named by the
  output index, verified by `node docs/design/scripts/check-outputs.cjs`).
- The new executable capability check `S05-board-gate`
  (`python3 -I scripts/check-s05-board-gate.py --self-test`) exits 0: 7 gate clauses, 10
  named tests and 5 executable checks mapped and bound.
- `python3 scripts/verify-project.py --project S05 --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` → red: 18 checks, 3 failures — `S05-review` (the
  live contract's Phase-G review `01a23fc3-9e7d-7b72-bf0f-b06da6857c86` cites the
  unpublished delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`), `gate` (aggregates it)
  and `closed-on-red` (the snapshot row is closed on a red manifest). The governed repair
  through `architecture.reviews_record` was refused 409 — see
  `2026-12-16-review-delegation.md`.
- P2 output provenance: 34 S05 outputs all carry a recorded `gate`, owner `georgiedekker`
  and non-placeholder bodies, but 34/34 carry `commit: null` and render
  `data-provenance-commit="unrecorded"`; the shared pack/provenance mechanism (`#2918` /
  batch commit `d2427cfadf`) is not in this branch, so P2 is not yet met.
- The live row was `closed` at version 15 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: the measured P1 failure (review
  `01a23fc3-9e7d-7b72-bf0f-b06da6857c86` cites unpublished delegation
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair was refused 409) and the pending
  shared P2 provenance mechanism
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2867); no scope or delivery change`
- `meta.reopen_scope`: the standing `S05-board-gate` check; the Phase-G review delegation
  reference remains open; output commit provenance awaits the shared mechanism (#2918)
- `meta.reopened_at`: `2026-12-16T16:43:43.427028+00:00`

The read-back is stored at `docs/evidence/rework/S05/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S05.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 2,167
rendered pages verified against the manifest) is red at 18 checks, 3 failures:

- `S05-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates `S05-review`.
- `closed-on-red` (P0) — the installed snapshot bundle was captured while the live row was
  still `closed`; the live read-back above is `active`.

Passing: `S05-project`, `S05-baseline`, `S05-charter`, `S05-contract`, `S05-waivers`,
`S05-pi-cadence`, `S05-pi-plan`, `S05-pi-objectives`, `S05-lessons`, `S05-wsjf`,
`S05-demo-credits`, `S05-product`, `S05-artefact-standard`, `S05-rework` and the new
executable capability check `S05-board-gate` (`python3 -I scripts/check-s05-board-gate.py
--self-test` → 7 clauses, 10 tests and 5 executable checks mapped and bound, exit 0).

Output provenance (P2) is not yet met: all 34 S05 outputs carry a recorded gate, owner
`georgiedekker` and non-placeholder bodies, but 34/34 carry `commit: null` pending the shared
pack/provenance mechanism (#2918 / batch commit `d2427cfadf`), which is outside this unit's
file scope.
