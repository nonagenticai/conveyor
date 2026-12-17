# DESIGN-PUBLISH — status reconciled to the measured acceptance (2026-12-16)

Unit #2856, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate and commit
provenance, no retrospective bulk or placeholder closure evidence) pass; otherwise the row is
reopened or held open with the remaining gaps recorded.

## Measured state before the action

- Live `projects.get` read-back (`projects.get` for `01a1d039-0d39-7414-b43c-450de170ffe1`):
  status `closed`, version 14, close reason "the retrospective rework of tranche 0 (#526)",
  `meta.viability = "rework"`.
- Fresh live snapshot through the deployed worker pod binary (`--git-sha
  5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45.863929Z):
  19 data files and 2170 docs pages; 48 DESIGN-PUBLISH outputs.
- P1: the new executable capability check `DESIGN-PUBLISH-capability-gate` passes (both clauses
  bound and executed, exit 0); the Phase-G review delegation was repaired by re-issuing the
  delivery contract (`review-repair.md`), so `DESIGN-PUBLISH-contract` and
  `DESIGN-PUBLISH-review` pass.
- P2 is not yet recorded: 48 outputs, `provenance.gate` recorded 48/48, `provenance.commit`
  recorded 0/48 (every page renders `data-provenance-commit="unrecorded"`), 31 of 48 outputs
  carry retrospective bulk-authoring titles, and 4 rendered-svg pages are attachment-only. The
  shared output-provenance mechanism is #2918 (`p2-provenance-gap.json`,
  `output-provenance.json`).
- Remaining honest red checks on the fresh snapshot after the reopen: `DESIGN-PUBLISH-artefact-standard`
  (P1 package `std-safe-epic-design-publish:DESIGN-PUBLISH`), `DESIGN-PUBLISH-rework`
  (`std-safe-epic-design-publish` P1 and `seed_live_drift:DESIGN-PUBLISH` P1 — the seed still
  records DESIGN-PUBLISH `closed` while the live row is now `active`), and the aggregate `gate`.

## Governed action

`projects.reopen` via `scripts/programme-record.py` as `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), with the reason, decision reference
(`01a2757d-b30b-7256-990c-b6bed029befa`, the published re-authored standing delegation), measured
cost and scope recorded on the row's `meta` (`projects-reopen-input.json`,
`projects-reopen.json`).

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 15, previously `closed` at version 14)
- `meta.reopen_reason`: the measured P1/P2 gaps (P1 capability check and repaired review stand;
  all 48 outputs carry `provenance.commit=null` and 31 retrospective-titled / 4 attachment-only
  outputs remain pending #2918)
- `meta.reopen_decision_ref`: `01a2757d-b30b-7256-990c-b6bed029befa`
- `meta.reopen_cost`: `one acceptance repair unit (#2856); no scope or delivery change`
- `meta.reopen_scope`: DESIGN-PUBLISH acceptance only; the capability check and repaired review
  stand, output provenance and the retrospective/attachment-only content remain open
- `meta.reopened_at`: `2026-12-16T17:58:40.881208+00:00`

The read-back is stored at `docs/evidence/rework/DESIGN-PUBLISH/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/DESIGN-PUBLISH.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45.863929Z) is red
at 16 checks, 3 failures:

- `DESIGN-PUBLISH-artefact-standard` (P1) — mandatory artefact package
  `std-safe-epic-design-publish:DESIGN-PUBLISH` is open (now that the project is active).
- `DESIGN-PUBLISH-rework` (P0) — `std-safe-epic-design-publish:DESIGN-PUBLISH` (P1) and
  `seed_live_drift:DESIGN-PUBLISH` (P1; seed still says `closed`).
- `gate` (P0) — aggregates those two red gate checks.

Passing: `DESIGN-PUBLISH-project`, `DESIGN-PUBLISH-baseline`, `DESIGN-PUBLISH-charter`,
`DESIGN-PUBLISH-closure-outputs`, `DESIGN-PUBLISH-contract`, `DESIGN-PUBLISH-review`,
`DESIGN-PUBLISH-closure-gate`, `DESIGN-PUBLISH-waivers`, `DESIGN-PUBLISH-pi-cadence`,
`DESIGN-PUBLISH-wsjf`, `DESIGN-PUBLISH-demo-credits`, `DESIGN-PUBLISH-product` and the new
executable capability check `DESIGN-PUBLISH-capability-gate`
(`python3 -I scripts/check-design-publish-gate.py`, exit 0).
