# S17 — status reconciled to the measured acceptance (2026-12-16)

Unit #2882, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59.448137+00:00; 19 data files + 2,168 docs pages verified).
- `python3 scripts/verify-project.py --project S17 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red (exit 1): 18 checks, 3 failures on `S17-review`, `gate` and `closed-on-red`. The new
  executable capability check `S17-benchmark-gate` passes (9 clauses and 20 tests mapped and
  bound, exit 0).
- P1 does not pass: the live contract review `01a23fc6-2e5f-76b4-a228-475c694616ba` cites the
  unpublished delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; `architecture.reviews_record`
  refused 409 (one review per contract) — see `2026-12-16-review-delegation.md`.
- P2 does not pass: all 34 S17 outputs carry a recorded gate and owner `georgiedekker`, no page
  renders `Gate unrecorded` or placeholders and none is thin, but `provenance.commit` is `null`
  on all 34 entries (`data-provenance-commit="unrecorded"`), pending the shared
  output-provenance mechanism (#2918 / batch branch) — see
  `2026-12-16-output-provenance.md`.
- The live row was `closed` at version 17 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published standing-delegation extension that
authorises the lifecycle rework including reopen where closed), cost and scope recorded on the
row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 18, previously `closed` at version 17)
- `meta.reopen_reason`: the measured P1/P2 gaps (review `01a23fc6-2e5f-76b4-a228-475c694616ba`
  cites unpublished delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair was
  refused 409; all 34 S17 outputs carry `provenance.commit=null` pending the shared
  output-provenance mechanism)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2882); no scope or delivery change`
- `meta.reopen_scope`: the standing `S17-benchmark-gate` capability check and the published
  output content; the Phase-G review delegation reference and output commit provenance remain
  open
- `meta.reopened_at`: `2026-12-16T17:29:48.075437+00:00`

The read-back is stored at `docs/evidence/rework/S17/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S17.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red at
18 checks, 3 failures:

- `S17-review` (P0) — the live delivery contract's Phase-G review cites the unpublished
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`; the governed repair through
  `architecture.reviews_record` was refused 409 (one review per contract, no update action).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the checked-in snapshot row was still `closed` while its manifest was
  red; the live row is now `active` (above).

Passing: `S17-project`, `S17-baseline`, `S17-charter`, `S17-contract`, `S17-waivers`,
`S17-pi-cadence`, `S17-pi-plan`, `S17-pi-objectives`, `S17-wsjf`, `S17-demo-credits`,
`S17-lessons`, `S17-product`, `S17-artefact-standard`, `S17-rework` and the new executable
capability check `S17-benchmark-gate` (`python3 -I scripts/check-s17-benchmark-gate.py
--self-test` → 9 clauses and 20 tests mapped and bound, exit 0). Output provenance (P2)
content is sound — all 34 S17 outputs carry a recorded gate and owner `georgiedekker`, no page
renders `Gate unrecorded` or placeholders and none is thin — but the recorded commit is `null`
on all 34 entries until the shared output-provenance mechanism (#2918 / batch branch) fills it
from the snapshot manifest; `node docs/design/scripts/check-outputs.cjs` reports 2,167 page(s)
and the index agree.
