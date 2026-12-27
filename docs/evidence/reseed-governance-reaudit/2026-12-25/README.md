# reseed-governance re-audit — 2026-12-25 (conveyor#2509)

#2509 was reopened 2026-12-22 by the #3410 verify-key disposition: its 2 RESEED-GOVERNANCE keys
RESEED.1–RESEED.2 had no executed test carrying the literal `@verify` tag. Gap unit #3416 delivered
dedicated tests in `crates/actions/tests/keybind_gap_governance_claims.rs` with the literal tags; on current main all 2 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `RESEED.1` `2026-12-25T02:22:41.5367666Z`: `PASS [   0.345s] ( 276/1172) conveyor-actions::integration keybind_gap_governance_claims::reseed_1_closed_reviews_contribute_no_item_and_check_passes`
- `RESEED.2` `2026-12-25T02:21:19.9987074Z`: `PASS [   0.183s] ( 280/1171) conveyor-actions::integration keybind_gap_governance_claims::reseed_2_restaged_review_reuses_carriers_and_refuses_change`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/reseed-governance_reaudit_2509.sh
ok: R2509.P1 the 2 RESEED-GOVERNANCE keys are literal @verify tags on the keybind_gap_governance_claims tests
ok: R2509.P2 the executed PASS receipts for all 2 RESEED-GOVERNANCE keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 2 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2509`).
