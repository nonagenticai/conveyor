# API readiness re-audit — 2026-12-25 (conveyor#1914)

#1914 was reopened 2026-12-22 by the #3410 verify-key disposition: keys
`api-readiness-bounded`, `api-readiness-fails-on-a-dead-dependency` and
`api-readiness-probe-headroom` had no executed test carrying the literal `@verify` tag. On current
main the keys are bound in `crates/api/tests/keybind_gap_readiness.rs` and
`crates/actions/tests/keybind_gap_superseded_fixes.rs`, with the harness
`scripts/ci/tests/keybind_gap_superseded-fixes.sh` binding `KBR.SUPERSEDED.1914`, and they
executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `PASS [   2.674s] ( 295/1172) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_endpoints_live_health_and_ready_both_answer_two_hundred` (shard 6, job 159845304578)
- `PASS [   2.805s] ( 583/1172) conveyor-api::integration keybind_gap_readiness::repeated_probes_stay_well_inside_the_probe_timeout` (shard 6, job 159845304578)
- `PASS [   3.479s] ( 290/1172) conveyor-actions::integration keybind_gap_superseded_fixes::api_readiness_probe_headroom_answers_with_headroom_under_one_second` (shard 3, job 159845304618)
- `PASS [   3.459s] ( 286/1160) conveyor-actions::integration keybind_gap_superseded_fixes::api_readiness_bounded_answers_twenty_times_under_the_probe_timeout` (shard 1, job 159845304645)
- `PASS [   2.483s] ( 579/1171) conveyor-api::integration keybind_gap_readiness::a_dead_database_fails_readiness` (shard 2, job 159845304649)
- `PASS [   3.112s] ( 291/1172) conveyor-actions::integration keybind_gap_superseded_fixes::api_readiness_fails_when_the_database_is_a_dead_dependency` (shard 5, job 159845304671)
- `PASS [   3.417s] ( 583/1172) conveyor-api::integration keybind_gap_readiness::readiness_answers_twenty_calls_below_the_latency_budget` (shard 7, job 159845304716)

## Local harness run at the PR head

```
$ bash scripts/ci/tests/api_readiness_reaudit_1914.sh
ok: R1914.P1 the three api-readiness keys are literal @verify tags on the readiness test functions
ok: R1914.P2 the keybind harness binds KBR.SUPERSEDED.1914 and the executed CI receipts pass
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All three keys are bound to executed
passing tests; the unit closes through this PR (`Closes #1914`).
