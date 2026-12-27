# dt-p3 re-audit — 2026-12-25 (conveyor#2743)

#2743 was reopened 2026-12-22 by the #3410 verify-key disposition: its 1 DT-P3 keys
DT.P3.1–DT.P3.1 had no executed test carrying the literal `@verify` tag. Gap unit #3413 delivered
dedicated tests in `crates/actions/tests/keybind_gap_produce_decks.rs` with the literal tags; on current main all 1 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `DT.P3.1` `2026-12-25T02:22:17.2809209Z`: `PASS [   1.958s] ( 279/1172) conveyor-actions::integration keybind_gap_produce_decks::dt_p3_1_design_tokens_action_is_on_every_registry_mirror`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/dt-p3_reaudit_2743.sh
ok: R2743.P1 the 1 DT-P3 keys are literal @verify tags on the keybind_gap_produce_decks tests
ok: R2743.P2 the executed PASS receipts for all 1 DT-P3 keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 1 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2743`).
