# S18-followups re-audit — 2026-12-25 (conveyor#1942)

#1942 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 S18-TURN keys
SESSRETRY.2–TURNLEVER.2 had no executed test carrying the literal `@verify` tag. Gap unit #3422 delivered
dedicated tests in `crates/actions/tests/keybind_gap_superseded_fixes.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `SESSRETRY.2` `2026-12-25T02:22:20.3462430Z`: `PASS [   0.044s] ( 285/1172) conveyor-actions::integration keybind_gap_superseded_fixes::sessretry_2_concurrency_six_shows_no_start_timeout_withholding`
- `TURNLEVER.1` `2026-12-25T02:21:23.1172911Z`: `PASS [   0.045s] ( 289/1171) conveyor-actions::integration keybind_gap_superseded_fixes::turnlever_1_withheld_reasons_are_counted_with_their_denominator`
- `TURNLEVER.2` `2026-12-25T02:23:12.5022890Z`: `PASS [   0.071s] ( 289/1173) conveyor-actions::integration keybind_gap_superseded_fixes::turnlever_2_higher_turn_probe_is_measured_against_the_threshold`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/s18-turn_reaudit_1942.sh
ok: R1942.P1 the 3 S18-TURN keys are literal @verify tags on the keybind_gap_superseded_fixes tests
ok: R1942.P2 the executed PASS receipts for all 3 S18-TURN keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #1942`).
