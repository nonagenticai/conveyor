# exemption-fixtures re-audit — 2026-12-25 (conveyor#2214)

#2214 was reopened 2026-12-22 by the #3410 verify-key disposition: its 1 EXEMPTION-FIXTURES keys
EXEMPTDATE.1–EXEMPTDATE.1 had no executed test carrying the literal `@verify` tag. Gap unit #3416 delivered
dedicated tests in `crates/actions/tests/keybind_gap_governance_claims.rs` with the literal tags; on current main all 1 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `EXEMPTDATE.1` `2026-12-25T02:22:04.6599730Z`: `PASS [   0.287s] ( 272/1160) conveyor-actions::integration keybind_gap_governance_claims::exemptdate_1_exemption_self_test_is_date_independent`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/exemption-fixtures_reaudit_2214.sh
ok: R2214.P1 the 1 EXEMPTION-FIXTURES keys are literal @verify tags on the keybind_gap_governance_claims tests
ok: R2214.P2 the executed PASS receipts for all 1 EXEMPTION-FIXTURES keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 1 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2214`).
