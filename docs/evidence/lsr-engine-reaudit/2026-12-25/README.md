# lsr-engine re-audit — 2026-12-25 (conveyor#3047)

#3047 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 LSR-ENGINE keys
LSR-1.1–LSR-3.1 had no executed test carrying the literal `@verify` tag. Gap unit #3420 delivered
dedicated tests in `crates/actions/tests/keybind_gap_provisioning_lsr.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `LSR-1.1` `2026-12-25T02:21:23.1968643Z`: `PASS [   1.906s] ( 290/1171) conveyor-actions::integration keybind_gap_provisioning_lsr::lsr_1_1_duplicate_fingerprint_updates_single_row_to_latest_answer`
- `LSR-1.2` `2026-12-25T02:23:12.4309427Z`: `PASS [   4.087s] ( 288/1173) conveyor-actions::integration keybind_gap_provisioning_lsr::lsr_1_2_schema_unique_per_fingerprint_and_tool_columns`
- `LSR-3.1` `2026-12-25T02:22:10.1535442Z`: `PASS [   2.803s] ( 284/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::lsr_3_1_tool_bearing_request_structured_row_and_successor_contract`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/lsr-engine_reaudit_3047.sh
ok: R3047.P1 the 3 LSR-ENGINE keys are literal @verify tags on the keybind_gap_provisioning_lsr tests
ok: R3047.P2 the executed PASS receipts for all 3 LSR-ENGINE keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #3047`).
