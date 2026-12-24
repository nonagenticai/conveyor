# S06c — status reconciled to the measured acceptance (2026-12-16)

Unit #2870, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance) and P2 (every published output's gate, commit, owner and body) pass; otherwise
the row is reopened or held open with the remaining gaps recorded.

## Measured state before the action

- Fresh live snapshot `docs/design/data` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z).
- `python3 scripts/verify-project.py --project S06c --snapshot docs/design/data` → red:
  20 checks, failures on `S06c-review`, `gate` and `closed-on-red`. The new executable
  capability check `S06c-mcp-tasks-gate`
  (`python3 -I scripts/check-s06c-mcp-tasks-gate.py --self-test`) passes: 5 clauses and
  7 named tests are mapped and bound, exit 0. The remaining P1 verifier failure is
  `S06c-review`: the live delivery contract `01a23cfa-b9d0-753c-9d99-8ae8559b2a0d`'s
  Phase-G review `01a2420e-1fbf-76f4-b25b-c0720e505efe` cites the delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, which is unpublished after the 2026-12
  re-authoring; the published replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- P2 fails: 34/34 published S06c outputs carry a recorded gate and owner, but
  `provenance.commit` is `null` and 34/34 pages render
  `data-provenance-commit="unrecorded"`. No placeholder or thin body remains
  (0/34). The shared fix is #2918 / issue/2857-audit-acceptance-batch commit
  `d2427cfadf`, outside this unit's file scope. Evidence:
  `2026-12-16-output-provenance.json`.
- The live row was `closed` at version 13 (`meta.viability = "rework"`).

## Governed action

`projects.reopen` through `scripts/programme-record.py`, recording the measured reason,
decision reference (`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published standing
delegation extension), cost and scope on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row now reads:

- `status`: `active` (version 14, previously `closed` at version 13)
- `meta.reopen_reason`: the measured gaps — 34/34 outputs lack `provenance.commit` (pages
  unrecorded; shared fix #2918) and the live contract's Phase-G review cites the
  unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the new capability check
  `S06c-mcp-tasks-gate` passes
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2870); no scope or delivery change`
- `meta.reopen_scope`: the standing `S06c-mcp-tasks-gate` check and output provenance; P2
  output provenance and the Phase-G review delegation reference remain open
- `meta.reopened_at`: `2026-12-16T16:46:07.271959+00:00`

The read-back is stored at `docs/evidence/rework/S06c/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S06c.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z) is red
on `S06c-review`, `gate` and `closed-on-red`:

- `S06c-review` (P0) — the live delivery contract's Phase-G review
  `01a2420e-1fbf-76f4-b25b-c0720e505efe` cites the unpublished delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the published replacement is
  `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- `gate` (P0) — aggregates `S06c-review`.
- `closed-on-red` (P0) — the snapshot row is still closed while the manifest is red; the
  live row is now active.

P2 output provenance also fails (measured separately, not a manifest check):
34/34 outputs carry the gate and owner, but `provenance.commit` is `null` and 34/34 pages
render `data-provenance-commit="unrecorded"`; 0 placeholder or thin bodies remain. The
shared fix is #2918 / issue/2857-audit-acceptance-batch commit `d2427cfadf`.

Passing: `S06c-project`, `S06c-baseline`, `S06c-charter`, `S06c-closure-outputs`,
`S06c-contract`, `S06c-closure-gate`, `S06c-waivers`, `S06c-pi-cadence`, `S06c-pi-plan`,
`S06c-pi-objectives`, `S06c-wsjf`, `S06c-demo-credits`, `S06c-lessons`, `S06c-product`,
`S06c-artefact-standard`, `S06c-rework` and the new executable capability check
`S06c-mcp-tasks-gate` (`python3 -I scripts/check-s06c-mcp-tasks-gate.py --self-test` →
5 clauses and 7 tests mapped and bound, exit 0).
