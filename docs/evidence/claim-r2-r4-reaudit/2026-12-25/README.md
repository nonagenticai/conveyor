# claim-r2-r4 re-audit — 2026-12-25 (conveyor#2549)

#2549 was reopened 2026-12-22 by the #3410 verify-key disposition: its 2 CLAIM-R2-R4 keys
CLM.R2–CLM.R4 had no executed test carrying the literal `@verify` tag. Gap unit #3416 delivered
dedicated tests in `crates/actions/tests/keybind_gap_governance_claims.rs` with the literal tags; on current main all 2 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `CLM.R2` `2026-12-25T02:22:05.9630135Z`: `PASS [   0.289s] ( 279/1172) conveyor-actions::integration keybind_gap_governance_claims::clm_r2_non_proven_action_rows_name_owner_and_check_exact`
- `CLM.R4` `2026-12-25T02:21:43.3242255Z`: `PASS [   0.324s] ( 281/1172) conveyor-actions::integration keybind_gap_governance_claims::clm_r4_probed_screens_cite_shipped_probe_file`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/claim-r2-r4_reaudit_2549.sh
ok: R2549.P1 the 2 CLAIM-R2-R4 keys are literal @verify tags on the keybind_gap_governance_claims tests
ok: R2549.P2 the executed PASS receipts for all 2 CLAIM-R2-R4 keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 2 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2549`).
