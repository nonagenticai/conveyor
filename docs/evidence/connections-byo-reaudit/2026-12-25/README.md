# connections-byo re-audit — 2026-12-25 (conveyor#2106)

#2106 was reopened 2026-12-22 by the #3410 verify-key disposition: its 5 CONNECTIONS-BYO keys
CONN.P3.1–CONN.P5.2 had no executed test carrying the literal `@verify` tag. Gap unit #3414 delivered
dedicated tests in `crates/actions/tests/keybind_gap_connections.rs` with the literal tags; on current main all 5 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `CONN.P3.1` `2026-12-25T02:22:41.1915975Z`: `PASS [   3.680s] ( 275/1172) conveyor-actions::integration keybind_gap_connections::conn_p3_1_the_tenant_row_beats_the_environment_and_reports_source_tenant`
- `CONN.P4.1` `2026-12-25T02:21:21.3405613Z`: `PASS [   2.515s] ( 283/1171) conveyor-actions::integration keybind_gap_connections::conn_p4_1_the_probe_is_bounded_typed_and_secret_free`
- `CONN.P4.2` `2026-12-25T02:23:07.9207727Z`: `PASS [   5.051s] ( 281/1173) conveyor-actions::integration keybind_gap_connections::conn_p4_2_clearing_the_credential_keeps_the_destination`
- `CONN.P5.1` `2026-12-25T02:22:07.5938176Z`: `PASS [   3.278s] ( 283/1172) conveyor-actions::integration keybind_gap_connections::conn_p5_1_the_services_screen_renders_one_row_per_registrable_service`
- `CONN.P5.2` `2026-12-25T02:21:42.9999307Z`: `PASS [   2.790s] ( 280/1172) conveyor-actions::integration keybind_gap_connections::conn_p5_2_the_live_probe_receipt_is_typed_and_matched_to_the_screen`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/connections-byo_reaudit_2106.sh
ok: R2106.P1 the 5 CONNECTIONS-BYO keys are literal @verify tags on the keybind_gap_connections tests
ok: R2106.P2 the executed PASS receipts for all 5 CONNECTIONS-BYO keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 5 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2106`).
