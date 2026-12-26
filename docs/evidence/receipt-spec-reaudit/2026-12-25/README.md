# receipt-spec re-audit — 2026-12-25 (conveyor#2235)

#2235 was reopened 2026-12-22 by the #3410 verify-key disposition: its 5 RECEIPT-SPEC keys
RCPT.1–RCPT.5 had no executed test carrying the literal `@verify` tag. Gap unit #3418 delivered
dedicated tests in `crates/actions/tests/keybind_gap_spec_evidence.rs` with the literal tags; on current main all 5 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `RCPT.1` `2026-12-25T02:22:11.2083648Z`: `PASS [   1.052s] ( 288/1172) conveyor-actions::integration keybind_gap_spec_evidence::rcpt_1_seven_receipts_written_at_materialised_pack`
- `RCPT.2` `2026-12-25T02:21:45.7410275Z`: `PASS [   0.265s] ( 290/1172) conveyor-actions::integration keybind_gap_spec_evidence::rcpt_2_genuine_failure_recorded_never_edited_away`
- `RCPT.3` `2026-12-25T02:22:14.8048223Z`: `PASS [   1.067s] ( 288/1173) conveyor-actions::integration keybind_gap_spec_evidence::rcpt_3_only_receipt_files_are_written`
- `RCPT.4` `2026-12-25T02:22:07.5873255Z`: `PASS [   0.019s] ( 278/1160) conveyor-actions::integration keybind_gap_spec_evidence::rcpt_4_verdict_table_names_every_failing_check`
- `RCPT.5` `2026-12-25T02:22:17.8311582Z`: `PASS [   0.020s] ( 282/1172) conveyor-actions::integration keybind_gap_spec_evidence::rcpt_5_spec_v2_receipt_records_measured_verdict`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/receipt-spec_reaudit_2235.sh
ok: R2235.P1 the 5 RECEIPT-SPEC keys are literal @verify tags on the keybind_gap_spec_evidence tests
ok: R2235.P2 the executed PASS receipts for all 5 RECEIPT-SPEC keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 5 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2235`).
