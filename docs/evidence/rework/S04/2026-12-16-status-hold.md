# S04 — status held active against the measured acceptance (2026-12-16)

Unit #2866, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot installed from `refs/heads/design-pack-data` (`git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  `2026-12-16T14:38:59Z`, 19 data files + 2,168 rendered pages verified against
  `manifest.json`).
- `CONVEYOR_SSH_KEY=~/.ssh/strato-vps CONVEYOR_HOST=admin@100.81.177.99 python3
  scripts/verify-project.py --project S04 --snapshot docs/design/data --evidence-dir
  docs/evidence/rework` → red: 19 checks, 2 failures (`S04-review` and the aggregated `gate`;
  without the transport environment `S04-charter` also fails, because its command check invokes
  `programme-record.py` live). Passing includes the new executable capability check
  `S04-registry-gate`.
- P1: `S04-registry-gate` (`python3 -I scripts/check-s04-registry-gate.py --self-test`) exits 0:
  6 gate clauses, 14 named tests and the 20 declared S04 actions are mapped and bound.
- P2: every S04 output carries a recorded gate, owner and existing page, with no placeholder
  body; the recorded commit is null on all 41 S04 outputs — the shared pack/provenance
  mechanism (#2918 / `issue/2857-audit-acceptance-batch`, commit `d2427cfadf`) is not in this
  slice's base, so P2 does not pass yet. See `output-provenance.json`.
- P3 gap surfaced by the fresh snapshot: `S04-review` fails because the live delivery
  contract `01a23cf7-fc4b-7846-a361-2438759994b8`'s Phase-G review
  `01a2420e-15f6-75d4-a200-d81cbefe8885` cites delegation
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, unpublished by the 2026-12 re-authoring.
- The live row was already `active` (version 16, reopened 2026-11-28 by the retrospective
  rework of tranche 3), with `meta.reopen_reason`, `meta.reopen_decision_ref` and
  `meta.reopened_at` recorded, but no `reopen_cost` / `reopen_scope` naming the measured gaps.

## Governed action

`projects.update` via `scripts/programme-record.py`, `If-Match: 16`, merging only the measured
reopen cost and scope on the row's `meta` (no status change: the row is already `active`).

## Result — held active (read-back verified)

`projects.update` exited 0 and `programme-record.py` read the row back with `projects.get`.
The row remains `active` at version 17 and records on its `meta`:

- `reopen_cost`: one acceptance repair unit (#2866); no scope or delivery change
- `reopen_scope`: S04 acceptance only — P1 capability check `S04-registry-gate` passes; P2
  output provenance commit unrecorded (shared mechanism #2918); `S04-review` cites the
  unpublished delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the project is held active
  until P1 and P2 pass.

The read-back is stored at `docs/evidence/rework/S04/2026-12-16-projects-get.json`.
