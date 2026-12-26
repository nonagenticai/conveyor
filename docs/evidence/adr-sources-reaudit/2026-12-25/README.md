# adr-sources re-audit — 2026-12-25 (conveyor#2178)

#2178 was reopened 2026-12-22 by the #3410 verify-key disposition: its 2 ADR-SOURCES keys
ADRSRC.1–ADRSRC.2 had no executed test carrying the literal `@verify` tag. Gap unit #3416 delivered
dedicated tests in `crates/actions/tests/keybind_gap_governance_claims.rs` with the literal tags; on current main all 2 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `ADRSRC.1` `2026-12-25T02:21:19.8153611Z`: `PASS [   0.126s] ( 279/1171) conveyor-actions::integration keybind_gap_governance_claims::adrsrc_1_five_adr_sources_on_main`
- `ADRSRC.2` `2026-12-25T02:23:06.8265041Z`: `PASS [   0.814s] ( 279/1173) conveyor-actions::integration keybind_gap_governance_claims::adrsrc_2_register_has_no_missing_or_mismatched_adr_row`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/adr-sources_reaudit_2178.sh
ok: R2178.P1 the 2 ADR-SOURCES keys are literal @verify tags on the keybind_gap_governance_claims tests
ok: R2178.P2 the executed PASS receipts for all 2 ADR-SOURCES keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 2 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2178`).
