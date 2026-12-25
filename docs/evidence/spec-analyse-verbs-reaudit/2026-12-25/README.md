# SPEC-10.4.1 re-audit — 2026-12-25 (conveyor#1994)

#1994 was reopened 2026-12-22 by the #3410 verify-key disposition: its 1 SPEC-ANALYSE-VERBS keys
SPEC.10.4.1–SPEC.10.4.1 had no executed test carrying the literal `@verify` tag. Gap unit #3418 delivered
dedicated tests in `crates/actions/tests/keybind_gap_spec_evidence.rs` with the literal tags; on current main all 1 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `SPEC.10.4.1` `2026-12-25T02:21:22.4273979Z`: `PASS [   0.024s] ( 287/1171) conveyor-actions::integration keybind_gap_spec_evidence::spec_10_4_1_table_and_pin_agree_with_analysis_verbs`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/spec-analyse-verbs_reaudit_1994.sh
ok: R1994.P1 the 1 SPEC-ANALYSE-VERBS keys are literal @verify tags on the keybind_gap_spec_evidence tests
ok: R1994.P2 the executed PASS receipts for all 1 SPEC-ANALYSE-VERBS keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 1 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #1994`).
