# gate-reclaim re-audit — 2026-12-25 (conveyor#1947)

#1947 was reopened 2026-12-22 by the #3410 verify-key disposition: its 1 GATE-RECLAIM keys
gate-reclaim.1–gate-reclaim.1 had no executed test carrying the literal `@verify` tag. Gap unit #3415 delivered
dedicated tests in `crates/actions/tests/keybind_gap_ci.rs` with the literal tags; on current main all 1 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `gate-reclaim.1` `2026-12-25T02:21:38.6907426Z`: `PASS [   0.017s] ( 272/1172) conveyor-actions::integration keybind_gap_ci::merge_group_gate_reclaims_runner_disk_before_postgres_and_suite`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/gate-reclaim_reaudit_1947.sh
ok: R1947.P1 the 1 GATE-RECLAIM keys are literal @verify tags on the keybind_gap_ci tests
ok: R1947.P2 the executed PASS receipts for all 1 GATE-RECLAIM keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 1 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #1947`).
