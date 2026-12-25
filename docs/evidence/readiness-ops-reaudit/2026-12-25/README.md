# Readiness ops re-audit — 2026-12-25 (conveyor#1917)

#1917 was reopened 2026-12-22 by the #3410 verify-key disposition: keys `readiness-probe-budget`,
`readiness-endpoints-live` and `readiness-cause-recorded` had no executed test carrying the
literal `@verify` tag. On current main the keys are bound in
`crates/actions/tests/keybind_gap_superseded_fixes.rs`, the harness
`scripts/ci/tests/keybind_gap_superseded-fixes.sh` binds `KBR.SUPERSEDED.1917` and the keys, and
they executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `PASS [   2.674s] ( 295/1172) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_endpoints_live_health_and_ready_both_answer_two_hundred` (shard 6, job 159845304578)
- `PASS [   3.309s] ( 293/1173) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_probe_budget_answers_inside_one_second_after_cache_expiry` (shard 8, job 159845304654)
- `PASS [   4.246s] ( 293/1172) conveyor-actions::integration keybind_gap_superseded_fixes::readiness_cause_recorded_postmortem_refuses_until_a_mitigation_exists` (shard 7, job 159845304716)

## Local harness run at the PR head

```
$ bash scripts/ci/tests/readiness_ops_reaudit_1917.sh
ok: R1917.P1 the three readiness keys are literal @verify tags on the readiness test functions
ok: R1917.P2 the keybind harness binds KBR.SUPERSEDED.1917 and the executed CI receipts pass
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All three keys are bound to executed
passing tests; the unit closes through this PR (`Closes #1917`).
