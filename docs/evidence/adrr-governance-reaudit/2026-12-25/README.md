# adrr-governance re-audit — 2026-12-25 (conveyor#2722)

#2722 was reopened 2026-12-22 by the #3410 verify-key disposition: its 2 ADRR-GOVERNANCE keys
ADRR.1–ADRR.2 had no executed test carrying the literal `@verify` tag. Gap unit #3416 delivered
dedicated tests in `crates/actions/tests/keybind_gap_governance_claims.rs` with the literal tags; on current main all 2 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `ADRR.1` `2026-12-25T02:22:15.2888771Z`: `PASS [   0.529s] ( 276/1172) conveyor-actions::integration keybind_gap_governance_claims::adrr_1_spec_d80_d86_rows_approved_and_check_ok`
- `ADRR.2` `2026-12-25T02:22:41.8500957Z`: `PASS [   0.721s] ( 277/1172) conveyor-actions::integration keybind_gap_governance_claims::adrr_2_conformance_audit_no_adr_rows_complete_gap`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/adrr-governance_reaudit_2722.sh
ok: R2722.P1 the 2 ADRR-GOVERNANCE keys are literal @verify tags on the keybind_gap_governance_claims tests
ok: R2722.P2 the executed PASS receipts for all 2 ADRR-GOVERNANCE keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 2 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2722`).
