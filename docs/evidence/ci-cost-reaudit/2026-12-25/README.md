# ci-cost re-audit — 2026-12-25 (conveyor#2635)

#2635 was reopened 2026-12-22 by the #3410 verify-key disposition: its 1 CI-COST keys
CI-COST.1–CI-COST.1 had no executed test carrying the literal `@verify` tag. Gap unit #3415 delivered
dedicated tests in `crates/actions/tests/keybind_gap_ci.rs` with the literal tags; on current main all 1 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `CI-COST.1` `2026-12-25T02:22:00.4498228Z`: `PASS [   0.351s] ( 263/1160) conveyor-actions::integration keybind_gap_ci::shard_assignment_splits_conveyor_actions_across_shards_and_covers_workspace`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/ci-cost_reaudit_2635.sh
ok: R2635.P1 the 1 CI-COST keys are literal @verify tags on the keybind_gap_ci tests
ok: R2635.P2 the executed PASS receipts for all 1 CI-COST keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 1 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2635`).
