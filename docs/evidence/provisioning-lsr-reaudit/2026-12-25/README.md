# provisioning-lsr re-audit — 2026-12-25 (conveyor#2440)

#2440 was reopened 2026-12-22 by the #3410 verify-key disposition: its 9 PROVISIONING-LSR keys
PRV.P1.1–PRV.P3.3 had no executed test carrying the literal `@verify` tag. Gap unit #3420 delivered
dedicated tests in `crates/actions/tests/keybind_gap_provisioning_lsr.rs` with the literal tags; on current main all 9 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `PRV.P1.1` `2026-12-25T02:22:45.1346987Z`: `PASS [   2.920s] ( 284/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p1_1_signup_intake_records_pending_without_creating_anything`
- `PRV.P1.2` `2026-12-25T02:21:23.5861243Z`: `PASS [   2.245s] ( 293/1171) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p1_2_telegram_approve_records_approver_and_moves_to_approved`
- `PRV.P1.3` `2026-12-25T02:23:12.9156640Z`: `PASS [   4.182s] ( 291/1173) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p1_3_telegram_reject_closes_request_without_provisioning`
- `PRV.P2.1` `2026-12-25T02:22:16.8140284Z`: `PASS [   9.220s] ( 295/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p2_1_approved_request_provisions_tenant_first_user_and_admin`
- `PRV.P2.2` `2026-12-25T02:21:52.5576549Z`: `PASS [   8.208s] ( 299/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p2_2_one_time_licence_token_is_served_once_and_sealed`
- `PRV.P2.3` `2026-12-25T02:22:24.9940576Z`: `PASS [  11.544s] ( 299/1173) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p2_3_retried_provisioning_does_not_duplicate`
- `PRV.P3.1` `2026-12-25T02:22:10.5925949Z`: `PASS [   3.508s] ( 281/1160) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p3_1_removal_schema_contract_and_absent_route_refusal`
- `PRV.P3.2` `2026-12-25T02:22:20.9299482Z`: `PASS [   3.191s] ( 289/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p3_2_removal_retry_refusal_and_no_double_deletion`
- `PRV.P3.3` `2026-12-25T02:22:46.4899420Z`: `PASS [   3.599s] ( 289/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::prv_p3_3_stuck_request_visibility_and_resolve_refusal`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/provisioning-lsr_reaudit_2440.sh
ok: R2440.P1 the 9 PROVISIONING-LSR keys are literal @verify tags on the keybind_gap_provisioning_lsr tests
ok: R2440.P2 the executed PASS receipts for all 9 PROVISIONING-LSR keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 9 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2440`).
