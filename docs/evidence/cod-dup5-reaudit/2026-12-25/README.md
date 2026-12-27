# cod-dup5 re-audit — 2026-12-25 (conveyor#3050)

#3050 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 COD-DUP5 keys
COD-DUP5-DIGEST–COD-DUP5-PUBLISH had no executed test carrying the literal `@verify` tag. Gap unit #3419 delivered
dedicated tests in `crates/actions/tests/keybind_gap_coding_toolkit.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `COD-DUP5-DIGEST` `2026-12-25T02:22:06.7600714Z`: `PASS [   0.021s] ( 271/1173) conveyor-actions::integration keybind_gap_coding_toolkit::cod_dup5_digest_pins_agree_with_the_spec_and_test_files`
- `COD-DUP5-PROBE` `2026-12-25T02:22:03.2098660Z`: `PASS [   2.760s] ( 267/1160) conveyor-actions::integration keybind_gap_coding_toolkit::cod_dup5_probe_asserts_the_duplication_capability_and_presence_harness_runs`
- `COD-DUP5-PUBLISH` `2026-12-25T02:22:13.7741603Z`: `PASS [   1.943s] ( 273/1172) conveyor-actions::integration keybind_gap_coding_toolkit::cod_dup5_publish_surface_carries_artifact_tool_and_duplication_type`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/cod-dup5_reaudit_3050.sh
ok: R3050.P1 the 3 COD-DUP5 keys are literal @verify tags on the keybind_gap_coding_toolkit tests
ok: R3050.P2 the executed PASS receipts for all 3 COD-DUP5 keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #3050`).
