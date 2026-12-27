# ci-shard-split re-audit — 2026-12-25 (conveyor#2546)

#2546 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 CI-SHARD-SPLIT keys
CI-SHARD-SPLIT.1–CI-SHARD-SPLIT.3 had no executed test carrying the literal `@verify` tag. Gap unit #3415 delivered
dedicated tests in `crates/actions/tests/keybind_gap_ci.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `CI-SHARD-SPLIT.1` `2026-12-25T02:21:18.2878453Z`: `PASS [   0.217s] ( 271/1171) conveyor-actions::integration keybind_gap_ci::shard_splitter_emits_disjoint_non_empty_groups_per_shard`
- `CI-SHARD-SPLIT.2` `2026-12-25T02:22:37.4618893Z`: `PASS [   0.650s] ( 268/1172) conveyor-actions::integration keybind_gap_ci::shard_job_builds_and_runs_exactly_its_planned_group`
- `CI-SHARD-SPLIT.3` `2026-12-25T02:22:11.8284784Z`: `PASS [   0.082s] ( 267/1172) conveyor-actions::integration keybind_gap_ci::compile_once_shard_split_is_pinned_offline_with_mutation_controls`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/ci-shard-split_reaudit_2546.sh
ok: R2546.P1 the 3 CI-SHARD-SPLIT keys are literal @verify tags on the keybind_gap_ci tests
ok: R2546.P2 the executed PASS receipts for all 3 CI-SHARD-SPLIT keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2546`).
