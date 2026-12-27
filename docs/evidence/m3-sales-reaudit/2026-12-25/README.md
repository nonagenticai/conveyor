# m3-sales re-audit — 2026-12-25 (conveyor#2453)

#2453 was reopened 2026-12-22 by the #3410 verify-key disposition: its 2 M3-SALES keys
M3-SALES-REFUSAL–M3-SALES-RUN had no executed test carrying the literal `@verify` tag. Gap unit #3419 delivered
dedicated tests in `crates/actions/tests/keybind_gap_coding_toolkit.rs` with the literal tags; on current main all 2 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `M3-SALES-REFUSAL` `2026-12-25T02:21:42.4387181Z`: `PASS [   3.653s] ( 279/1172) conveyor-actions::integration keybind_gap_coding_toolkit::m3_sales_refusal_rejects_an_ungated_transition_with_a_typed_code`
- `M3-SALES-RUN` `2026-12-25T02:22:11.2537076Z`: `PASS [   4.493s] ( 278/1173) conveyor-actions::integration keybind_gap_coding_toolkit::m3_sales_run_records_evidence_and_parks_at_the_gate`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/m3-sales_reaudit_2453.sh
ok: R2453.P1 the 2 M3-SALES keys are literal @verify tags on the keybind_gap_coding_toolkit tests
ok: R2453.P2 the executed PASS receipts for all 2 M3-SALES keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 2 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2453`).
