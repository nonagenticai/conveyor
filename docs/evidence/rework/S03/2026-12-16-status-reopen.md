# S03 — status reconciled to the measured acceptance (2026-12-16)

Unit #2865, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot installed from `refs/heads/design-pack-data` (bundle commit
  `e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z).
- P1: `python3 scripts/verify-project.py --project S03` refreshed `docs/evidence/rework/S03.json`.
  The new executable capability check `S03-domain-gate`
  (`python3 -I scripts/check-s03-domain-gate.py --self-test` → 5 clauses and 20 tests mapped and
  bound, exit 0) passes. The fresh snapshot leaves three reds: `S03-review` (the live contract's
  review cites the unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`),
  `S03-artefact-standard` (5 open TOGAF architecture-artifact-instance P2 packages for S03) and
  their aggregate `gate`.
- P2: every S03 published output records its gate and owner (`georgiedekker`), with no
  placeholder, thin or test-identity body, but **all 32 of 32 outputs carry `commit: null` and
  render `data-provenance-commit="unrecorded"`**. The commit backfill is the shared
  output-provenance mechanism (#2918 / #2857), absent from this branch; it is not edited here.
  The measurement is recorded at `docs/evidence/rework/S03/2026-12-16-outputs-provenance.json`.
- The live row was `closed` at version 15 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-standing delegation extension for the
U5 programme rework), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 16, previously `closed` at version 15)
- `meta.reopen_reason`: P2 output provenance is not proved (32 of 32 S03 outputs carry a
  recorded gate and owner but `provenance.commit` is null; the shared commit backfill has not
  landed on this branch); P1 capability acceptance (`S03-domain-gate`) is green.
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2865); no scope or delivery change`
- `meta.reopen_scope`: the standing `S03-domain-gate` capability check and its receipt; the
  shared output-provenance commit backfill remains to be delivered and the snapshot
  re-published with the recorded commit.
- `meta.reopened_at`: `2026-12-16T16:41:38.185207+00:00`

The read-back is stored at `docs/evidence/rework/S03/2026-12-16-projects-get.json`.

## Remaining gaps recorded

The refreshed receipt `docs/evidence/rework/S03.json` (snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red on
three checks:

- `S03-review` (P0) — the live delivery contract `01a23cf7-5fa4-7649-8306-211723d37c98` carries
  review `01a2420e-111a-75e6-8b3e-6ae8d90bb92b` whose `evidence.delegation_ref`
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is not a published output after the 2026-12
  re-authoring (the published replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b`).
- `S03-artefact-standard` (P1) — 5 mandatory standard artefact package(s) open:
  `std-togaf-architecture-artifact-instance-01a27b05-*:S03`.
- `gate` (P0) — aggregates those two red gate checks.

Passing: every other check including the new executable capability check `S03-domain-gate`
(`python3 -I scripts/check-s03-domain-gate.py --self-test` → 5 clauses and 20 tests mapped and
bound, exit 0). Output provenance measurement: 32 outputs, 32 with gate, 0 with commit,
0 placeholder, 0 test-identity owner, 0 thin body, 12 retrospective titles;
`node docs/design/scripts/check-outputs.cjs` reports 2167 page(s) and the index agree.
