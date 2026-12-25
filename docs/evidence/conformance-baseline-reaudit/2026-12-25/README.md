# Conformance-baseline re-audit — 2026-12-25 (conveyor#1795)

#1795 was closed as `completed` without protocol evidence and reopened by the issue-integrity gate
(class `unknown`). Its premise — two closed T20 gaps carried in `docs/evidence/conformance-baseline.json` —
was fixed on 2026-12-07 by #1794 (pruned the two closed T20 rows) and #1797, and the ledger was
later emptied by #2518 ("the conformance baseline keeps only current gaps"). This re-audit measures
the current main state and binds it with the offline harness
`scripts/ci/tests/conformance_baseline_reaudit_1795.sh` (R1795.P1, R1795.P2).

## Measured at main b9b96f9849 (2026-12-25)

- `docs/evidence/conformance-baseline.json`: `version: 1`, `standard: governance/conformance.json`,
  `entries: []` (0 entries), acceptance metadata intact (`accepted_at`
  `2026-12-07T13:44:11.252110+00:00`, `accepted_by` the owner's proxy session, `approver` the
  programme owner, `acceptance_ref` `#1725`, `delegation_ref`
  `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, snapshot `af1468728b65b4f2cb915b8b1ef349dc0d6e1db9`).
  No closed T20 row (`contract_missing` or `mandatory_artefacts`) survives in any shape.
- `python3 -I scripts/audit-programme-conformance.py --self-test` — exit 0.
- `python3 -I scripts/audit-programme-conformance.py --check-standard` — exit 0.
- Against the installed design pack (bundle `17b17c4c6d`, pack ref `1635d215ed`):
  `python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data --stale-baseline-check --baseline docs/evidence/conformance-baseline.json`
  → `audit-programme-conformance: baseline current (0 entries)`, exit 0.
- `scripts/ci/design-pack.sh` DATA still runs `bash scripts/ci/tests/conformance_instrument.sh`
  (BASE.1 stale check) and the stale-baseline command; `scripts/ci/tests/conformance_instrument.sh`
  carries the `--stale-baseline-check` binding.

## Local harness run at the PR head b2eab8f0a5

```
$ bash scripts/ci/tests/conformance_baseline_reaudit_1795.sh
ok: R1795.P1 the accepted-gap baseline carries no closed T20 rows and 0 entries, with its acceptance metadata intact
ok: R1795.P1 the conformance audit self-test and standard check pass
ok: R1795.P1 the stale-baseline check against the installed pack reports 0 entries current
ok: R1795.P2 the design-pack data gate still runs the stale-baseline check and BASE.1
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. The two closed T20 rows are absent and the
baseline is current against the 2026-12-24 bundle; the design-pack data gate still enforces the
stale-baseline check. The unit closes through this PR (`Closes #1795`).
