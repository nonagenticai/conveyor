# T15 — status reconciled to the measured acceptance (2026-12-16)

Unit #2895, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Live row `01a1d039-0d37-7f20-9959-979c31daeb5e` (`T15`) was `closed` at version 15, with
  `meta.close_reason` = `the retrospective rework of tranche 12 (#526)` and `meta.viability` =
  `rework`.
- P1: `acceptance/programme/T15.toml` now binds the executable capability check
  `T15-tool-gate` (`python3 -I scripts/check-t15-tool-gate.py --self-test` exits 0 with
  `4 clauses and 12 tests are mapped and bound`). The Phase-G review delegation was repaired
  by re-issuing the delivery contract under the published standing delegation (see
  `2026-12-16-review-repair.md`): contract `01a27ff8-0a4a-701d-83a9-f336f713abbf` superseding
  `01a23ac6-0a9a-70a0-87fb-77c7e341e0b3`, review `01a27ff9-512e-7e19-9133-fc8df3449af2`.
  On the refreshed live snapshot (`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`,
  `generated_at` 2026-12-16T17:09:45Z) `T15-contract`, `T15-review` and `T15-tool-gate` pass;
  the receipt is red at 17 checks, 2 failures: `T15-rework` — the derived
  `seed_live_drift:T15` (P1) package opened because the committed seed still marks T15
  `closed` while the live row is `active` (seed sync is a shared register, outside this
  unit's scope) — and the aggregated `gate`.
- P2: measured on the installed 2026-12-16 bundle (`outputs.js` `generated_at`
  2026-12-16T14:38:59Z): 36 T15 outputs; 36/36 carry `provenance.gate` and owner
  `georgiedekker`; **0/36 carry a recorded commit** (all pages render
  `Rendered from unrecorded`); **11/36 are retrospective bulk authoring**; 0 thin/placeholder.
  The shared commit-provenance mechanism is delivered by #2918 /
  `origin/issue/2918-output-provenance` and is outside this unit's scope. See
  `2026-12-16-provenance.md` and `output-provenance.json`.

## Governed actions

1. `projects.reopen` through `scripts/programme-record.py` (version 15 → 16), with the
   measured reason, decision reference `01a2757d-d272-74c5-ba5e-0c063c799f5b` (the published
   re-authored standing delegation extension), measured cost and scope recorded on `meta`.
2. `projects.update` (`--if-match 16`, `meta` merge) to correct the review id named in
   `meta.reopen_reason` to the read-back id `01a27ff9-512e-7e19-9133-fc8df3449af2` (version 17).
3. `projects.update` (`--if-match 17`, `meta` merge) to record the derived
   `seed_live_drift:T15` gap in `meta.reopen_reason` and `meta.reopen_scope` (version 18).

All three writes exited 0 and `programme-record.py` read the row back with `projects.get`
(`docs/evidence/rework/T15/2026-12-16-projects-get.json`). The row now reads:

- `status`: `active` (version 18, previously `closed` at version 15)
- `meta.reopen_reason`: the P2 provenance gap (36/36 outputs carry `provenance.commit=null`,
  11/36 retrospective bulk authoring, shared mechanism #2918), the standing P1 capability
  check, the repaired Phase-G review delegation, and the derived `seed_live_drift:T15` P1
  package from the seed/live status drift
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2895); no scope or delivery change`
- `meta.reopen_scope`: the `T15-tool-gate` check and the re-issued delivery contract with its
  Phase-G review stand; output commit provenance, retrospective bulk authoring and the derived
  `seed_live_drift:T15` seed-sync package remain open
- `meta.reopened_at`: `2026-12-16T17:51:01.834253+00:00`

## Remaining gaps

- P2 output provenance (shared mechanism #2918): 36/36 T15 outputs have
  `provenance.commit=null` and 11/36 are retrospective bulk-authored.
- P1 manifest red on the derived `seed_live_drift:T15` (P1) package: the committed seed still
  marks T15 closed; updating the seed is a shared register change outside this unit.
- `T15-tool-gate` passes (4 clauses, 12 tests mapped and bound, exit 0); `T15-review` and
  `T15-contract` pass on the refreshed live snapshot.
